//! Comandos del almacén (docs/comandos/almacen.md): leer y guardar cualquier colección.
//!
//! Son genéricos por colección (`coleccion`: "personajes", "builds", "pasadas"…, ver
//! `wakfu_modelo::almacen::Coleccion`; se aceptan también los nombres antiguos como "chars").
//! Los documentos viajan como JSON con los nombres de campo en español de `wakfu_modelo`; la
//! interfaz los convierte a su tipo (`Personaje`, `Build`, `Pasada`…).
//!
//! Tras cada escritura se emite el evento `datos` con el nombre de la colección.
//! Nunca se tiene el candado del almacén cogido mientras se emite.
//
use std::path::PathBuf;
use std::sync::MutexGuard;

use serde_json::Value;
use tauri::{AppHandle, Emitter, State};
use wakfu_almacen::Almacen;
use wakfu_modelo::almacen::{Coleccion, ResumenImportacion};
use wakfu_modelo::builds::Build;

use crate::estado::Estado;

/// El almacén, con un mensaje claro si el candado quedó envenenado.
pub(crate) fn bloquear<'a>(estado: &'a State<'_, Estado>) -> Result<MutexGuard<'a, Almacen>, String> {
    estado.almacen.lock().map_err(|_| "La base de datos se quedó bloqueada por un error anterior. Reinicia la app.".to_string())
}

/// Avisa a la interfaz de que cambió una colección (evento `datos`).
pub(crate) fn avisar(app: &AppHandle, col: Coleccion) {
    let _ = app.emit("datos", col.nombre());
}

fn col(nombre: &str) -> Result<Coleccion, String> {
    wakfu_almacen::coleccion(nombre).map_err(|e| e.to_string())
}

/// Todos los documentos de una colección, en su orden.
#[tauri::command(rename_all = "snake_case")]
pub fn almacen_listar(estado: State<'_, Estado>, coleccion: String) -> Result<Vec<Value>, String> {
    let c = col(&coleccion)?;
    bloquear(&estado)?.listar_json(c).map_err(|e| e.to_string())
}

/// Un documento por id (`null` si no existe).
#[tauri::command(rename_all = "snake_case")]
pub fn almacen_obtener(estado: State<'_, Estado>, coleccion: String, id: String) -> Result<Option<Value>, String> {
    let c = col(&coleccion)?;
    bloquear(&estado)?.obtener_json(c, &id).map_err(|e| e.to_string())
}

/// Crea o reemplaza un documento entero. Sin `id` (o con `id` vacío) se crea uno nuevo.
/// Devuelve el documento tal como quedó guardado (con su `id`). Emite `datos`.
#[tauri::command(rename_all = "snake_case")]
pub fn almacen_guardar(app: AppHandle, estado: State<'_, Estado>, coleccion: String, doc: Value) -> Result<Value, String> {
    let c = col(&coleccion)?;
    let guardado = bloquear(&estado)?.guardar_json(c, doc).map_err(|e| e.to_string())?;
    avisar(&app, c);
    Ok(guardado)
}

/// Cambia solo algunos campos de un documento (los objetos anidados se combinan, las listas se
/// reemplazan). Devuelve el documento entero ya guardado. Emite `datos`.
#[tauri::command(rename_all = "snake_case")]
pub fn almacen_actualizar(
    app: AppHandle,
    estado: State<'_, Estado>,
    coleccion: String,
    id: String,
    cambios: Value,
) -> Result<Value, String> {
    let c = col(&coleccion)?;
    let guardado = bloquear(&estado)?.actualizar_json(c, &id, &cambios).map_err(|e| e.to_string())?;
    avisar(&app, c);
    Ok(guardado)
}

/// Borra un documento. Devuelve si existía. Emite `datos` (si existía).
#[tauri::command(rename_all = "snake_case")]
pub fn almacen_borrar(app: AppHandle, estado: State<'_, Estado>, coleccion: String, id: String) -> Result<bool, String> {
    let c = col(&coleccion)?;
    let existia = bloquear(&estado)?.borrar_json(c, &id).map_err(|e| e.to_string())?;
    if existia {
        avisar(&app, c);
    }
    Ok(existia)
}

/// Marca (o desmarca) que tienes una pieza (`sublimacion: false`) o una sublimación
/// (`sublimacion: true`) de una build, por su posición. Devuelve la build guardada. Emite `datos` ("builds").
#[tauri::command(rename_all = "snake_case")]
pub fn almacen_pieza_tengo(
    app: AppHandle,
    estado: State<'_, Estado>,
    build_id: String,
    indice: usize,
    sublimacion: bool,
    tengo: bool,
) -> Result<Build, String> {
    let b = bloquear(&estado)?.pieza_tengo(&build_id, indice, sublimacion, tengo).map_err(|e| e.to_string())?;
    avisar(&app, Coleccion::Builds);
    Ok(b)
}

/// Importa los datos de la app anterior (`~/.config/wakfu-overlay/datos/*.json`, o `dir`).
/// Solo funciona con la base vacía. Emite `datos` por cada colección importada.
#[tauri::command(rename_all = "snake_case")]
pub fn almacen_importar_antiguo(app: AppHandle, estado: State<'_, Estado>, dir: Option<String>) -> Result<ResumenImportacion, String> {
    let dir = dir.map(PathBuf::from).unwrap_or_else(wakfu_almacen::carpeta_datos_antiguos);
    let resumen = bloquear(&estado)?.importar_json_antiguo(&dir).map_err(|e| e.to_string())?;
    for c in resumen.colecciones.keys().filter_map(|n| Coleccion::desde_nombre(n)) {
        avisar(&app, c);
    }
    Ok(resumen)
}
