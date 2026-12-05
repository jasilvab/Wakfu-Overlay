//! Comandos de combate (docs/comandos/combate.md).

use tauri::State;
use wakfu_modelo::combate::{View, ViewReq};

use crate::estado::Estado;

/// La vista del combate que se ve (overlay y pantalla de combates).
#[tauri::command(rename_all = "snake_case")]
pub fn combate_vista(estado: State<Estado>, req: ViewReq) -> Result<View, String> {
    if std::env::var_os("WAKFU_DEBUG").is_some() {
        eprintln!("[debug] combate_vista {req:?}");
    }
    let core = estado.combate.lock().map_err(|_| "No pude leer los combates (error interno).".to_string())?;
    Ok(core.view(&req))
}
