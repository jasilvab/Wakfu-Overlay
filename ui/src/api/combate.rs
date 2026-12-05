//! Comandos de «combate» (ver docs/comandos/combate.md).

use wakfu_modelo::combate::{View, ViewReq};

use super::llamar;

/// `combate_vista`: la vista del combate que se ve (overlay y pantalla de combates).
pub async fn vista(req: &ViewReq) -> Result<View, String> {
    llamar("combate_vista", &serde_json::json!({ "req": req })).await
}

/// Escucha el evento `cambio` (versión nueva de los combates): hay que volver a pedir [`vista`].
pub fn al_cambiar(f: impl FnMut(u64) + 'static) {
    super::escuchar("cambio", f);
}
