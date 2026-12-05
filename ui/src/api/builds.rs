//! Comandos de «builds» (ver docs/comandos/builds.md): cálculo de una build tal como está en el
//! editor. No guardan nada (guardar es de `almacen_*`) y no fallan.

#![allow(dead_code)] // algunas funciones quedan listas para otras pantallas

use serde_json::json;
use wakfu_modelo::builds::Build;
use wakfu_modelo::calculo::{AvisoValidacion, Danio, DefAptitud, Hechizo, RamaAptitudes, Totales};

use super::{llamar, llamar0};

/// `builds_calcular`: características finales con su desglose, aptitudes usadas y avisos.
pub async fn calcular(build: &Build) -> Result<Totales, String> {
    llamar("builds_calcular", &json!({ "build": build })).await
}

/// `builds_validar`: solo los avisos de la build.
pub async fn validar(build: &Build) -> Result<Vec<AvisoValidacion>, String> {
    llamar("builds_validar", &json!({ "build": build })).await
}

/// `builds_danio`: daño estimado de un hechizo con esta build.
pub async fn danio(build: &Build, hechizo: &Hechizo) -> Result<Danio, String> {
    llamar("builds_danio", &json!({ "build": build, "hechizo": hechizo })).await
}

/// `builds_aptitudes`: definiciones para dibujar el editor de aptitudes.
pub async fn aptitudes() -> Result<Vec<DefAptitud>, String> {
    llamar0("builds_aptitudes").await
}

/// `builds_limites_aptitudes`: puntos por rama a ese nivel (`None` = 245).
pub async fn limites_aptitudes(nivel: Option<u32>) -> Result<Vec<RamaAptitudes>, String> {
    llamar("builds_limites_aptitudes", &json!({ "nivel": nivel })).await
}
