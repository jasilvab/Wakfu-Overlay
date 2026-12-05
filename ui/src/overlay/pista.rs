//! Pistas al pasar el ratón (`data-tip="…"`), dibujadas dentro de la página.
//!
//! El overlay no usa `title=`: WebKitGTK lo enseña como una ventana de GTK pegada al overlay, y en
//! la capa de Wayland esa ventanita puede quedarse dibujada encima del juego. Esta pista es parte
//! de la página, no acepta el ratón y desaparece al salir del elemento o del overlay.

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, PointerEvent};

/// Texto de la pista y dónde va: (texto, x del centro, y, encima del elemento).
pub type Pista = RwSignal<Option<(String, f64, f64, bool)>>;

pub fn nueva() -> Pista {
    RwSignal::new(None)
}

/// `pointerover` en la raíz: busca el elemento con `data-tip` bajo el ratón.
pub fn al_entrar(p: Pista, ev: PointerEvent) {
    let el = ev.target().and_then(|t| t.dyn_into::<Element>().ok()).and_then(|el| el.closest("[data-tip]").ok().flatten());
    let Some(el) = el else {
        if p.with_untracked(|x| x.is_some()) {
            p.set(None);
        }
        return;
    };
    let texto = el.get_attribute("data-tip").unwrap_or_default();
    if texto.is_empty() {
        p.set(None);
        return;
    }
    let r = el.get_bounding_client_rect();
    let alto = web_sys::window().and_then(|w| w.inner_height().ok()).and_then(|v| v.as_f64()).unwrap_or(1080.0);
    // debajo del elemento; encima si no cabe
    let encima = r.bottom() + 34.0 > alto;
    let y = if encima { r.top() - 6.0 } else { r.bottom() + 6.0 };
    let nueva = Some((texto, r.left() + r.width() / 2.0, y, encima));
    if p.with_untracked(|x| *x != nueva) {
        p.set(nueva);
    }
}

/// El ratón salió del overlay (o se pulsó algo): sin pista.
pub fn quitar(p: Pista) {
    if p.with_untracked(|x| x.is_some()) {
        p.set(None);
    }
}

/// La pista visible (si hay).
#[component]
pub fn VistaPista(pista: Pista) -> impl IntoView {
    move || {
        pista.get().map(|(texto, x, y, encima)| {
            let ancho = web_sys::window().and_then(|w| w.inner_width().ok()).and_then(|v| v.as_f64()).unwrap_or(1920.0);
            // que no se salga por los lados (aprox.: ~7 px por letra)
            let medio = (texto.chars().count() as f64 * 3.6 + 10.0).min(ancho / 2.0);
            let x = x.clamp(medio + 4.0, ancho - medio - 4.0);
            let mover = if encima { "translate(-50%, -100%)" } else { "translateX(-50%)" };
            view! { <div class="ov-tip" style=format!("left:{x}px;top:{y}px;transform:{mover}")>{texto}</div> }
        })
    }
}
