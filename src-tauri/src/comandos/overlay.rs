//! Comandos del overlay y de la app en general (docs/comandos/overlay.md).
//!
//! Lo único que escriben es `~/.config/wakfu-overlay/overlay.json` (la disposición del overlay).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use tauri::{AppHandle, Emitter, Manager, State};
use wakfu_logs::config_dir;
use wakfu_modelo::combate::Pantalla;

use crate::estado::Estado;
use crate::ventanas::{app as ventana_app, overlay};

pub fn ruta_ajustes() -> PathBuf {
    config_dir().join("overlay.json")
}

/// Escribe en un .part y lo renombra: nunca queda un archivo a medias.
fn escribir_atomico(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.part");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)
}

/// Monitor guardado en overlay.json (`"pantalla"`), si hay.
pub fn pantalla_guardada() -> Option<String> {
    fs::read_to_string(ruta_ajustes())
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("pantalla").and_then(|p| p.as_str()).map(str::to_string))
}

/// Zonas donde el overlay acepta el ratón: rectángulos [x, y, ancho, alto] en px CSS.
/// `todo`: editando, toda la pantalla acepta el ratón. `paso`: «solo para ver» (nunca acepta el ratón).
#[tauri::command(rename_all = "snake_case")]
pub fn overlay_zonas(app: AppHandle, estado: State<Estado>, rects: Vec<[f64; 4]>, todo: bool, paso: bool) {
    let cambio_paso = match estado.zonas.lock() {
        Ok(mut z) => {
            z.rects = rects;
            z.todo = todo;
            let cambio = z.paso != paso;
            z.paso = paso;
            cambio
        }
        Err(_) => false,
    };
    // en la capa de Wayland la zona de clics se pone aquí (comando síncrono: hilo principal)
    overlay::aplicar_zonas(&app);
    // la casilla del menú se toca ya sin el candado de las zonas
    if cambio_paso {
        // la franja de la app enseña el estado real
        let _ = app.emit("paso", paso);
        let item = estado.item_paso.lock().ok().and_then(|i| i.clone());
        if let Some(item) = item {
            let _ = item.set_checked(paso);
        }
    }
}

/// El JSON de overlay.json tal cual (None si no existe).
#[tauri::command(rename_all = "snake_case")]
pub fn overlay_ajustes() -> Option<String> {
    fs::read_to_string(ruta_ajustes()).ok()
}

/// Guarda overlay.json (tiene que ser JSON válido).
#[tauri::command(rename_all = "snake_case")]
pub fn overlay_guardar_ajustes(json: String) -> Result<(), String> {
    serde_json::from_str::<serde_json::Value>(&json).map_err(|e| format!("Los ajustes no son JSON válido: {e}"))?;
    escribir_atomico(&ruta_ajustes(), &json).map_err(|e| format!("No pude guardar los ajustes del overlay: {e}"))
}

/// Monitores disponibles y en cuál está el overlay.
#[tauri::command(rename_all = "snake_case")]
pub fn overlay_pantallas(app: AppHandle) -> Vec<Pantalla> {
    let Some(win) = app.get_webview_window(overlay::OVERLAY) else { return Vec::new() };
    let actual = overlay::monitor_actual(&win);
    win.available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| Pantalla {
            nombre: m.name().cloned().unwrap_or_default(),
            ancho: m.size().width,
            alto: m.size().height,
            actual: m.name().cloned() == actual,
        })
        .collect()
}

/// Pone el overlay en el monitor con ese nombre.
#[tauri::command(rename_all = "snake_case")]
pub fn overlay_usar_pantalla(app: AppHandle, nombre: String) -> Result<(), String> {
    let win = app.get_webview_window(overlay::OVERLAY).ok_or("El overlay no está abierto.")?;
    let m = win
        .available_monitors()
        .unwrap_or_default()
        .into_iter()
        .find(|m| m.name() == Some(&nombre))
        .ok_or_else(|| format!("No encuentro la pantalla «{nombre}»."))?;
    overlay::cubrir(&win, &m);
    Ok(())
}

/// ¿Está Wakfu en primer plano? (true si no se puede saber)
#[tauri::command(rename_all = "snake_case")]
pub fn overlay_en_juego(estado: State<Estado>) -> bool {
    estado.en_juego.load(Ordering::Relaxed)
}

/// ¿El overlay deja pasar todos los clics al juego? (lo último que mandó con `overlay_zonas`)
#[tauri::command(rename_all = "snake_case")]
pub fn overlay_paso(estado: State<Estado>) -> bool {
    estado.zonas.lock().map(|z| z.paso).unwrap_or(true)
}

/// Lo mismo que elegir «Editar diseño del overlay» (`editar`) o «Overlay solo para ver»
/// (`paso`) en la bandeja, desde la app: se reenvía al overlay con el evento `menu`.
#[tauri::command(rename_all = "snake_case")]
pub fn overlay_menu(app: AppHandle, id: String) -> Result<(), String> {
    if !matches!(id.as_str(), "editar" | "paso") {
        return Err(format!("Opción del overlay desconocida: «{id}»."));
    }
    app.emit_to(overlay::OVERLAY, "menu", id).map_err(|e| format!("No pude avisar al overlay: {e}"))
}

/// Mensajes de la interfaz (errores, comprobaciones) a la terminal.
#[tauri::command(rename_all = "snake_case")]
pub fn app_registro(msg: String) {
    eprintln!("[interfaz] {msg}");
}

/// Cierra todo el programa.
#[tauri::command(rename_all = "snake_case")]
pub fn app_salir(app: AppHandle) {
    app.exit(0);
}

/// Trae la ventana de la app al frente (por ejemplo, desde el overlay).
#[tauri::command(rename_all = "snake_case")]
pub fn app_mostrar(app: AppHandle) {
    ventana_app::mostrar(&app);
}
