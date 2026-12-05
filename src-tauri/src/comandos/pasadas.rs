//! Comandos del detector de pasadas (docs/comandos/pasadas.md).
//!
//! `pasadas_detectar` lee los logs del juego SOLO PARA LEER (los abre y los cierra enseguida) y
//! propone pasadas; el resto guarda en el almacén lo que decide la persona (confirmar,
//! descartar, volver a pendientes) usando las funciones puras de `wakfu_pasadas`.
//!
use std::path::PathBuf;

use chrono::NaiveDate;
use tauri::{AppHandle, State};
use wakfu_modelo::almacen::{Coleccion, Deteccion, LogVisto, Pasada, Personaje, PropuestaPasada, SubidaNivel};
use wakfu_pasadas::{Contexto, Opciones};

use super::almacen::{avisar, bloquear};
use crate::estado::Estado;

fn texto<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Lee los logs (solo lectura) y propone pasadas. `desde`: "AAAA-MM-DD" (opcional);
/// `dir_logs`: carpeta de los logs (por defecto la del juego).
#[tauri::command(rename_all = "snake_case")]
pub async fn pasadas_detectar(estado: State<'_, Estado>, desde: Option<String>, dir_logs: Option<String>) -> Result<Deteccion, String> {
    let desde = match desde.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(s) => Some(NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|_| format!("La fecha «{s}» no es válida: usa AAAA-MM-DD"))?),
        None => None,
    };
    // por defecto, la carpeta con la que arrancó la app (`--log` o la del juego)
    let dir = dir_logs.map(PathBuf::from).unwrap_or_else(|| estado.logs.clone());
    if !dir.is_dir() {
        return Err(format!("No encuentro la carpeta de los logs del juego: {}", dir.display()));
    }
    // copia de lo guardado y se suelta el candado antes de leer los logs
    let (mazmorras, pasadas, personajes, amigos, equipos, vistos) = {
        let a = bloquear(&estado)?;
        (
            a.mazmorras().map_err(texto)?,
            a.pasadas().map_err(texto)?,
            a.personajes().map_err(texto)?,
            a.amigos().map_err(texto)?,
            a.equipos().map_err(texto)?,
            a.logs_vistos().map_err(texto)?,
        )
    };
    tauri::async_runtime::spawn_blocking(move || {
        let ctx = Contexto {
            mazmorras: &mazmorras,
            pasadas: &pasadas,
            personajes: &personajes,
            amigos: &amigos,
            equipos: &equipos,
            vistos: &vistos,
        };
        wakfu_pasadas::analizar(&dir, &ctx, &Opciones { desde })
    })
    .await
    .map_err(|e| format!("No pude leer los logs: {e}"))
}

/// Confirma una propuesta con la pasada que revisó la persona (`pasada`, normalmente
/// `propuesta.borrador` con cambios; con `id` si completa una ya registrada). Guarda la pasada,
/// marca la propuesta como vista y, si hace falta, aprende el jefe en la mazmorra.
/// Devuelve la pasada guardada. Emite `datos`: "pasadas", "logs_vistos" y, si aprendió el jefe, "mazmorras".
#[tauri::command(rename_all = "snake_case")]
pub fn pasadas_confirmar(app: AppHandle, estado: State<'_, Estado>, propuesta: PropuestaPasada, pasada: Pasada) -> Result<Pasada, String> {
    if pasada.personajes.is_empty() && pasada.amigos.is_empty() {
        return Err("Elige al menos un personaje antes de guardar la pasada.".into());
    }
    let (guardada, aprendio) = {
        let mut a = bloquear(&estado)?;
        let mazmorras = a.mazmorras().map_err(texto)?;
        let c = wakfu_pasadas::confirmar(&propuesta, pasada, &mazmorras);
        let aprendio = c.mazmorra.is_some();
        (a.guardar_confirmacion(&c).map_err(texto)?, aprendio)
    };
    avisar(&app, Coleccion::Pasadas);
    avisar(&app, Coleccion::LogsVistos);
    if aprendio {
        avisar(&app, Coleccion::Mazmorras);
    }
    Ok(guardada)
}

/// Descarta una propuesta (no se vuelve a proponer). Devuelve la marca guardada. Emite `datos` ("logs_vistos").
#[tauri::command(rename_all = "snake_case")]
pub fn pasadas_descartar(app: AppHandle, estado: State<'_, Estado>, clave: String, fecha: String) -> Result<LogVisto, String> {
    let v = wakfu_pasadas::descartar(&clave, &fecha);
    let v = bloquear(&estado)?.guardar(&v).map_err(texto)?;
    avisar(&app, Coleccion::LogsVistos);
    Ok(v)
}

/// Vuelve a dejar pendiente una propuesta confirmada o descartada (no borra la pasada guardada).
/// Devuelve si estaba marcada. Emite `datos` ("logs_vistos").
#[tauri::command(rename_all = "snake_case")]
pub fn pasadas_reabrir(app: AppHandle, estado: State<'_, Estado>, clave: String) -> Result<bool, String> {
    let existia = bloquear(&estado)?.borrar::<LogVisto>(&clave).map_err(texto)?;
    if existia {
        avisar(&app, Coleccion::LogsVistos);
    }
    Ok(existia)
}

/// «Completar la que ya tengo»: la pasada `pasada_id` con las misiones propuestas que le faltan.
/// No guarda nada: la interfaz la enseña en el formulario y la guarda con `pasadas_confirmar`.
#[tauri::command(rename_all = "snake_case")]
pub fn pasadas_completar(estado: State<'_, Estado>, propuesta: PropuestaPasada, pasada_id: String) -> Result<Pasada, String> {
    let existente =
        bloquear(&estado)?.obtener::<Pasada>(&pasada_id).map_err(texto)?.ok_or_else(|| "Esa pasada ya no existe.".to_string())?;
    Ok(wakfu_pasadas::completar(&existente, &propuesta))
}

/// Pone a cada personaje el nivel que muestran los logs (solo si es mayor que el guardado).
/// Devuelve los personajes cambiados. Emite `datos` ("personajes") si cambió alguno.
#[tauri::command(rename_all = "snake_case")]
pub fn pasadas_subir_niveles(app: AppHandle, estado: State<'_, Estado>, subidas: Vec<SubidaNivel>) -> Result<Vec<Personaje>, String> {
    let mut cambiados = Vec::new();
    {
        let mut a = bloquear(&estado)?;
        for s in &subidas {
            let Some(p) = a.obtener::<Personaje>(&s.personaje_id).map_err(texto)? else { continue };
            if s.nivel_nuevo > p.nivel {
                cambiados.push(a.actualizar::<Personaje>(&p.id, &serde_json::json!({ "nivel": s.nivel_nuevo })).map_err(texto)?);
            }
        }
    }
    if !cambiados.is_empty() {
        avisar(&app, Coleccion::Personajes);
    }
    Ok(cambiados)
}
