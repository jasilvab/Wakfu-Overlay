//! Lo que comparten las pantallas que registran pasadas (mazmorras, equipos, misiones, lágrimas):
//! etiquetas de misión, equipo que coincide, mini-equipo de caras y el `<select>` de mazmorras.

use leptos::prelude::*;
use wakfu_modelo::almacen::{Equipo, Mazmorra, Mision, MisionPasada, Pasada, Personaje, TipoMision, FRANJAS_MODULOX};

use crate::app::datos::{datos, Datos};
use crate::comun::{etiqueta_franja, fmt, franja_de, hoy, orden_mazmorra, por_orden, Emblem, TIPOS_MAZMORRA};

/// Misiones genéricas que se pueden marcar en una pasada: (tipo, nombre).
pub const TIPOS_MISION: [(TipoMision, &str); 4] = [
    (TipoMision::Modulox, "Caza Modulox"),
    (TipoMision::Lagrimas, "Recuperación de lágrimas"),
    (TipoMision::Farmeo, "Farmeo"),
    (TipoMision::Estelas, "Estelas o ranking"),
];

/// Nombre del tipo en JSON ("modulox", "propia"…).
pub fn nombre_tipo(t: TipoMision) -> &'static str {
    match t {
        TipoMision::Modulox => "modulox",
        TipoMision::Lagrimas => "lagrimas",
        TipoMision::Propia => "propia",
        TipoMision::Farmeo => "farmeo",
        TipoMision::Estelas => "estelas",
        TipoMision::Otra => "otra",
    }
}

/// Las misiones que se cuentan por personaje (con «Cuenta para»).
pub fn por_personaje(t: TipoMision) -> bool {
    matches!(t, TipoMision::Modulox | TipoMision::Lagrimas | TipoMision::Propia)
}

/// Clave única de una misión dentro de una pasada ("modulox", "q:<id>").
pub fn clave_mision(m: &MisionPasada) -> String {
    match m.tipo {
        TipoMision::Propia => format!("q:{}", m.mision_id.clone().unwrap_or_default()),
        t => nombre_tipo(t).to_string(),
    }
}

/// Clase CSS del chip de una misión.
pub fn clase_chip(t: TipoMision) -> &'static str {
    match t {
        TipoMision::Modulox => "chip mission-chip m-modulox",
        TipoMision::Lagrimas => "chip mission-chip m-lagrimas",
        TipoMision::Propia => "chip mission-chip m-quest",
        _ => "chip mission-chip",
    }
}

/// «Modulox 96–110», «Lágrimas · 24», nombre de la misión propia…
pub fn etiqueta_mision(m: &MisionPasada, misiones: &[Mision]) -> String {
    match m.tipo {
        TipoMision::Modulox => match m.franja.and_then(|f| FRANJAS_MODULOX.get(f as usize)) {
            Some((a, b)) => format!("Modulox {a}–{b}"),
            None => "Modulox".into(),
        },
        TipoMision::Lagrimas => match m.lagrimas.filter(|n| *n > 0) {
            Some(n) => format!("Lágrimas · {}", fmt(n)),
            None => "Lágrimas".into(),
        },
        TipoMision::Propia => {
            m.mision_id.as_ref().and_then(|id| misiones.iter().find(|q| &q.id == id)).map(|q| q.nombre.clone()).unwrap_or("Misión borrada".into())
        }
        TipoMision::Otra => "Otra".into(),
        t => TIPOS_MISION.iter().find(|x| x.0 == t).map(|x| x.1.to_string()).unwrap_or_default(),
    }
}

fn mismo_conjunto(a: &[String], b: &[String]) -> bool {
    a.len() == b.len() && a.iter().all(|x| b.contains(x))
}

/// El equipo guardado que tiene exactamente esos personajes y amigos.
pub fn equipo_de<'a>(personajes: &[String], amigos: &[String], equipos: &'a [Equipo]) -> Option<&'a Equipo> {
    equipos.iter().find(|g| mismo_conjunto(&g.personajes(), personajes) && mismo_conjunto(&g.amigos(), amigos))
}

/// Personajes ordenados por cuenta y orden.
pub fn personajes_ordenados(d: &Datos) -> Vec<Personaje> {
    let mut l = d.personajes.get();
    l.sort_by(|a, b| a.cuenta.max(1).cmp(&b.cuenta.max(1)).then_with(|| por_orden(a, b)));
    l
}

/// Pasada nueva con los valores por defecto del formulario (hoy, modulado, estasis 4, victoria).
pub fn nueva_pasada() -> Pasada {
    Pasada { fecha: hoy(), modo: "modulado".into(), estasis: Some(4), resultado: "victoria".into(), ..Default::default() }
}

/// Caras pequeñas superpuestas de unos personajes.
#[component]
pub fn MiniEquipo(ids: Vec<String>) -> impl IntoView {
    let d = datos();
    let caras = d.personajes.with_untracked(|l| {
        ids.iter()
            .filter_map(|id| l.iter().find(|c| &c.id == id))
            .map(|c| {
                view! {
                    <span title=c.nombre.clone()>
                        <Emblem cls=c.clase.clone() size=24 round=true />
                    </span>
                }
            })
            .collect_view()
    });
    view! { <span class="mini-team">{caras}</span> }
}

/// Opciones de mazmorras agrupadas por franja de nivel (las de misión y evento aparte), con la elegida
/// marcada. Va dentro de un `<select>`, después de la opción vacía.
#[component]
pub fn OpcionesMazmorra(#[prop(into)] actual: Signal<String>) -> impl IntoView {
    let d = datos();
    move || {
        let mut l: Vec<Mazmorra> = d.mazmorras.get();
        l.sort_by(orden_mazmorra);
        let mut grupos: Vec<(String, Vec<Mazmorra>)> = Vec::new();
        for m in l {
            let k = match m.tipo.as_str() {
                "mision" | "evento" => TIPOS_MAZMORRA.iter().find(|t| t.0 == m.tipo).map(|t| t.1.to_string()).unwrap_or_default(),
                _ => etiqueta_franja(franja_de(m.nivel)),
            };
            match grupos.iter_mut().find(|g| g.0 == k) {
                Some(g) => g.1.push(m),
                None => grupos.push((k, vec![m])),
            }
        }
        grupos
            .into_iter()
            .map(|(k, lista)| {
                view! {
                    <optgroup label=k>
                        {lista
                            .into_iter()
                            .map(|m| {
                                let id = m.id.clone();
                                let texto = match m.nivel {
                                    Some(n) => format!("{} ({n})", m.nombre),
                                    None => m.nombre.clone(),
                                };
                                view! {
                                    <option value=m.id.clone() prop:selected=move || actual.with(|a| *a == id)>
                                        {texto}
                                    </option>
                                }
                            })
                            .collect_view()}
                    </optgroup>
                }
            })
            .collect_view()
    }
}
