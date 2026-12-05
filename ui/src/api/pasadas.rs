//! Comandos de «pasadas» (ver docs/comandos/pasadas.md): proponer pasadas de mazmorra a partir de los
//! logs del juego (solo lectura) y confirmarlas o descartarlas.

use serde_json::json;
use wakfu_modelo::almacen::{Deteccion, LogVisto, Pasada, Personaje, PropuestaPasada, SubidaNivel};

use super::llamar;

/// `pasadas_detectar`: lee los logs y propone pasadas (`desde`: "AAAA-MM-DD" opcional). No escribe nada.
pub async fn detectar(desde: Option<String>, dir_logs: Option<String>) -> Result<Deteccion, String> {
    llamar("pasadas_detectar", &json!({ "desde": desde, "dir_logs": dir_logs })).await
}

/// `pasadas_confirmar`: guarda la pasada revisada, marca la propuesta como vista y aprende el jefe.
pub async fn confirmar(propuesta: &PropuestaPasada, pasada: &Pasada) -> Result<Pasada, String> {
    llamar("pasadas_confirmar", &json!({ "propuesta": propuesta, "pasada": pasada })).await
}

/// `pasadas_descartar`: la propuesta no se vuelve a proponer como pendiente.
pub async fn descartar(clave: &str, fecha: &str) -> Result<LogVisto, String> {
    llamar("pasadas_descartar", &json!({ "clave": clave, "fecha": fecha })).await
}

/// `pasadas_reabrir`: «Volver a pendientes» (devuelve si estaba marcada).
pub async fn reabrir(clave: &str) -> Result<bool, String> {
    llamar("pasadas_reabrir", &json!({ "clave": clave })).await
}

/// `pasadas_completar`: la pasada ya registrada con las misiones propuestas que le faltaban. No guarda.
pub async fn completar(propuesta: &PropuestaPasada, pasada_id: &str) -> Result<Pasada, String> {
    llamar("pasadas_completar", &json!({ "propuesta": propuesta, "pasada_id": pasada_id })).await
}

/// `pasadas_subir_niveles`: pone a cada personaje el nivel que muestran los logs.
pub async fn subir_niveles(subidas: &[SubidaNivel]) -> Result<Vec<Personaje>, String> {
    llamar("pasadas_subir_niveles", &json!({ "subidas": subidas })).await
}
