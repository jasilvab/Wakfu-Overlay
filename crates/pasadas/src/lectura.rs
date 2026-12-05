//! Lectura de los logs del juego en modo SOLO LECTURA.
//!
//! Cada archivo se abre solo para leer, se lee de una vez y se cierra enseguida: nunca se
//! escribe, borra ni renombra nada en la carpeta del juego.
//!
// La lectura en sí (solo lectura, cerrar enseguida) y la carpeta por defecto son las de
// wakfu-logs. Aquí solo se leen los archivos enteros y se les pone fecha, que es lo que
// necesita el detector (el overlay, en cambio, sigue los archivos poco a poco).

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use chrono::{DateTime, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime};
use regex::Regex;

/// Lo más que se lee de cada archivo.
const MAX_BYTES: u64 = 64 * 1024 * 1024;
/// Hacia atrás, un salto de hora de más de 6 h es un cambio de día.
const SALTO_DIA: i64 = 6 * 3600;

/// Carpeta de logs del juego por defecto (la de wakfu-logs).
pub fn carpeta_logs_por_defecto() -> PathBuf {
    wakfu_logs::default_log_dir()
}

/// Lee un archivo entero (hasta 64 MB) en solo lectura y lo cierra (wakfu-logs).
fn leer_solo_lectura(ruta: &Path) -> std::io::Result<Vec<u8>> {
    wakfu_logs::read_only_chunk(ruta, 0, MAX_BYTES)
}

/// `base` y sus rotaciones (`base.1`, `base.2`…), del más antiguo al más reciente.
pub(crate) fn archivos(dir: &Path, base: &str) -> Vec<(PathBuf, SystemTime)> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<(PathBuf, SystemTime)> = rd
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n == base
                || n.strip_prefix(base)
                    .and_then(|r| r.strip_prefix('.'))
                    .is_some_and(|r| !r.is_empty() && r.chars().all(|c| c.is_ascii_digit()))
        })
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            m.is_file().then(|| (e.path(), m.modified().unwrap_or(SystemTime::UNIX_EPOCH)))
        })
        .collect();
    out.sort_by_key(|(_, m)| *m);
    out
}

/// Lee un archivo y pone fecha a cada línea que encaja con `patron` (grupos: hora, minuto,
/// segundo, cuerpo). El log solo trae la hora: la fecha se deduce hacia atrás desde la fecha de
/// modificación del archivo, restando un día cada vez que la hora salta hacia atrás más de 6 h.
pub(crate) fn lineas_con_fecha(ruta: &Path, modificado: SystemTime, patron: &Regex) -> Vec<(NaiveDateTime, String)> {
    let Ok(bytes) = leer_solo_lectura(ruta) else { return Vec::new() };
    let texto = String::from_utf8_lossy(&bytes);
    let dia = DateTime::<Local>::from(modificado).date_naive();
    fechar(texto.lines(), dia, patron)
}

/// Pone fecha a las líneas (ver [`lineas_con_fecha`]); `dia` es el de la última línea.
pub(crate) fn fechar<'a>(lineas: impl Iterator<Item = &'a str>, dia: NaiveDate, patron: &Regex) -> Vec<(NaiveDateTime, String)> {
    let mut con_hora: Vec<(i64, String)> = Vec::new();
    for linea in lineas {
        let linea = linea.trim_end_matches('\r');
        let Some(c) = patron.captures(linea) else { continue };
        let num = |i: usize| c.get(i).and_then(|m| m.as_str().parse::<i64>().ok()).unwrap_or(0);
        let segundos = num(1) * 3600 + num(2) * 60 + num(3);
        con_hora.push((segundos, c.get(4).map(|m| m.as_str().to_string()).unwrap_or_default()));
    }
    let mut dia = dia;
    let mut despues: Option<i64> = None;
    let mut out = Vec::with_capacity(con_hora.len());
    for (segundos, cuerpo) in con_hora.into_iter().rev() {
        if despues.is_some_and(|d| segundos - d > SALTO_DIA) {
            dia = dia.pred_opt().unwrap_or(dia);
        }
        despues = Some(segundos);
        out.push((dia.and_time(NaiveTime::MIN) + Duration::seconds(segundos), cuerpo));
    }
    out.reverse();
    out
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn medianoche() {
        let re = Regex::new(r"^(\d{1,2}):(\d{2}):(\d{2}),\d+\s+-\s+(.*)$").unwrap();
        let lineas = ["23:50:00,1 - a", "basura", "23:59:59,2 - b", "00:00:10,3 - c", "03:00:00,4 - d"];
        let dia = NaiveDate::from_ymd_opt(2026, 11, 11).unwrap();
        let r = fechar(lineas.into_iter(), dia, &re);
        let fechas: Vec<String> = r.iter().map(|(f, c)| format!("{} {c}", f.format("%d %H:%M"))).collect();
        assert_eq!(fechas, ["10 23:50 a", "10 23:59 b", "11 00:00 c", "11 03:00 d"]);
    }
}
