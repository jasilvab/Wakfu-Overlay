//! Comandos de «wakfuli» (ver docs/comandos/wakfuli.md): importar una build pública por su enlace.
//!
//! Una sola petición y solo cuando la persona pulsa «Importar»: nunca se llama al escribir el enlace.

use serde_json::json;
use wakfu_modelo::builds::Build;

use super::llamar;

/// `wakfuli_importar`: la build convertida al formato de la app, **sin guardar**.
pub async fn importar(enlace: &str) -> Result<Build, String> {
    llamar("wakfuli_importar", &json!({ "enlace": enlace })).await
}
