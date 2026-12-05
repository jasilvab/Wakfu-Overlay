//! Pruebas del detector de botín con líneas en el formato real de wakfu.log (cliente en español).

use chrono::{Local, TimeZone};
use wakfu_botin::{normalizar, recogida, Detector, RANURA_SUBLIMACION};
use wakfu_modelo::botin::TipoAviso;
use wakfu_modelo::builds::{Build, Pieza, Sublimacion};

fn info(ts: &str, body: &str) -> String {
    format!(" INFO {ts},100 [AWT-EventQueue-0] (aOb:174) - [Información (juego)] {body}")
}

fn referencia() -> chrono::DateTime<Local> {
    Local.with_ymd_and_hms(2026, 11, 12, 3, 30, 0).single().expect("fecha")
}

fn pieza(nombre: &str, tengo: bool) -> Pieza {
    Pieza {
        ranura: "LEGS".into(),
        ranura_nombre: "Botas".into(),
        nombre: nombre.into(),
        rareza: "MYTHIC".into(),
        tengo,
        ..Default::default()
    }
}

fn build(id: &str, nombre: &str, estado: &str, piezas: Vec<Pieza>) -> Build {
    Build { id: id.into(), nombre: nombre.into(), estado: estado.into(), personaje_id: Some("c-1".into()), piezas, ..Default::default() }
}

fn personajes() -> Vec<(String, String)> {
    vec![("c-1".into(), "Logolidas".into())]
}

#[test]
fn lee_la_recogida() {
    let l = info("03:19:45", "Has recogido 1x Botas de mimut .");
    let r = recogida(&l).expect("recogida");
    assert_eq!((r.hora, r.cantidad, r.objeto), ("03:19:45", 1, "Botas de mimut"));
    // otro canal: nada
    let combate = l.replace("Información (juego)", "Información (combate)");
    assert!(recogida(&combate).is_none());
    assert!(recogida(&info("03:19:45", "La misión X ha comenzado")).is_none());
}

#[test]
fn compara_sin_tildes_ni_mayusculas() {
    assert_eq!(normalizar("  Capa  del Jalató’n "), "capa del jalato'n");
    let builds = vec![build("b-1", "Ocra fuego", "Objetivo", vec![pieza("Capa del Jalatón", false)])];
    let mut d = Detector::new();
    let a = d.linea(&info("03:19:45", "Has recogido 1x CAPA DEL JALATON ."), referencia(), &builds, &personajes()).expect("aviso");
    assert_eq!(a.tipo, TipoAviso::Necesitas);
    assert_eq!(a.objeto, "CAPA DEL JALATON");
    assert_eq!(a.hora, "03:19:45");
    assert_eq!(a.cantidad, 1);
    assert!(!a.visto);
    assert!(a.id.starts_with("a-"));
    assert_eq!(a.ts, Local.with_ymd_and_hms(2026, 11, 12, 3, 19, 45).single().expect("fecha").timestamp());
    let b = &a.builds[0];
    assert_eq!((b.build_id.as_str(), b.build.as_str(), b.personaje.as_deref()), ("b-1", "Ocra fuego", Some("Logolidas")));
    assert_eq!((b.ranura.as_str(), b.rareza.as_str(), b.tengo, b.indice, b.sublimacion), ("Botas", "MYTHIC", false, 0, false));
}

#[test]
fn necesitas_gana_a_repetido_y_sin_build_no_hay_aviso() {
    let builds = vec![
        build("b-1", "Ya la tengo", "En progreso", vec![pieza("Botas de mimut", true)]),
        build("b-2", "La busco", "Objetivo", vec![pieza("Casco", true), pieza("Botas de mimut", false)]),
    ];
    let mut d = Detector::new();
    let a = d.linea(&info("03:00:00", "Has recogido 1x Botas de mimut ."), referencia(), &builds, &personajes()).expect("aviso");
    assert_eq!(a.tipo, TipoAviso::Necesitas);
    assert_eq!(a.builds.len(), 2);
    assert_eq!((a.builds[0].build_id.as_str(), a.builds[0].indice, a.builds[0].tengo), ("b-2", 1, false));
    assert!(a.builds[1].tengo);

    assert!(d.linea(&info("03:00:05", "Has recogido 3x Trigo ."), referencia(), &builds, &personajes()).is_none());
}

#[test]
fn repetido_si_todas_la_tienen_y_las_completas_no_cuentan() {
    let builds = vec![
        build("b-1", "Ya la tengo", "Objetivo", vec![pieza("Botas de mimut", true)]),
        build("b-2", "Completa", "Completa", vec![pieza("Botas de mimut", false)]),
    ];
    let mut d = Detector::new();
    let a = d.linea(&info("03:00:00", "Has recogido 1x Botas de mimut ."), referencia(), &builds, &personajes()).expect("aviso");
    assert_eq!(a.tipo, TipoAviso::Repetido);
    assert_eq!(a.builds.len(), 1);

    let solo_completa = vec![build("b-2", "Completa", "Completa", vec![pieza("Botas de mimut", false)])];
    assert!(d.linea(&info("03:10:00", "Has recogido 1x Botas de mimut ."), referencia(), &solo_completa, &[]).is_none());
}

#[test]
fn sublimaciones_tambien() {
    let mut b = build("b-1", "Sram", "Objetivo", vec![]);
    b.personaje_id = None;
    b.sublimaciones = vec![Sublimacion { nombre: "Influencia III".into(), rareza: "LEGENDARY".into(), tengo: false, ..Default::default() }];
    let mut d = Detector::new();
    let a = d.linea(&info("03:00:00", "Has recogido 1x Influencia III ."), referencia(), &[b], &personajes()).expect("aviso");
    assert_eq!(a.tipo, TipoAviso::Necesitas);
    let ab = &a.builds[0];
    assert!(ab.sublimacion);
    assert_eq!((ab.ranura.as_str(), ab.rareza.as_str(), ab.personaje.as_deref()), (RANURA_SUBLIMACION, "LEGENDARY", None));
}

#[test]
fn con_heroes_la_misma_linea_no_repite_el_aviso() {
    let builds = vec![build("b-1", "Ocra", "Objetivo", vec![pieza("Botas de mimut", false)])];
    let mut d = Detector::new();
    let l = info("03:19:45", "Has recogido 1x Botas de mimut .");
    assert!(d.linea(&l, referencia(), &builds, &personajes()).is_some());
    assert!(d.linea(&l, referencia(), &builds, &personajes()).is_none());
    assert!(d.linea(&l, referencia(), &builds, &personajes()).is_none());
    // otra recogida más tarde sí avisa
    let otra = info("03:25:00", "Has recogido 1x Botas de mimut .");
    let a = d.linea(&otra, referencia(), &builds, &personajes()).expect("aviso");
    assert_ne!(a.id, "");
}
