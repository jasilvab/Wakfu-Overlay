//! Comandos de «overlay» (ver docs/comandos/overlay.md).

use wakfu_modelo::combate::Pantalla;

use super::{llamar, llamar0};

/// `overlay_zonas`: dónde acepta el ratón el overlay (`[x, y, ancho, alto]` en px CSS).
pub async fn zonas(rects: &[[f64; 4]], todo: bool, paso: bool) -> Result<(), String> {
    llamar("overlay_zonas", &serde_json::json!({ "rects": rects, "todo": todo, "paso": paso })).await
}

/// `overlay_ajustes`: el texto de `overlay.json`, o `None` si no existe.
pub async fn ajustes() -> Result<Option<String>, String> {
    llamar0("overlay_ajustes").await
}

/// `overlay_guardar_ajustes`: guarda `overlay.json` (texto JSON).
pub async fn guardar_ajustes(json: &str) -> Result<(), String> {
    llamar("overlay_guardar_ajustes", &serde_json::json!({ "json": json })).await
}

/// `overlay_pantallas`: los monitores.
pub async fn pantallas() -> Result<Vec<Pantalla>, String> {
    llamar0("overlay_pantallas").await
}

/// `overlay_usar_pantalla`: mueve el overlay a ese monitor.
pub async fn usar_pantalla(nombre: &str) -> Result<(), String> {
    llamar("overlay_usar_pantalla", &serde_json::json!({ "nombre": nombre })).await
}

/// `overlay_en_juego`: Wakfu está en primer plano.
pub async fn en_juego() -> Result<bool, String> {
    llamar0("overlay_en_juego").await
}

/// `overlay_menu`: lo mismo que la bandeja: `"editar"` (editar el diseño) o `"paso"` (dejar pasar los clics).
pub async fn menu(id: &str) -> Result<(), String> {
    llamar("overlay_menu", &serde_json::json!({ "id": id })).await
}

/// `overlay_paso`: el overlay deja pasar todos los clics al juego.
pub async fn paso() -> Result<bool, String> {
    llamar0("overlay_paso").await
}

/// Evento `paso`: cambió «dejar pasar los clics» (desde el overlay, la bandeja o la app).
pub fn al_cambiar_paso(f: impl FnMut(bool) + 'static) {
    super::escuchar("paso", f);
}

/// `app_salir`: cierra todo el programa.
pub async fn salir() -> Result<(), String> {
    llamar0("app_salir").await
}

/// `app_mostrar`: trae la ventana de la app al frente.
pub async fn mostrar_app() -> Result<(), String> {
    llamar0("app_mostrar").await
}

/// Evento `juego`: Wakfu entra (`true`) o sale (`false`) del primer plano.
pub fn al_cambiar_juego(f: impl FnMut(bool) + 'static) {
    super::escuchar("juego", f);
}

/// Evento `menu`: elección en la bandeja (`"editar"`, `"paso"`).
pub fn al_elegir_menu(f: impl FnMut(String) + 'static) {
    super::escuchar("menu", f);
}

/// Evento `pantalla`: el overlay cambió de monitor desde la bandeja (nombre del monitor).
pub fn al_cambiar_pantalla(f: impl FnMut(String) + 'static) {
    super::escuchar("pantalla", f);
}
