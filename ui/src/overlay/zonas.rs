//! Zonas clicables (`overlay_zonas`): tras cada dibujo se mandan los rectángulos de los módulos,
//! del menú y de la barra de herramientas (solo si cambiaron).

use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;

use super::{avisar_error, Estado};
use crate::api;

/// Vuelve a mandar las zonas cada vez que cambia algo que se dibuja (no durante un arrastre).
pub fn vigilar(e: Estado) {
    let pendiente = StoredValue::new(false);
    let ultima = StoredValue::new(String::new());
    Effect::new(move |_| {
        for m in e.modulos {
            m.track();
        }
        e.opciones.track();
        e.editar.track();
        e.vista.track();
        e.menu.track();
        e.pestana.track();
        e.abierto.track();
        e.enemigo.track();
        e.juego.track();
        e.avisos.track();
        e.tam.track();
        if e.arrastre.with(|a| a.is_some()) {
            return; // se mandan al soltar
        }
        if pendiente.get_value() {
            return;
        }
        pendiente.set_value(true);
        // después de que el DOM se haya actualizado
        request_animation_frame(move || {
            pendiente.set_value(false);
            enviar(e, ultima);
        });
    });
}

fn enviar(e: Estado, ultima: StoredValue<String>) {
    let mut rects: Vec<[f64; 4]> = Vec::new();
    if let Some(lista) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.query_selector_all(".ov-raiz .ov-mod, .ov-raiz .ov-menu, .ov-raiz .ov-toolbar").ok())
    {
        for i in 0..lista.length() {
            if let Some(el) = lista.item(i).and_then(|n| n.dyn_into::<web_sys::Element>().ok()) {
                let r = el.get_bounding_client_rect();
                rects.push([r.left() - 6.0, r.top() - 6.0, r.width() + 12.0, r.height() + 12.0]);
            }
        }
    }
    let todo = e.editar.get_untracked() || e.menu.with_untracked(|m| m.is_some());
    let paso = e.opciones.with_untracked(|o| o.paso);
    let clave = format!("{:?}{todo}{paso}", rects.iter().map(|r| r.map(|v| v.round() as i64)).collect::<Vec<_>>());
    if clave == ultima.get_value() {
        return;
    }
    ultima.set_value(clave);
    if !api::hay_back() {
        return;
    }
    spawn_local(async move {
        if let Err(err) = api::overlay::zonas(&rects, todo, paso).await {
            avisar_error(format!("zonas: {err}"));
        }
    });
}
