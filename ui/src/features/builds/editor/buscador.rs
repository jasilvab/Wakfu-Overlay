//! Elegir una pieza del catálogo para una ranura: texto, rareza, nivel máximo y ordenar por una
//! característica. La búsqueda la hace el back (`catalogo_buscar`).

use leptos::prelude::*;
use wakfu_modelo::catalogo::{Filtro, ObjetoResumen, Orden, RAREZAS};

use super::piezas::{indice, pieza_de};
use super::Borrador;
use crate::comun::{avisar_error, rareza, Campo, Modal};
use crate::features::builds::catalogo::{cat, nombre_ranura, texto_efecto};
use crate::features::builds::fuente;
use crate::features::builds::tarjeta::ImagenObjeto;

/// Características por las que se puede ordenar: (clave, nombre).
const ORDENES: [(&str, &str); 16] = [
    ("", "Nivel"),
    ("pv", "PdV"),
    ("pa", "PA"),
    ("pm", "PM"),
    ("pw", "PW"),
    ("alcance", "Alcance"),
    ("golpe_critico", "Golpe crítico"),
    ("dom_elemental", "Dominio elemental"),
    ("dom_fuego", "Dominio de fuego"),
    ("dom_agua", "Dominio de agua"),
    ("dom_tierra", "Dominio de tierra"),
    ("dom_aire", "Dominio de aire"),
    ("dom_mele", "Dominio de melé"),
    ("dom_distancia", "Dominio distancia"),
    ("dom_critico", "Dominio crítico"),
    ("res_elemental", "Resistencia elemental"),
];

#[component]
pub fn Buscador(ranura: String) -> impl IntoView {
    let br = expect_context::<Borrador>();
    let c = cat();
    let ranura = StoredValue::new(ranura);
    let texto = RwSignal::new(String::new());
    let rareza_f = RwSignal::new(String::new());
    let orden = RwSignal::new(String::new());
    let nivel_max = RwSignal::new(br.nivel().to_string());
    let resultados = RwSignal::new(None::<Vec<ObjetoResumen>>);
    let turno = StoredValue::new(0u64);

    let cerrar = move |_| br.buscando.set(None);

    Effect::new(move |_| {
        let o = orden.get();
        let f = Filtro {
            texto: texto.get(),
            ranura: Some(ranura.get_value()),
            nivel_max: nivel_max.get().trim().parse().ok(),
            rarezas: rareza_f.with(|r| if r.is_empty() { Vec::new() } else { vec![r.clone()] }),
            orden: if o.is_empty() { Orden::Nivel } else { Orden::Stat(o) },
            descendente: true,
            limite: Some(80),
            ..Default::default()
        };
        turno.update_value(|t| *t += 1);
        let mio = turno.get_value();
        leptos::task::spawn_local(async move {
            let r = fuente::buscar(&f).await;
            if turno.try_get_value() != Some(mio) {
                return;
            }
            match r {
                Ok(l) => {
                    let _ = resultados.try_set(Some(l));
                }
                Err(e) => {
                    avisar_error(e);
                    let _ = resultados.try_set(Some(Vec::new()));
                }
            }
        });
    });

    let elegir = move |id: u32| {
        let r = ranura.get_value();
        leptos::task::spawn_local(async move {
            match fuente::objeto(id).await {
                Ok(Some(o)) => {
                    let dos_manos = c.tipos.with_untracked(|l| l.iter().any(|t| t.id == o.tipo && t.dos_manos));
                    c.poner(o.clone());
                    let nueva = pieza_de(&o, &r);
                    br.b.update(|x| {
                        match indice(&x.piezas, &r) {
                            Some(i) => x.piezas[i] = nueva,
                            None => x.piezas.push(nueva),
                        }
                        if r == "FIRST_WEAPON" && dos_manos {
                            x.piezas.retain(|p| p.ranura != "SECOND_WEAPON");
                        }
                        x.piezas.sort_by_key(|p| crate::features::builds::catalogo::orden_ranura(&p.ranura));
                    });
                    br.ranura.set(Some(r));
                    br.buscando.set(None);
                }
                Ok(None) => avisar_error("Esa pieza ya no está en el catálogo."),
                Err(e) => avisar_error(e),
            }
        });
    };

    let lista = move || {
        let Some(l) = resultados.get() else {
            return view! { <p class="muted">"Buscando…"</p> }.into_any();
        };
        if l.is_empty() {
            return view! { <p class="muted">"Ninguna pieza coincide. Prueba con menos filtros o sube el nivel máximo."</p> }.into_any();
        }
        let ordenado_por = orden.get();
        l.into_iter()
            .map(|o| {
                let (nr, cr) = rareza(&o.rareza);
                let mut fx: Vec<_> = o.efectos.clone();
                if !ordenado_por.is_empty() {
                    // primero la característica por la que se ordena
                    fx.sort_by_key(|e| e.stat != ordenado_por);
                }
                let fx = fx.iter().take(5).map(texto_efecto).collect::<Vec<_>>().join(" · ");
                let id = o.id;
                view! {
                    <button type="button" class="res-item" style=format!("--r:{cr}") on:click=move |_| elegir(id)>
                        <ImagenObjeto gfx=o.gfx size=40 />
                        <span style="min-width:0;flex:1">
                            <b style="color:var(--r)">{o.nombre.clone()}</b>
                            <small>{format!("{nr} · {} · Nv. {}", o.tipo_nombre, o.nivel)}</small>
                            <small class="res-fx">{fx}</small>
                        </span>
                        {o.valor_orden.map(|v| view! { <b class="num">{v}</b> })}
                    </button>
                }
            })
            .collect_view()
            .into_any()
    };

    let mut rarezas = vec![(String::new(), "Todas".to_string())];
    rarezas.extend(RAREZAS.iter().map(|(k, n)| (k.to_string(), n.to_string())));

    view! {
        <Modal titulo=format!("Elegir {}", nombre_ranura(&ranura.get_value()).to_lowercase()) al_cerrar=cerrar>
            <input
                class="inline-input"
                type="search"
                placeholder="Nombre de la pieza"
                aria-label="Buscar por nombre"
                prop:value=move || texto.get()
                on:input=move |ev| texto.set(event_target_value(&ev))
            />
            <div class="grid3">
                <Campo etiqueta="Rareza">
                    <select on:change=move |ev| rareza_f.set(event_target_value(&ev))>
                        <crate::comun::Opciones lista=rarezas actual=rareza_f />
                    </select>
                </Campo>
                <Campo etiqueta="Ordenar por">
                    <select on:change=move |ev| orden.set(event_target_value(&ev))>
                        <crate::comun::Opciones lista=ORDENES.iter().map(|(k, n)| (k.to_string(), n.to_string())).collect() actual=orden />
                    </select>
                </Campo>
                <Campo etiqueta="Nivel máximo">
                    <input type="number" min="1" max="245" prop:value=move || nivel_max.get() on:change=move |ev| nivel_max.set(event_target_value(&ev)) />
                </Campo>
            </div>
            <div class="res-list">{lista}</div>
        </Modal>
    }
}
