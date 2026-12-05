//! El Core solo entrega para el botín las líneas de `[Información (juego)]` escritas después de
//! abrir el programa. Usa una carpeta temporal propia (nunca la del juego).

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use wakfu_combate::Core;

fn agregar(path: &Path, texto: &str) {
    let mut f = OpenOptions::new().create(true).append(true).open(path).expect("abrir para la prueba");
    f.write_all(texto.as_bytes()).expect("escribir en la prueba");
}

fn info(ts: &str, body: &str) -> String {
    format!(" INFO {ts},100 [AWT-EventQueue-0] (aOb:174) - [Información (juego)] {body}\n")
}

#[test]
fn solo_las_lineas_nuevas_van_al_botin() {
    let d = std::env::temp_dir().join(format!("wakfu-combate-prueba-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).expect("carpeta temporal");
    let log = d.join("wakfu.log");
    agregar(&log, &info("10:00:00", "Has recogido 1x Botas viejas ."));
    let mut core = Core::new(&d, true, &d.join("assets"), &d.join("monstruos.txt"), None);
    let l = core.poll_lineas();
    assert_eq!(l.lineas, 1);
    assert!(l.info_nuevas.is_empty(), "lo que ya estaba escrito no cuenta");

    agregar(&log, &info("10:00:05", "Has recogido 1x Botas nuevas ."));
    agregar(&log, " INFO 10:00:06,100 [AWT-EventQueue-0] (aOb:174) - [Información (combate)] X lanza el hechizo Y.\n");
    let l = core.poll_lineas();
    assert_eq!(l.lineas, 2);
    assert_eq!(l.info_nuevas.len(), 1);
    assert!(l.info_nuevas[0].linea.contains("Botas nuevas"));
    let _ = fs::remove_dir_all(&d);
}
