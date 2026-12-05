//! Comandos del cálculo de builds (docs/comandos/builds.md).
//!
//! No guardan nada: reciben la build tal como está en el editor y devuelven el cálculo. Si no hay
//! catálogo, el cálculo usa los efectos en texto de cada pieza (los de Wakfuli).

use tauri::State;
use wakfu_modelo::builds::Build;
use wakfu_modelo::calculo::{AvisoValidacion, Danio, DefAptitud, Hechizo, RamaAptitudes, Totales};

use super::catalogo::catalogo_actual;
use crate::estado::Estado;

/// Características finales con su desglose (base, aptitudes, equipo, runas, sublimaciones,
/// conjuntos), puntos de aptitud por rama y avisos de validación.
#[tauri::command(rename_all = "snake_case")]
pub fn builds_calcular(estado: State<'_, Estado>, build: Build) -> Totales {
    let cat = catalogo_actual(&estado);
    wakfu_builds::calcular_con(&build, cat.as_deref())
}

/// Solo los avisos («dos reliquias», «pieza de nivel mayor que el personaje»…).
#[tauri::command(rename_all = "snake_case")]
pub fn builds_validar(estado: State<'_, Estado>, build: Build) -> Vec<AvisoValidacion> {
    let cat = catalogo_actual(&estado);
    wakfu_builds::validar(&build, cat.as_deref())
}

/// Daño estimado de un hechizo (la base la pone la persona) con los totales de la build.
#[tauri::command(rename_all = "snake_case")]
pub fn builds_danio(estado: State<'_, Estado>, build: Build, hechizo: Hechizo) -> Danio {
    let cat = catalogo_actual(&estado);
    let totales = wakfu_builds::calcular_con(&build, cat.as_deref());
    wakfu_builds::danio(&build, &totales, &hechizo)
}

/// Aptitudes que se pueden repartir (claves de `EditorBuild.aptitudes`, efecto y tope).
#[tauri::command(rename_all = "snake_case")]
pub fn builds_aptitudes() -> Vec<DefAptitud> {
    wakfu_builds::aptitudes::definiciones()
}

/// Puntos disponibles en cada rama a un nivel (usados = 0). Sin nivel, 245.
#[tauri::command(rename_all = "snake_case")]
pub fn builds_limites_aptitudes(nivel: Option<u32>) -> Vec<RamaAptitudes> {
    let nivel = nivel.filter(|n| *n > 0).unwrap_or(wakfu_builds::NIVEL_POR_DEFECTO);
    wakfu_builds::aptitudes::ramas(&Default::default(), nivel)
}
