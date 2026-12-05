//! Comandos de «catalogo» (ver docs/comandos/catalogo.md): objetos del juego, tipos, runas y
//! sublimaciones. Sin catálogo descargado, los que lo necesitan devuelven un error en español.

#![allow(dead_code)] // algunas funciones quedan listas para otras pantallas

use serde_json::json;
use wakfu_modelo::catalogo::{EstadoCatalogo, Filtro, Objeto, ObjetoResumen, Ranura, Runa, Stat, SublimacionCatalogo, Tipo};

use super::{llamar, llamar0};

/// `catalogo_estado`: ¿hay catálogo y de qué versión? (no falla)
pub async fn estado() -> Result<EstadoCatalogo, String> {
    llamar0("catalogo_estado").await
}

/// `catalogo_recargar`: vuelve a leer `data/catalogo/catalogo.json`.
pub async fn recargar() -> Result<EstadoCatalogo, String> {
    llamar0("catalogo_recargar").await
}

/// `catalogo_buscar`: objetos que cumplen el filtro.
pub async fn buscar(filtro: &Filtro) -> Result<Vec<ObjetoResumen>, String> {
    llamar("catalogo_buscar", &json!({ "filtro": filtro })).await
}

/// `catalogo_objeto`: un objeto por id (`None` si no existe).
pub async fn objeto(id: u32) -> Result<Option<Objeto>, String> {
    llamar("catalogo_objeto", &json!({ "id": id })).await
}

/// `catalogo_por_nombre`: objetos con ese nombre exacto (sin tildes ni mayúsculas).
pub async fn por_nombre(nombre: &str) -> Result<Vec<Objeto>, String> {
    llamar("catalogo_por_nombre", &json!({ "nombre": nombre })).await
}

/// `catalogo_ranuras`: ranuras del personaje en orden de dibujo (funciona sin catálogo).
pub async fn ranuras() -> Result<Vec<Ranura>, String> {
    llamar0("catalogo_ranuras").await
}

/// `catalogo_tipos`: tipos de objeto (con `dos_manos`).
pub async fn tipos() -> Result<Vec<Tipo>, String> {
    llamar0("catalogo_tipos").await
}

/// `catalogo_stats`: todas las características (funciona sin catálogo).
pub async fn stats() -> Result<Vec<Stat>, String> {
    llamar0("catalogo_stats").await
}

/// `catalogo_runas`: las runas con su valor por nivel.
pub async fn runas() -> Result<Vec<Runa>, String> {
    llamar0("catalogo_runas").await
}

/// `catalogo_niveles_runa`: nivel mínimo de pieza para cada nivel de runa.
pub async fn niveles_runa() -> Result<Vec<u32>, String> {
    llamar0("catalogo_niveles_runa").await
}

/// `catalogo_sublimaciones`: todas las sublimaciones con sus engarces.
pub async fn sublimaciones() -> Result<Vec<SublimacionCatalogo>, String> {
    llamar0("catalogo_sublimaciones").await
}
