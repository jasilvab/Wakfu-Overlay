//! Comando para importar una build pública de Wakfuli (docs/comandos/wakfuli.md).
//!
//! UNA petición GET a la API pública de Wakfuli, solo cuando la persona lo pide (sus términos
//! prohíben el scraping masivo). Devuelve la build sin guardarla: guardarla es cosa de `almacen_*`.
//! La petición va en un hilo aparte para no bloquear la ventana.

use tauri::State;
use wakfu_modelo::builds::Build;

use super::catalogo::catalogo_actual;
use crate::estado::Estado;

/// Descarga la build de ese enlace y la convierte al formato de la app (con id e imagen de cada
/// pieza, elementos elegidos y aptitudes). No la guarda.
#[tauri::command(rename_all = "snake_case")]
pub async fn wakfuli_importar(estado: State<'_, Estado>, enlace: String) -> Result<Build, String> {
    let cat = catalogo_actual(&estado);
    tauri::async_runtime::spawn_blocking(move || wakfu_wakfuli::importar_con(&enlace, cat.as_deref()))
        .await
        .map_err(|_| "No pude importar la build (error interno).".to_string())?
        .map_err(|e| e.to_string())
}
