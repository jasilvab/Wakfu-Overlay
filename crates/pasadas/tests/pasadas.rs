//! Pruebas del detector de pasadas con líneas de log reales (copiadas a `tests/fixtures/logs`).
//!
//! Los logs de prueba se copian a una carpeta temporal para ponerles la fecha de modificación
//! (de ella sale la fecha de cada línea). La prueba con los logs reales del juego solo los LEE.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use chrono::{Local, TimeZone};

use wakfu_modelo::almacen::*;
use wakfu_pasadas::{analizar, completar, confirmar, descartar, Contexto, Opciones};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/logs")
}

fn hora_local(a: i32, me: u32, d: u32, h: u32, mi: u32) -> SystemTime {
    Local.with_ymd_and_hms(a, me, d, h, mi, 0).single().expect("hora local válida").into()
}

/// Copia los logs de prueba a una carpeta temporal y les pone la fecha de modificación real.
fn logs_de_prueba() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    let fechas = [
        ("wakfu.log", hora_local(2026, 11, 11, 3, 38)),
        ("wakfu.log.2", hora_local(2026, 11, 11, 3, 15)),
        ("wakfu_chat.log", hora_local(2026, 11, 11, 3, 36)),
        ("wakfu_chat.log.1", hora_local(2026, 11, 9, 23, 59)),
    ];
    for (nombre, fecha) in fechas {
        let destino = tmp.path().join(nombre);
        std::fs::copy(fixtures().join(nombre), &destino).unwrap();
        File::options().write(true).open(&destino).unwrap().set_modified(fecha).unwrap();
    }
    tmp
}

struct Datos {
    personajes: Vec<Personaje>,
    mazmorras: Vec<Mazmorra>,
    pasadas: Vec<Pasada>,
    amigos: Vec<Amigo>,
    vistos: Vec<LogVisto>,
}

impl Datos {
    fn ctx(&self) -> Contexto<'_> {
        Contexto {
            mazmorras: &self.mazmorras,
            pasadas: &self.pasadas,
            personajes: &self.personajes,
            amigos: &self.amigos,
            equipos: &[],
            vistos: &self.vistos,
        }
    }
}

fn pj(id: &str, nombre: &str, nivel: u32) -> Personaje {
    Personaje { id: id.into(), nombre: nombre.into(), nivel, cuenta: 1, ..Default::default() }
}

fn datos() -> Datos {
    Datos {
        personajes: vec![
            pj("c-logolidas", "Logolidas", 130),
            pj("c-slumrike-tyma", "Slumrike-Tyma", 120),
            pj("c-whereiswally", "Whereiswally", 118),
        ],
        mazmorras: vec![
            Mazmorra {
                id: "d-eskualo-real".into(),
                nombre: "Mazmorra Eskualo".into(),
                nivel: Some(51),
                jefes: vec!["Eskualo Real".into()],
                coincidencias: vec!["eskualo".into()],
                ..Default::default()
            },
            Mazmorra {
                id: "d-otra".into(),
                nombre: "Otra".into(),
                nivel: Some(51),
                coincidencias: vec!["mimut".into()],
                ..Default::default()
            },
        ],
        pasadas: vec![Pasada {
            id: "r-eskualo-20261111".into(),
            fecha: "2026-11-11".into(),
            mazmorra_id: Some("d-eskualo-real".into()),
            personajes: vec!["c-logolidas".into(), "c-slumrike-tyma".into(), "c-whereiswally".into()],
            ..Default::default()
        }],
        amigos: vec![],
        vistos: vec![],
    }
}

#[test]
fn eskualo_con_logs_de_prueba() {
    let tmp = logs_de_prueba();
    let d = datos();
    let det = analizar(tmp.path(), &d.ctx(), &Opciones::default());
    assert_eq!(det.combates_leidos, 3);
    assert_eq!(det.sin_proponer, 0);
    assert_eq!(det.propuestas.len(), 2, "{:#?}", det.propuestas);

    // la más reciente primero: la pasada de Eskualo del 11-nov, con sus tres salas juntas
    let p = &det.propuestas[0];
    assert_eq!(p.clave, "f:1568073288");
    assert_eq!(p.tipo, TipoPropuesta::Pasada);
    assert_eq!((p.fecha.as_str(), p.inicio.as_str(), p.fin.as_str()), ("2026-11-11", "03:14", "03:20"));
    assert_eq!(p.combates.iter().map(|c| c.combate_id.as_str()).collect::<Vec<_>>(), ["1568073277", "1568073281", "1568073288"]);
    assert_eq!(p.personajes, ["c-logolidas", "c-slumrike-tyma", "c-whereiswally"]);
    assert!(p.otros.is_empty());
    assert_eq!(p.mazmorra_id.as_deref(), Some("d-eskualo-real"));
    assert_eq!(p.mazmorra.as_deref(), Some("Mazmorra Eskualo"));
    assert_eq!(p.jefe.as_deref(), Some("Eskualo Real"));
    assert_eq!(p.fichas, [BotinDetectado { objeto: "Ficha frágil".into(), cantidad: 52 }]);
    assert!(p.motivos.contains(&"Jefe Eskualo Real".to_string()), "{:?}", p.motivos);
    // la caza Modulox empezó el 10-nov: no cuenta para el 11
    assert_eq!(p.caza, None);
    assert_eq!(p.misiones, [MisionPasada { tipo: TipoMision::Modulox, ..Default::default() }]);
    assert!(p.notas.iter().any(|n| n.contains("fichas Modulox")));
    // ya registrada
    assert_eq!(p.ya_registrada.as_deref(), Some("r-eskualo-20261111"));
    assert_eq!(p.visto, None);
    assert_eq!(p.borrador.mazmorra_id.as_deref(), Some("d-eskualo-real"));
    assert_eq!(p.borrador.notas, "Detectada en el log (03:14–03:20)");
    assert_eq!(p.borrador.modo, "modulado");
    assert_eq!(p.combates[2].monstruos[0], "Eskualo Real");
    assert_eq!(p.combates[2].aliados[0], AliadoDetectado { nombre: "Logolidas".into(), raza: 9 });

    // la misión de lágrimas entregada el 9-nov (sin combate en estos logs)
    let q = &det.propuestas[1];
    assert_eq!(q.tipo, TipoPropuesta::Mision);
    assert_eq!(q.clave, "q:2026-11-09T23:49:Recolección de lágrimas");
    assert_eq!(q.misiones[0].tipo, TipoMision::Lagrimas);
    assert_eq!(q.misiones[0].lagrimas, Some(22));
    assert!(q.personajes.is_empty());
    assert!(q.motivos[0].contains("3 personajes"));
    assert_eq!(q.ya_registrada, None);

    // subidas de nivel: Logolidas 130 → 131
    assert_eq!(
        det.subidas_nivel,
        [SubidaNivel { personaje_id: "c-logolidas".into(), nombre: "Logolidas".into(), nivel_actual: 130, nivel_nuevo: 131 }]
    );
}

#[test]
fn desde_y_vistos() {
    let tmp = logs_de_prueba();
    let mut d = datos();
    d.vistos.push(descartar("f:1568073288", "2026-11-11"));
    let op = Opciones { desde: chrono::NaiveDate::from_ymd_opt(2026, 11, 10) };
    let det = analizar(tmp.path(), &d.ctx(), &op);
    assert_eq!(det.propuestas.len(), 1);
    assert_eq!(det.propuestas[0].visto, Some(EstadoVisto::Descartada));
}

#[test]
fn sin_registrar_y_confirmar() {
    let tmp = logs_de_prueba();
    let mut d = datos();
    d.pasadas.clear();
    d.mazmorras[0].jefes.clear(); // sin jefe anotado: se reconoce por la familia y aprende el jefe
    let det = analizar(tmp.path(), &d.ctx(), &Opciones::default());
    let p = &det.propuestas[0];
    assert_eq!(p.mazmorra_id.as_deref(), Some("d-eskualo-real"));
    assert_eq!(p.jefe, None, "sin jefe anotado no sabe cuál es el jefe");
    assert_eq!(p.ya_registrada, None);
    assert!(p.motivos.contains(&"Monstruos de Mazmorra Eskualo".to_string()));

    // con un jefe conocido, al confirmar lo aprende
    let mut p = p.clone();
    p.jefe = Some("Eskualo Real".into());
    let mut pasada = p.borrador.clone();
    pasada.estasis = Some(4);
    let c = confirmar(&p, pasada.clone(), &d.mazmorras);
    assert_eq!(c.pasada, pasada);
    assert_eq!(
        c.visto,
        LogVisto { id: "f:1568073288".into(), estado: EstadoVisto::Confirmada, pasada_id: None, fecha: "2026-11-11".into() }
    );
    assert_eq!(c.mazmorra.as_ref().map(|m| m.jefes.clone()), Some(vec!["Eskualo Real".to_string()]));

    // si ya lo tenía, no hay mazmorra que guardar
    let c = confirmar(&p, Pasada { id: "r-1".into(), ..pasada }, &datos().mazmorras);
    assert_eq!(c.mazmorra, None);
    assert_eq!(c.visto.pasada_id.as_deref(), Some("r-1"));
}

#[test]
fn completar_la_que_ya_tengo() {
    let tmp = logs_de_prueba();
    let d = datos();
    let det = analizar(tmp.path(), &d.ctx(), &Opciones::default());
    let p = &det.propuestas[0];
    let existente = &d.pasadas[0];
    let c = completar(existente, p);
    assert_eq!(c.id, existente.id);
    assert_eq!(c.misiones.len(), 1);
    assert_eq!(c.misiones[0].tipo, TipoMision::Modulox);
    // no repite un tipo que ya tenía
    assert_eq!(completar(&c, p).misiones.len(), 1);
}

#[test]
fn carpeta_vacia_o_inexistente() {
    let tmp = tempfile::tempdir().unwrap();
    let d = datos();
    assert!(analizar(tmp.path(), &d.ctx(), &Opciones::default()).propuestas.is_empty());
    assert!(analizar(&tmp.path().join("no-existe"), &d.ctx(), &Opciones::default()).propuestas.is_empty());
}

/// Lee una colección antigua del usuario (solo lectura) como el tipo nuevo.
fn leer_antiguo<T: serde::de::DeserializeOwned>(dir: &Path, nombre: &str, poner_id: impl Fn(&mut T, String)) -> Vec<T> {
    let Ok(texto) = std::fs::read_to_string(dir.join(format!("{nombre}.json"))) else { return Vec::new() };
    let mapa: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&texto).unwrap();
    mapa.into_iter()
        .map(|(id, v)| {
            let mut d: T = serde_json::from_value(v).unwrap();
            poner_id(&mut d, id);
            d
        })
        .collect()
}

/// Los logs reales del juego (solo lectura) y los datos reales de la app anterior (solo lectura):
/// tiene que proponer la pasada de Eskualo del 11-nov y saber que ya está registrada.
#[test]
fn logs_reales_eskualo_ya_registrada() {
    let logs = wakfu_pasadas::carpeta_logs_por_defecto();
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let datos_dir = home.join(".config/wakfu-overlay/datos");
    if !logs.join("wakfu.log").is_file() || !datos_dir.join("runs.json").is_file() {
        eprintln!("No hay logs o datos reales en este equipo: me salto la prueba");
        return;
    }
    let mut mazmorras: Vec<Mazmorra> = leer_antiguo(&datos_dir, "dungeons", |d: &mut Mazmorra, id| d.id = id);
    mazmorras.iter_mut().for_each(Mazmorra::normalizar);
    let d = Datos {
        personajes: leer_antiguo(&datos_dir, "chars", |d: &mut Personaje, id| d.id = id),
        mazmorras,
        pasadas: leer_antiguo(&datos_dir, "runs", |d: &mut Pasada, id| d.id = id),
        amigos: leer_antiguo(&datos_dir, "friends", |d: &mut Amigo, id| d.id = id),
        vistos: leer_antiguo(&datos_dir, "logseen", |d: &mut LogVisto, id| d.id = id),
    };
    let det = analizar(&logs, &d.ctx(), &Opciones::default());
    eprintln!("{} combates leídos, {} propuestas, {} sin proponer", det.combates_leidos, det.propuestas.len(), det.sin_proponer);
    for p in &det.propuestas {
        eprintln!(
            "  {} {}–{} {:?} {:?} jefe={:?} ya={:?} misiones={:?}",
            p.fecha,
            p.inicio,
            p.fin,
            p.tipo,
            p.mazmorra,
            p.jefe,
            p.ya_registrada,
            p.misiones.iter().map(|m| m.tipo).collect::<Vec<_>>()
        );
    }
    let esk = det
        .propuestas
        .iter()
        .find(|p| p.fecha == "2026-11-11" && p.mazmorra_id.as_deref() == Some("d-eskualo-real"))
        .expect("propone la pasada de Eskualo del 11-nov");
    assert_eq!(esk.ya_registrada.as_deref(), Some("r-eskualo-20261111"));
    assert_eq!(esk.jefe.as_deref(), Some("Eskualo Real"));
    assert_eq!(esk.combates.len(), 3);
}
