//! Ventana «app»: la app compañera. Carga `index.html` (la interfaz Leptos de ui/dist).
//! Al cerrarla se cierra todo (main.rs). Los enlaces externos se abren en el navegador.

use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder};

pub const APP: &str = "app";
/// Título de la ventana: la detección de «Wakfu activo» la reconoce por él (juego.rs).
pub const TITULO: &str = "Wakfu Companion";

/// Enlaces de la app (Wakfuli, etc.): se abren en el navegador, no dentro de la app.
pub fn abrir_fuera(url: &Url) {
    if !matches!(url.scheme(), "http" | "https") {
        return;
    }
    #[cfg(target_os = "linux")]
    let r = std::process::Command::new("xdg-open").arg(url.as_str()).spawn();
    #[cfg(target_os = "windows")]
    let r = std::process::Command::new("explorer").arg(url.as_str()).spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(url.as_str()).spawn();
    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
    if let Err(e) = r {
        eprintln!("no pude abrir {url}: {e}");
    }
}

/// Direcciones propias de la app (la interfaz y el esquema wo://): se navega dentro.
fn propia(u: &Url) -> bool {
    matches!(u.scheme(), "tauri" | "wo" | "about" | "data" | "blob")
        || matches!(u.host_str(), Some("tauri.localhost" | "wo.localhost" | "localhost" | "127.0.0.1"))
}

/// Trae la app al frente.
pub fn mostrar(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(APP) {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

pub fn construir(app: &AppHandle) -> tauri::Result<()> {
    WebviewWindowBuilder::new(app, APP, WebviewUrl::App("index.html".into()))
        .title(TITULO)
        .inner_size(1440.0, 920.0)
        .min_inner_size(900.0, 600.0)
        .center()
        .on_navigation(|u| {
            if propia(u) {
                return true;
            }
            abrir_fuera(u);
            false
        })
        .on_new_window(|u, _| {
            abrir_fuera(&u);
            NewWindowResponse::Deny
        })
        .build()?;
    Ok(())
}
