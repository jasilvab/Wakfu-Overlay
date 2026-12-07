//! Icono de la bandeja con su menú.
//!
//! - «Abrir la app» → trae la ventana de la app al frente.
//! - «Pasar a la otra pantalla» → mueve el overlay (evento `pantalla`).
//! - «Salir» → cierra todo.
//! - El resto («editar», «paso») se manda a la interfaz con el evento `menu` (carga: el id).

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager};

use crate::estado::Estado;
use crate::ventanas::{app as ventana_app, overlay};  


pub fn construir(app: &AppHandle) -> tauri::Result<()> {
    let abrir = MenuItem::with_id(app, "app", "Abrir la app", true, None::<&str>)?;
    let editar = MenuItem::with_id(app, "editar", "Editar diseño del overlay", true, None::<&str>)?;
    let paso = CheckMenuItem::with_id(app, "paso", "Overlay solo para ver (el ratón va al juego)", true, true, None::<&str>)?;
    let pantalla = MenuItem::with_id(app, "pantalla", "Pasar a la otra pantalla", true, None::<&str>)?;
    let salir = MenuItem::with_id(app, "salir", "Salir", true, None::<&str>)?;
    let sep0 = PredefinedMenuItem::separator(app)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&abrir, &sep0, &editar, &paso, &pantalla, &sep, &salir])?;
    if let Ok(mut item) = app.state::<Estado>().item_paso.lock() {
        *item = Some(paso);
    }
    let mut tray =
        TrayIconBuilder::with_id("wakfu-companion").tooltip("Wakfu Companion").menu(&menu).on_menu_event(|app, ev| match ev.id().as_ref() {
            "salir" => app.exit(0),
            "app" => ventana_app::mostrar(app),
            "pantalla" => overlay::siguiente_monitor(app),
            id => {
                let _ = app.emit("menu", id.to_string());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}
