//! Módulo «Combate»: punto vivo, n/N, duración y estado, chip de equipo/cuenta y ‹ ›.

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::MouseEvent;

use super::formato::duracion;
use super::menu::{abrir, Tipo};
use super::{estado, Estado};

/// Chip para elegir qué cuenta seguir (solo si hay más de un equipo o uno elegido).
fn chip_equipo(e: Estado) -> impl IntoView {
    move || {
        let equipo = e.opciones.with(|o| o.equipo.clone());
        e.vista.with(|v| {
            let equipos = v.as_ref().map(|v| v.teams.as_slice()).unwrap_or_default();
            if equipos.len() <= 1 && equipo.is_none() {
                return None;
            }
            let elegido = equipo.as_ref().and_then(|k| equipos.iter().find(|t| &t.key == k));
            let en_vivo = equipos.iter().filter(|t| t.live).count();
            let texto = elegido.map(|t| t.label.clone()).unwrap_or_else(|| "Todas las cuentas".into());
            let abrir_equipos = move |ev: MouseEvent| {
                if let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                    let r = el.get_bounding_client_rect();
                    abrir(e, Tipo::Equipos, r.left(), r.bottom() + 6.0);
                }
            };
            Some(view! {
                <button class="ov-team" data-tip="Elegir qué cuenta seguir" on:click=abrir_equipos>
                    {(en_vivo > 1).then(|| view! { <span class="ov-team-dot"></span> })}
                    {texto}
                </button>
            })
        })
    }
}

#[component]
pub fn Combate() -> impl IntoView {
    let e = estado();
    let contenido = move || {
        let pelea = e.vista.with(|v| v.as_ref().and_then(|v| v.fight.as_ref()).map(|f| (f.n, f.total, f.elapsed, f.ended)));
        match pelea {
            None => {
                let leyendo = e.vista.with(|v| v.as_ref().map(|v| v.reading.clone()).unwrap_or_else(|| "arrancando…".into()));
                view! {
                    <span class="ov-live"></span>
                    <span class="ov-ol">"Esperando combate"</span>
                    <span class="ov-muted ov-ol">{leyendo}</span>
                    {chip_equipo(e)}
                }
                .into_any()
            }
            Some((n, total, segundos, terminado)) => {
                let fijado = e.fijado.get().is_some();
                let estado = format!(
                    "{} · {}{}",
                    duracion(segundos),
                    if terminado { "terminado" } else { "en curso" },
                    if fijado { " · fijado" } else { "" }
                );
                view! {
                    <span class={if terminado { "ov-live" } else { "ov-live ov-live-on" }}></span>
                    <span class="ov-ol">{format!("Combate {n}/{total}")}</span>
                    <span class="ov-muted ov-ol">{estado}</span>
                    {chip_equipo(e)}
                    <button class="ov-arrow" aria-label="Combate anterior" on:click=move |_| e.paso_combate(-1)>
                        "‹"
                    </button>
                    <button class="ov-arrow" aria-label="Combate siguiente" on:click=move |_| e.paso_combate(1)>
                        "›"
                    </button>
                }
                .into_any()
            }
        }
    };
    view! { <div class="ov-pill">{contenido}</div> }
}
