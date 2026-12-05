//! Comandos del catálogo de objetos del juego (docs/comandos/catalogo.md).
//!
//! El catálogo vive en `Estado.catalogo` (None si aún no se descargó con
//! `wakfu-tools descargar --solo catalogo`). Se clona el `Arc` y se suelta el candado enseguida.

use std::sync::Arc;

use tauri::State;
use wakfu_catalogo::Catalogo;
use wakfu_modelo::catalogo::{EstadoCatalogo, Filtro, Objeto, ObjetoResumen, Ranura, Runa, Stat, SublimacionCatalogo, Tipo, RANURAS};

use crate::estado::Estado;

const SIN_CATALOGO: &str = "Aún no tienes el catálogo de objetos. Descárgalo con «wakfu-tools descargar --solo catalogo».";

/// El catálogo cargado (si lo hay), sin dejar cogido el candado.
pub fn catalogo_actual(estado: &Estado) -> Option<Arc<Catalogo>> {
    estado.catalogo.read().ok().and_then(|c| c.clone())
}

fn exigir(estado: &Estado) -> Result<Arc<Catalogo>, String> {
    catalogo_actual(estado).ok_or_else(|| SIN_CATALOGO.to_string())
}

/// ¿Hay catálogo? Versión, fecha y cuántos objetos, runas y sublimaciones tiene.
#[tauri::command(rename_all = "snake_case")]
pub fn catalogo_estado(estado: State<'_, Estado>) -> EstadoCatalogo {
    catalogo_actual(&estado).map(|c| c.estado()).unwrap_or_default()
}

/// Vuelve a leer `data/catalogo/catalogo.json` (después de descargarlo de nuevo).
#[tauri::command(rename_all = "snake_case")]
pub fn catalogo_recargar(estado: State<'_, Estado>) -> Result<EstadoCatalogo, String> {
    let nuevo = Catalogo::cargar(&estado.data()).map_err(|e| e.to_string())?;
    let resumen = nuevo.estado();
    let mut c = estado.catalogo.write().map_err(|_| "No pude recargar el catálogo (error interno).".to_string())?;
    *c = Some(Arc::new(nuevo));
    Ok(resumen)
}

/// Busca objetos con un filtro (texto sin tildes, ranura, tipo, nivel, rarezas, características, orden).
#[tauri::command(rename_all = "snake_case")]
pub fn catalogo_buscar(estado: State<'_, Estado>, filtro: Filtro) -> Result<Vec<ObjetoResumen>, String> {
    Ok(exigir(&estado)?.buscar(&filtro))
}

/// Un objeto completo por su id (None si no existe).
#[tauri::command(rename_all = "snake_case")]
pub fn catalogo_objeto(estado: State<'_, Estado>, id: u32) -> Result<Option<Objeto>, String> {
    Ok(exigir(&estado)?.objeto(id).cloned())
}

/// Objetos con ese nombre exacto (sin tildes ni mayúsculas); puede haber varios (rarezas, niveles).
#[tauri::command(rename_all = "snake_case")]
pub fn catalogo_por_nombre(estado: State<'_, Estado>, nombre: String) -> Result<Vec<Objeto>, String> {
    Ok(exigir(&estado)?.por_nombre(&nombre).into_iter().cloned().collect())
}

/// Ranuras del personaje en orden de dibujo (funciona aunque no haya catálogo).
#[tauri::command(rename_all = "snake_case")]
pub fn catalogo_ranuras(estado: State<'_, Estado>) -> Vec<Ranura> {
    match catalogo_actual(&estado) {
        Some(c) => c.ranuras().to_vec(),
        None => RANURAS.iter().map(|r| Ranura { clave: r.0.into(), nombre: r.1.into() }).collect(),
    }
}

/// Tipos de objeto (nombre, ranuras, dos manos), ordenados por nombre.
#[tauri::command(rename_all = "snake_case")]
pub fn catalogo_tipos(estado: State<'_, Estado>) -> Result<Vec<Tipo>, String> {
    Ok(exigir(&estado)?.tipos().into_iter().cloned().collect())
}

/// Características con su nombre en español y si son porcentaje (funciona aunque no haya catálogo).
#[tauri::command(rename_all = "snake_case")]
pub fn catalogo_stats(estado: State<'_, Estado>) -> Vec<Stat> {
    match catalogo_actual(&estado) {
        Some(c) => c.stats().to_vec(),
        None => wakfu_modelo::catalogo::STATS_CONOCIDOS
            .iter()
            .map(|(clave, nombre, pct)| Stat { clave: clave.to_string(), nombre: nombre.to_string(), pct: *pct })
            .collect(),
    }
}

/// Runas (color, valor por nivel, ranuras donde se duplican).
#[tauri::command(rename_all = "snake_case")]
pub fn catalogo_runas(estado: State<'_, Estado>) -> Result<Vec<Runa>, String> {
    Ok(exigir(&estado)?.runas().to_vec())
}

/// Nivel mínimo de pieza para cada nivel de runa (`[0, 36, 51, …]`; índice 0 = nivel 1).
#[tauri::command(rename_all = "snake_case")]
pub fn catalogo_niveles_runa(estado: State<'_, Estado>) -> Result<Vec<u32>, String> {
    Ok(exigir(&estado)?.niveles_runa().to_vec())
}

/// Sublimaciones (engarces que piden, épica/reliquia, estado y nivel).
#[tauri::command(rename_all = "snake_case")]
pub fn catalogo_sublimaciones(estado: State<'_, Estado>) -> Result<Vec<SublimacionCatalogo>, String> {
    Ok(exigir(&estado)?.sublimaciones().to_vec())
}
