//! Comandos de los avisos de botín (docs/comandos/botin.md).

use tauri::{AppHandle, Emitter, State};
use wakfu_modelo::botin::Aviso;

use crate::estado::Estado;

/// Cuántos avisos devuelve `botin_avisos`.
pub const LIMITE_AVISOS: usize = 50;

fn error_almacen<E: std::fmt::Display>(e: E) -> String {
    format!("No pude leer o guardar los avisos: {e}")
}

/// Los últimos 50 avisos, el más nuevo primero.
#[tauri::command(rename_all = "snake_case")]
pub fn botin_avisos(estado: State<Estado>) -> Result<Vec<Aviso>, String> {
    let almacen = estado.almacen.lock().map_err(|_| error_almacen("error interno"))?;
    almacen.avisos(LIMITE_AVISOS).map_err(error_almacen)
}

/// Marca un aviso como visto. Emite `datos` con "avisos".
#[tauri::command(rename_all = "snake_case")]
pub fn botin_visto(app: AppHandle, estado: State<Estado>, id: String) -> Result<(), String> {
    {
        let mut almacen = estado.almacen.lock().map_err(|_| error_almacen("error interno"))?;
        almacen.marcar_aviso_visto(&id).map_err(error_almacen)?;
    }
    let _ = app.emit("datos", "avisos");
    Ok(())
}

/// Marca todos los avisos como vistos. Emite `datos` con "avisos".
#[tauri::command(rename_all = "snake_case")]
pub fn botin_vistos(app: AppHandle, estado: State<Estado>) -> Result<(), String> {
    {
        let mut almacen = estado.almacen.lock().map_err(|_| error_almacen("error interno"))?;
        almacen.marcar_avisos_vistos().map_err(error_almacen)?;
    }
    let _ = app.emit("datos", "avisos");
    Ok(())
}
