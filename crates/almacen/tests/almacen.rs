//! Pruebas del almacén: esquema, CRUD, avisos e importación de los datos antiguos.
//!
//! Nunca escriben en `~/.config/wakfu-overlay/`: todo va a carpetas temporales. La importación de
//! los datos reales los COPIA primero a una carpeta temporal (si existen en este equipo).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use wakfu_almacen::{coleccion, Almacen, Entidad, Error};
use wakfu_modelo::almacen::*;
use wakfu_modelo::botin::{Aviso, AvisoBuild, TipoAviso};
use wakfu_modelo::builds::{Build, Pieza, Sublimacion};

fn antiguo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/antiguo")
}

fn aviso(id: &str, ts: i64) -> Aviso {
    Aviso {
        id: id.into(),
        ts,
        hora: "03:19:45".into(),
        objeto: "Casco del Eskualo".into(),
        cantidad: 1,
        tipo: TipoAviso::Necesitas,
        builds: vec![AvisoBuild {
            build_id: "b-1".into(),
            build: "Ocra".into(),
            personaje: Some("Logolidas".into()),
            ranura: "HEAD".into(),
            rareza: "LEGENDARY".into(),
            tengo: false,
            indice: 0,
            sublimacion: false,
        }],
        visto: false,
    }
}

/// Claves que serializa un documento.
fn claves<T: serde::Serialize>(doc: &T) -> BTreeSet<String> {
    serde_json::to_value(doc).unwrap().as_object().unwrap().keys().cloned().collect()
}

fn comprobar_columnas<T: Entidad>(alm: &Almacen, muestra: &T) {
    let declaradas: BTreeSet<String> = T::COLUMNAS.iter().map(|c| c.nombre.to_string()).collect();
    assert_eq!(claves(muestra), declaradas, "columnas declaradas de {}", T::COLECCION.nombre());
    let mut st = alm.conexion().prepare(&format!("PRAGMA table_info({})", T::COLECCION.nombre())).unwrap();
    let reales: BTreeSet<String> = st.query_map([], |f| f.get::<_, String>(1)).unwrap().map(Result::unwrap).collect();
    assert_eq!(reales, declaradas, "columnas de la tabla {}", T::COLECCION.nombre());
}

#[test]
fn todas_las_columnas() {
    let alm = Almacen::abrir_en_memoria().unwrap();
    comprobar_columnas(&alm, &Personaje::default());
    comprobar_columnas(&alm, &Build::default());
    comprobar_columnas(&alm, &Combo::default());
    comprobar_columnas(&alm, &Equipo::default());
    comprobar_columnas(&alm, &Amigo::default());
    comprobar_columnas(&alm, &Mazmorra::default());
    comprobar_columnas(&alm, &Pasada::default());
    comprobar_columnas(&alm, &Mision::default());
    comprobar_columnas(&alm, &Diario::default());
    comprobar_columnas(&alm, &Semanal::default());
    comprobar_columnas(&alm, &OgrestMes::default());
    comprobar_columnas(&alm, &CombateGuardado::default());
    comprobar_columnas(&alm, &LogVisto::default());
    comprobar_columnas(&alm, &aviso("a", 1));
}

#[test]
fn esquema_y_migraciones() {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("sub/companion.db");
    {
        let mut alm = Almacen::abrir(&ruta).unwrap();
        assert_eq!(alm.version_esquema().unwrap(), wakfu_almacen::esquema::VERSION);
        assert!(alm.esta_vacia().unwrap());
        alm.guardar(&Personaje { nombre: "Logolidas".into(), ..Default::default() }).unwrap();
    }
    // reabrir no vuelve a migrar ni pierde nada
    let alm = Almacen::abrir(&ruta).unwrap();
    assert_eq!(alm.personajes().unwrap().len(), 1);
    assert!(!alm.esta_vacia().unwrap());
}

#[test]
fn crud_tipado() {
    let mut alm = Almacen::abrir_en_memoria().unwrap();
    let p = alm.guardar(&Personaje { nombre: " Silvass ".into(), clase: "Aniripsa".into(), nivel: 0, ..Default::default() }).unwrap();
    assert!(p.id.starts_with("c-"), "id nuevo con prefijo: {}", p.id);
    assert_eq!(p.nombre, "Silvass");
    assert_eq!(p.nivel, 1);
    assert_eq!(p.cuenta, 1);
    assert_eq!(alm.obtener::<Personaje>(&p.id).unwrap().as_ref(), Some(&p));

    let p2 = alm.actualizar::<Personaje>(&p.id, &json!({"nivel": 112, "notas": "curas"})).unwrap();
    assert_eq!((p2.nivel, p2.notas.as_str(), p2.clase.as_str()), (112, "curas", "Aniripsa"));
    match alm.actualizar::<Personaje>(&p.id, &json!({"level": 3})) {
        Err(Error::Datos(m)) => assert!(m.contains("level"), "{m}"),
        otro => panic!("debía rechazar el campo antiguo: {otro:?}"),
    }
    assert!(matches!(alm.actualizar::<Personaje>("no-existe", &json!({})), Err(Error::NoEncontrado { .. })));

    assert!(alm.borrar::<Personaje>(&p.id).unwrap());
    assert!(!alm.borrar::<Personaje>(&p.id).unwrap());
    assert!(alm.personajes().unwrap().is_empty());
}

#[test]
fn ids_naturales() {
    let mut alm = Almacen::abrir_en_memoria().unwrap();
    let d = alm.guardar(&Diario { fecha: "2026-11-12".into(), ..Default::default() }).unwrap();
    assert_eq!(d.id, "2026-11-12");
    let o = alm.guardar(&OgrestMes { mes: "2026-11".into(), calmado: true, ..Default::default() }).unwrap();
    assert_eq!(o.id, "2026-11");
    let c = alm.guardar(&CombateGuardado { combate_id: "99".into(), ..Default::default() }).unwrap();
    assert_eq!(c.id, "f99");
}

#[test]
fn json_por_coleccion() {
    let mut alm = Almacen::abrir_en_memoria().unwrap();
    let col = coleccion("chars").unwrap();
    assert_eq!(col, Coleccion::Personajes);
    assert!(matches!(coleccion("nada"), Err(Error::ColeccionDesconocida(_))));

    // acepta nombres antiguos al guardar; devuelve los nuevos
    let g = alm.guardar_json(col, json!({"name": "Slumtank", "cls": "Feca", "level": 108, "account": 2})).unwrap();
    let id = g["id"].as_str().unwrap().to_string();
    assert_eq!(g["nombre"], "Slumtank");
    assert_eq!(g["cuenta"], 2);
    assert_eq!(alm.listar_json(col).unwrap(), vec![g.clone()]);

    let m = alm.guardar_json(Coleccion::Mazmorras, json!({"id": "d-1", "nombre": "M", "jefes": ["A"], "diario": 1})).unwrap();
    assert_eq!(m["tipo"], "mazmorra");
    let m = alm.actualizar_json(Coleccion::Mazmorras, "d-1", &json!({"jefes": ["A", "B"], "estelas": true})).unwrap();
    assert_eq!(m["jefes"], json!(["A", "B"]));
    assert_eq!(m["estelas"], true);

    // los mapas anidados se combinan
    alm.guardar_json(Coleccion::Diario, json!({"fecha": "2026-11-12", "propias": {"q1": {"c-a": true}}})).unwrap();
    let d = alm.actualizar_json(Coleccion::Diario, "2026-11-12", &json!({"propias": {"q1": {"c-b": true}}})).unwrap();
    assert_eq!(d["propias"], json!({"q1": {"c-a": true, "c-b": true}}));

    assert!(alm.borrar_json(col, &id).unwrap());
    assert!(alm.obtener_json(col, &id).unwrap().is_none());
    assert!(alm.guardar_json(col, json!([1, 2])).is_err());
}

#[test]
fn build_piezas() {
    let mut alm = Almacen::abrir_en_memoria().unwrap();
    let b = Build {
        nombre: "Ocra".into(),
        nivel: Some(131),
        piezas: vec![Pieza { ranura: "HEAD".into(), nombre: "Casco".into(), ..Default::default() }],
        sublimaciones: vec![Sublimacion { nombre: "Abnegación".into(), ..Default::default() }],
        ..Default::default()
    };
    let b = alm.guardar(&b).unwrap();
    assert_eq!(b.estado, "Objetivo");
    let b2 = alm.pieza_tengo(&b.id, 0, false, true).unwrap();
    assert!(b2.piezas[0].tengo);
    let b3 = alm.pieza_tengo(&b.id, 0, true, true).unwrap();
    assert!(b3.sublimaciones[0].tengo && b3.piezas[0].tengo);
    assert_eq!(alm.builds().unwrap(), vec![b3]);
    assert!(matches!(alm.pieza_tengo(&b.id, 5, false, true), Err(Error::Datos(_))));
    assert!(matches!(alm.pieza_tengo("nada", 0, false, true), Err(Error::NoEncontrado { .. })));
}

#[test]
fn avisos() {
    let mut alm = Almacen::abrir_en_memoria().unwrap();
    for i in 0..5 {
        alm.guardar_aviso(&aviso(&format!("a-{i}"), 100 + i)).unwrap();
    }
    let ult = alm.avisos(3).unwrap();
    assert_eq!(ult.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(), ["a-4", "a-3", "a-2"]);
    assert_eq!(ult[0], aviso("a-4", 104));
    assert!(alm.marcar_aviso_visto("a-4").unwrap());
    assert!(!alm.marcar_aviso_visto("nada").unwrap());
    assert_eq!(alm.marcar_avisos_vistos().unwrap(), 4);
    assert!(alm.avisos(10).unwrap().iter().all(|a| a.visto));
    // los avisos no cuentan para «vacía»
    assert!(alm.esta_vacia().unwrap());
}

#[test]
fn confirmacion_en_una_transaccion() {
    let mut alm = Almacen::abrir_en_memoria().unwrap();
    alm.guardar(&Mazmorra { id: "d-1".into(), nombre: "M".into(), ..Default::default() }).unwrap();
    let c = Confirmacion {
        pasada: Pasada { fecha: "2026-11-11".into(), mazmorra_id: Some("d-1".into()), ..Default::default() },
        visto: LogVisto { id: "f:1".into(), estado: EstadoVisto::Confirmada, pasada_id: None, fecha: "2026-11-11".into() },
        mazmorra: Some(Mazmorra { id: "d-1".into(), nombre: "M".into(), jefes: vec!["Jefe".into()], ..Default::default() }),
    };
    let p = alm.guardar_confirmacion(&c).unwrap();
    assert!(p.id.starts_with("r-"));
    assert_eq!(alm.obtener::<LogVisto>("f:1").unwrap().unwrap().pasada_id, Some(p.id.clone()));
    assert_eq!(alm.obtener::<Mazmorra>("d-1").unwrap().unwrap().jefes, vec!["Jefe"]);
    assert_eq!(alm.pasadas_del_dia("2026-11-11").unwrap().len(), 1);
}

#[test]
fn importar_formatos_antiguos() {
    let mut alm = Almacen::abrir_en_memoria().unwrap();
    let r = alm.importar_json_antiguo(&antiguo()).unwrap();
    assert_eq!(r.colecciones.get("personajes"), Some(&2));
    assert_eq!(r.colecciones.get("builds"), Some(&1));
    assert_eq!(r.colecciones.get("mazmorras"), Some(&1));
    assert_eq!(r.colecciones.get("pasadas"), Some(&2));
    assert_eq!(r.colecciones.get("logs_vistos"), Some(&2));
    assert!(!r.colecciones.contains_key("amigos"));
    assert_eq!(r.omitidos.len(), 2, "{:?}", r.omitidos); // friends.json roto y d-mala
    assert!(r.omitidos.iter().any(|o| o.starts_with("friends.json")));
    assert!(r.omitidos.iter().any(|o| o.starts_with("dungeons/d-mala")));

    let sil = alm.obtener::<Personaje>("c-sil").unwrap().unwrap();
    assert_eq!((sil.cuenta, sil.nivel), (2, 111));

    // la build de Wakfuli, campo a campo
    let original: Value = serde_json::from_str(&std::fs::read_to_string(antiguo().join("builds.json")).unwrap()).unwrap();
    let mut esperada: Build = serde_json::from_value(original["b-wk1"].clone()).unwrap();
    esperada.id = "b-wk1".into();
    let leida = alm.builds().unwrap().pop().unwrap();
    assert_eq!(leida, esperada);
    assert_eq!(leida.objetivos[0].nombre, "Dominio distancia");
    assert_eq!(leida.piezas[0].obtencion, Some(json!({"how": ["boss"], "mobs": {"boss": ["Eskualo Real"]}, "frag": []})));
    assert!(leida.piezas[1].tengo);
    assert_eq!(leida.totales_wakfuli[1].valor, 30.5);

    let m = alm.obtener::<Mazmorra>("d-x").unwrap().unwrap();
    assert_eq!(m.jefes, vec!["Otro", "Rey X"]);
    assert_eq!(m.jefe_antiguo, None);

    let vieja = alm.obtener::<Pasada>("r-vieja").unwrap().unwrap();
    assert_eq!(vieja.personajes, vec!["c-logo", "c-sil"]);
    assert_eq!((vieja.estasis, vieja.estelas, vieja.resultado.as_str()), (Some(3), 1, "derrota"));
    let nueva = alm.obtener::<Pasada>("r-nueva").unwrap().unwrap();
    assert_eq!(nueva.mazmorra_id, None);
    assert_eq!(nueva.misiones[0].franja, Some(3));
    assert_eq!(nueva.misiones[1].lagrimas, Some(22));
    assert_eq!(nueva.misiones[2].tipo, TipoMision::Propia);
    assert_eq!(nueva.misiones[2].mision_id.as_deref(), Some("q-1"));
    assert_eq!(nueva.misiones[3].tipo, TipoMision::Farmeo);

    let q = alm.obtener::<Mision>("q-1").unwrap().unwrap();
    assert_eq!(q.hecha.get("c-logo"), Some(&true));
    let s = alm.obtener::<Semanal>("2026-W45").unwrap().unwrap();
    assert!(s.propias["q-1"]["c-sil"]);
    let v = alm.obtener::<LogVisto>("f:123").unwrap().unwrap();
    assert_eq!(v.estado, EstadoVisto::Descartada);

    // con datos ya no se importa otra vez
    assert!(matches!(alm.importar_json_antiguo(&antiguo()), Err(Error::NoVacia)));
}

/// Los datos reales de la app anterior, copiados a una carpeta temporal.
fn copiar_datos_reales() -> Option<(tempfile::TempDir, PathBuf)> {
    let origen = wakfu_almacen::carpeta_datos_antiguos();
    if !origen.join("chars.json").is_file() {
        eprintln!("No hay datos reales en {}: me salto la prueba", origen.display());
        return None;
    }
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("datos");
    std::fs::create_dir_all(&dir).unwrap();
    for e in std::fs::read_dir(&origen).unwrap().flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x == "json") && p.is_file() {
            std::fs::copy(&p, dir.join(e.file_name())).unwrap();
        }
    }
    Some((tmp, dir))
}

fn leer_antiguo(dir: &Path, nombre: &str) -> serde_json::Map<String, Value> {
    match std::fs::read_to_string(dir.join(format!("{nombre}.json"))) {
        Ok(t) => serde_json::from_str::<Value>(&t).unwrap().as_object().unwrap().clone(),
        Err(_) => Default::default(),
    }
}

/// Cada documento antiguo, leído con el tipo nuevo, es igual a lo que devuelve la base.
fn ida_y_vuelta<T: Entidad + PartialEq + std::fmt::Debug>(alm: &Almacen, dir: &Path) -> usize {
    let antiguos = leer_antiguo(dir, T::COLECCION.nombre_antiguo().unwrap());
    let leidos: Vec<T> = alm.listar().unwrap();
    assert_eq!(leidos.len(), antiguos.len(), "{}", T::COLECCION.nombre());
    for (id, doc) in &antiguos {
        let mut esperado: T = serde_json::from_value(doc.clone()).unwrap();
        esperado.poner_id(id.clone());
        esperado.normalizar();
        let leido = leidos.iter().find(|d| d.id() == id).unwrap_or_else(|| panic!("falta {id}"));
        assert_eq!(leido, &esperado, "{} {id}", T::COLECCION.nombre());
    }
    antiguos.len()
}

#[test]
fn importar_datos_reales() {
    let Some((tmp, dir)) = copiar_datos_reales() else { return };
    let mut alm = Almacen::abrir(&tmp.path().join("companion.db")).unwrap();
    let r = alm.importar_json_antiguo(&dir).unwrap();
    eprintln!("{r:?}");
    assert!(r.omitidos.is_empty(), "{:?}", r.omitidos);
    let n = |c: &str| r.colecciones.get(c).copied().unwrap_or(0);
    assert_eq!(n("personajes"), 6);
    assert_eq!(n("mazmorras"), 121);
    assert_eq!(n("pasadas"), 1);
    assert_eq!(n("equipos"), 3);
    assert_eq!(n("amigos"), 4);
    assert_eq!(n("combos"), 2);
    assert_eq!(n("diario"), 1);
    assert_eq!(n("ogrest"), 1);
    assert_eq!(n("combates"), 8);

    // ida y vuelta: lo que se lee de la base es lo mismo que había en los JSON
    assert_eq!(ida_y_vuelta::<Personaje>(&alm, &dir), 6);
    assert_eq!(ida_y_vuelta::<Build>(&alm, &dir), n("builds"));
    assert_eq!(ida_y_vuelta::<Combo>(&alm, &dir), 2);
    assert_eq!(ida_y_vuelta::<Equipo>(&alm, &dir), 3);
    assert_eq!(ida_y_vuelta::<Amigo>(&alm, &dir), 4);
    assert_eq!(ida_y_vuelta::<Mazmorra>(&alm, &dir), 121);
    assert_eq!(ida_y_vuelta::<Pasada>(&alm, &dir), 1);
    assert_eq!(ida_y_vuelta::<Diario>(&alm, &dir), 1);
    assert_eq!(ida_y_vuelta::<OgrestMes>(&alm, &dir), 1);
    assert_eq!(ida_y_vuelta::<CombateGuardado>(&alm, &dir), 8);

    let pers = alm.personajes().unwrap();
    assert_eq!(pers.iter().map(|p| p.nombre.as_str()).collect::<Vec<_>>()[..3], ["Logolidas", "Slumrike-Tyma", "Whereiswally"]);
    let esk = alm.obtener::<Mazmorra>("d-eskualo-real").unwrap().unwrap();
    assert_eq!(esk.jefes, vec!["Eskualo Real"]);
    assert_eq!(esk.coincidencias, vec!["eskualo"]);
    let pasada = &alm.pasadas().unwrap()[0];
    assert_eq!(pasada.mazmorra_id.as_deref(), Some("d-eskualo-real"));
    assert_eq!(pasada.personajes.len(), 3);
    let c = alm.obtener::<CombateGuardado>("f1568073277").unwrap().unwrap();
    assert_eq!(c.pestanas.dano[0].valor, 8615);

    // cerrar y reabrir: sigue todo
    drop(alm);
    let alm = Almacen::abrir(&tmp.path().join("companion.db")).unwrap();
    assert_eq!(alm.contar(Coleccion::Mazmorras).unwrap(), 121);
}
