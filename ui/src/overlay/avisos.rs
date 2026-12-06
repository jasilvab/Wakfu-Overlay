//! Módulo «Avisos de botín»: cuando cae un objeto que una build busca (o uno repetido), una tarjeta
//! llamativa sobre el juego durante 12 s o hasta hacer clic (clic = marcar visto con `botin_visto`).
//! Editando el diseño, si no hay avisos, enseña una tarjeta de ejemplo para colocarlo.

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use wakfu_modelo::botin::{Aviso, AvisoBuild, TipoAviso};
use wakfu_modelo::catalogo::{rareza_numero, RAREZAS};

use super::{avisar_error, demo, estado, Estado};
use crate::api;

/// cuánto se queda una tarjeta
pub const DURACION: Duration = Duration::from_secs(12);
/// tarjetas a la vez como mucho
const MAXIMO: usize = 3;
/// builds que se nombran en una tarjeta (el resto: «y N más»)
const BUILDS_VISIBLES: usize = 3;

/// Color de cada rareza (en el orden de `RAREZAS`), como en la app.
const COLORES: [&str; 8] = ["#B9C3CC", "#8FD18F", "#5FCF6B", "#F0974A", "#F2D24C", "#E36FD8", "#6FC7F0", "#B57CF2"];

/// (nombre en español, color) de una rareza (COMMON…EPIC; acepta MYTHICAL, MEMORY…).
fn rareza(clave: &str) -> (String, &'static str) {
    match rareza_numero(clave).map(usize::from) {
        Some(n) if n < RAREZAS.len() => (RAREZAS[n].1.to_string(), COLORES[n]),
        _ => (clave.to_string(), "#F4EBD4"),
    }
}

/// Enseña un aviso nuevo (el más nuevo arriba) y lo quita a los 12 s.
pub fn mostrar(e: Estado, aviso: Aviso) {
    let id = aviso.id.clone();
    e.avisos.update(|v| {
        v.retain(|a| a.id != aviso.id);
        v.insert(0, aviso);
        v.truncate(MAXIMO);
    });
    if !demo::activo() {
        set_timeout(move || e.avisos.update(|v| v.retain(|a| a.id != id)), DURACION);
    }
}

/// Clic en una tarjeta: se quita y se marca vista.
fn descartar(e: Estado, id: String) {
    e.avisos.update(|v| v.retain(|a| a.id != id));
    if api::hay_back() {
        spawn_local(async move {
            if let Err(err) = api::botin::visto(&id).await {
                avisar_error(format!("marcar aviso visto: {err}"));
            }
        });
    }
}

/// Builds sin repetir (un mismo objeto puede ir en dos ranuras de una build, p. ej. anillos).
fn sin_repetir<'a>(builds: impl Iterator<Item = &'a AvisoBuild>) -> Vec<&'a AvisoBuild> {
    let mut vistas: Vec<&AvisoBuild> = Vec::new();
    for b in builds {
        if !vistas.iter().any(|v| v.build_id == b.build_id) {
            vistas.push(b);
        }
    }
    vistas
}

fn nombre_build(b: &AvisoBuild) -> String {
    match b.personaje.as_deref().filter(|p| !p.is_empty()) {
        Some(p) => format!("{} ({p})", b.build),
        None => b.build.clone(),
    }
}

/// «Ocra fuego 140 (Logolidas) · Mítico» con la rareza en su color.
fn linea_build(b: &AvisoBuild) -> impl IntoView {
    let (nombre, color) = rareza(&b.rareza);
    view! {
        <span class="ov-av-build">{nombre_build(b)}</span>
        <span class="ov-av-dot">" · "</span>
        <span class="ov-av-rar" style=format!("color:{color}")>
            {nombre}
        </span>
    }
}

fn mas(n: usize) -> Option<impl IntoView> {
    (n > 0).then(|| view! { <div class="ov-av-mas">{format!("y {n} más")}</div> })
}

/// Una tarjeta. `ejemplo`: la de muestra del modo edición (no se descarta con clic).
fn tarjeta(e: Estado, a: Aviso, ejemplo: bool) -> impl IntoView {
    let cantidad = (a.cantidad > 1).then(|| view! { <span class="ov-av-cant">{format!("×{}", a.cantidad)}</span> });
    let (clase, acento, cuerpo) = match a.tipo {
        TipoAviso::Necesitas => {
            let buscan = sin_repetir(a.builds.iter().filter(|b| !b.tengo));
            let buscan = if buscan.is_empty() { sin_repetir(a.builds.iter()) } else { buscan };
            let acento = buscan.first().map_or("#3FE0CF", |b| rareza(&b.rareza).1);
            let cuerpo = if buscan.len() == 1 {
                view! {
                    <div class="ov-av-head">
                        <span class="ov-av-title ov-ol">{format!("¡{}!", a.objeto)}</span>
                        {cantidad}
                    </div>
                    <div class="ov-av-text ov-ol">"La necesitas para: " {linea_build(buscan[0])}</div>
                }
                .into_any()
            } else {
                let resto = buscan.len().saturating_sub(BUILDS_VISIBLES);
                let lista = buscan
                    .iter()
                    .take(BUILDS_VISIBLES)
                    .map(|b| view! { <li class="ov-av-li ov-ol">{linea_build(b)}</li> })
                    .collect_view();
                view! {
                    <div class="ov-av-head">
                        <span class="ov-av-title ov-ol">{format!("¡{}!", a.objeto)}</span>
                        {cantidad}
                    </div>
                    <div class="ov-av-text ov-ol">"La necesitas para:"</div>
                    <ul class="ov-av-ul">{lista}</ul>
                    {mas(resto)}
                }
                .into_any()
            };
            ("ov-aviso ov-aviso-necesitas", acento, cuerpo)
        }
        TipoAviso::Repetido => {
            let tienen = sin_repetir(a.builds.iter().filter(|b| b.tengo));
            let tienen = if tienen.is_empty() { sin_repetir(a.builds.iter()) } else { tienen };
            let mut nombres: Vec<String> = tienen.iter().take(2).map(|b| b.build.clone()).collect();
            if tienen.len() > 2 {
                nombres.push(format!("y {} más", tienen.len() - 2));
            }
            let cuerpo = view! {
                <div class="ov-av-head">
                    <span class="ov-av-title ov-av-title-rep ov-ol">{a.objeto.clone()}</span>
                    {cantidad}
                </div>
                <div class="ov-av-text ov-ol">{format!("Ya la tienes ({}).", nombres.join(", "))}</div>
                <div class="ov-av-hint ov-ol">"Puedes destruirla para engarces."</div>
            }
            .into_any();
            ("ov-aviso ov-aviso-repetido", "#8FA9A6", cuerpo)
        }
    };
    let kicker = match a.tipo {
        TipoAviso::Necesitas => "OBJETO QUE BUSCAS",
        TipoAviso::Repetido => "REPETIDO",
    };
    let id = a.id.clone();
    let al_clic = move |_| {
        if !ejemplo && !e.editar.get_untracked() {
            descartar(e, id.clone());
        }
    };
    let barra = (!ejemplo && !demo::activo()).then(|| view! { <span class="ov-av-time"></span> });
    view! {
        <div
            class=clase
            style=format!("--ov-acento:{acento}")
            role="button"
            data-tip={if ejemplo { "Ejemplo: así se verán los avisos de botín" } else { "Clic para marcarlo como visto" }}
            on:click=al_clic
        >
            <div class="ov-av-kicker">
                <span>{kicker}</span>
                <span class="ov-av-hora">{if ejemplo { "ejemplo".to_string() } else { a.hora.clone() }}</span>
            </div>
            {cuerpo}
            {barra}
        </div>
    }
}

#[component]
pub fn Avisos() -> impl IntoView {
    let e = estado();
    // con <For> las tarjetas que ya estaban no se vuelven a crear (su barra de tiempo sigue)
    let lista = move || {
        let avisos = e.avisos.get();
        if avisos.is_empty() {
            if e.editar.get() { vec![(demo::ejemplo(), true)] } else { Vec::new() }
        } else {
            avisos.into_iter().map(|a| (a, false)).collect()
        }
    };
    view! {
        <div class="ov-avisos">
            <For each=lista key=|(a, ejemplo)| (a.id.clone(), *ejemplo) children=move |(a, ejemplo)| tarjeta(e, a, ejemplo) />
        </div>
    }
}
