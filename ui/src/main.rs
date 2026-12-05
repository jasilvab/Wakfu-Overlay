//! Interfaz de Wakfu Companion (Leptos, compilada a WebAssembly con trunk).
//!
//! Una sola página para las dos ventanas:
//! - `index.html` → la app compañera ([`app::App`]);
//! - `index.html?vista=overlay` → el overlay de combate ([`overlay::Overlay`]).
//!
//! Carpetas:
//! - `api/`: llamadas al back (comandos de Tauri) y eventos, una por función;
//! - `app/`: marco de la app (barra lateral y navegación);
//! - `features/`: una carpeta por pantalla de la app;
//! - `overlay/`: módulos del overlay;
//! - `comun/`: piezas reutilizables.

mod api;
mod app;
mod comun;
mod features;
mod overlay;

use leptos::prelude::*;

fn main() {
    console_error_panic_hook::set_once();
    let query = web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default();
    if query.contains("vista=overlay") {
        mount_to_body(overlay::Overlay);
    } else {
        mount_to_body(app::App);
    }
}
