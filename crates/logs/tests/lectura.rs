//! Pruebas de la lectura de logs: solo lectura, líneas viejas/nuevas, rotación y partir líneas.
//! Usan una carpeta temporal propia (nunca la del juego ni ~/.config/wakfu-overlay).

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use chrono::{Local, TimeZone, Timelike};
use wakfu_logs::{date_line, es_canal_info, split_channel, split_line, LogWatcher};

fn carpeta(nombre: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("wakfu-logs-prueba-{}-{nombre}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).expect("carpeta temporal");
    d
}

fn agregar(path: &PathBuf, texto: &str) {
    let mut f = OpenOptions::new().create(true).append(true).open(path).expect("abrir para la prueba");
    f.write_all(texto.as_bytes()).expect("escribir en la prueba");
}

#[test]
fn lo_que_ya_estaba_es_viejo_y_lo_que_llega_despues_es_nuevo() {
    let d = carpeta("viejas");
    let log = d.join("wakfu.log");
    agregar(&log, "uno\ndos\ntres a medias");
    let mut w = LogWatcher::new(&d, true);
    let (b, _) = w.poll();
    assert_eq!(b.len(), 1);
    assert_eq!(b[0].lines, vec!["uno", "dos"]);
    assert_eq!(b[0].viejas, 2);
    assert!(b[0].nuevas().is_empty());

    // la línea a medias se termina después de abrir: cuenta como nueva
    agregar(&log, "\ncuatro\n");
    let (b, _) = w.poll();
    assert_eq!(b[0].lines, vec!["tres a medias", "cuatro"]);
    assert_eq!(b[0].nuevas(), &["tres a medias".to_string(), "cuatro".to_string()]);
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn solo_nuevos_empieza_al_final() {
    let d = carpeta("solo-nuevos");
    let log = d.join("wakfu.log");
    agregar(&log, "viejo\n");
    let mut w = LogWatcher::new(&d, false);
    assert!(w.poll().0.is_empty());
    agregar(&log, "nuevo\n");
    let (b, _) = w.poll();
    assert_eq!(b[0].nuevas(), &["nuevo".to_string()]);
    let _ = fs::remove_dir_all(&d);
}

#[cfg(unix)]
#[test]
fn la_rotacion_sigue_el_mismo_archivo_y_el_nuevo_es_todo_nuevo() {
    let d = carpeta("rotacion");
    let log = d.join("wakfu.log");
    agregar(&log, "a\n");
    let mut w = LogWatcher::new(&d, true);
    let (b, _) = w.poll();
    let id = b[0].id;
    // el «juego» rota: renombra y abre uno nuevo (esto lo hace la prueba, nunca el programa)
    fs::rename(&log, d.join("wakfu.log.1")).expect("renombrar en la prueba");
    agregar(&d.join("wakfu.log.1"), "b\n");
    agregar(&log, "c\n");
    let (b, gone) = w.poll();
    assert!(gone.is_empty());
    let viejo = b.iter().find(|x| x.id == id).expect("el archivo renombrado sigue siendo la misma fuente");
    assert_eq!(viejo.lines, vec!["b"]);
    assert_eq!(viejo.nuevas().len(), 1);
    let nuevo = b.iter().find(|x| x.id != id).expect("el archivo nuevo es otra fuente");
    assert_eq!(nuevo.viejas, 0);
    assert_eq!(nuevo.lines, vec!["c"]);
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn partir_lineas() {
    let line = " INFO 10:00:05,123 [AWT-EventQueue-0] (aOb:174) - [Información (juego)] Has recogido 1x Botas de mimut .";
    let (ts, msg) = split_line(line).expect("línea de wakfu.log");
    assert_eq!(ts, "10:00:05");
    let (canal, texto) = split_channel(msg).expect("canal");
    assert_eq!(canal, "Información (juego)");
    assert_eq!(texto, "Has recogido 1x Botas de mimut .");
    assert!(es_canal_info(canal));
    assert!(!es_canal_info("Información (combate)"));
    assert_eq!(split_line("10:00:05,1 - hola"), Some(("10:00:05", "hola")));
    assert!(split_line("basura").is_none());
}

#[test]
fn fecha_de_una_linea_relativa_a_la_modificacion() {
    let referencia = Local.with_ymd_and_hms(2026, 11, 12, 0, 30, 0).single().expect("fecha");
    let antes = date_line("23:50:00", referencia).expect("hora");
    assert_eq!(antes.date_naive(), referencia.date_naive().pred_opt().expect("ayer"));
    let hoy = date_line("00:29:59", referencia).expect("hora");
    assert_eq!((hoy.date_naive(), hoy.hour(), hoy.minute()), (referencia.date_naive(), 0, 29));
    assert!(date_line("no es hora", referencia).is_none());
}
