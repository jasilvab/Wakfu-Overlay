//! Importar los datos de la app anterior (la página HTML): `datos/<colección>.json`, cada uno
//! `{ id: documento }` con los nombres de campo antiguos (los tipos los aceptan con `alias`).

use std::path::Path;

use rusqlite::Connection;
use serde_json::{Map, Value};

use wakfu_modelo::almacen::{Coleccion, Equipo, Pasada, ResumenImportacion};

use crate::{guardar_en, listar_en, por_coleccion, Entidad, Error, Resultado};

pub(crate) fn importar(conn: &Connection, dir: &Path) -> Resultado<ResumenImportacion> {
    let mut resumen = ResumenImportacion::default();
    for col in Coleccion::TODAS {
        let Some(antiguo) = col.nombre_antiguo() else { continue };
        let ruta = dir.join(format!("{antiguo}.json"));
        if !ruta.is_file() {
            continue;
        }
        let docs = match leer(&ruta) {
            Ok(d) => d,
            Err(e) => {
                resumen.omitidos.push(format!("{antiguo}.json: {e}"));
                continue;
            }
        };
        let mut n = 0;
        for (id, doc) in docs {
            match por_coleccion!(col, T => importar_doc::<T>(conn, &id, doc)) {
                Ok(()) => n += 1,
                Err(e) => resumen.omitidos.push(format!("{antiguo}/{id}: {e}")),
            }
        }
        resumen.colecciones.insert(col.nombre().to_string(), n);
    }
    completar_pasadas_antiguas(conn)?;
    Ok(resumen)
}

fn leer(ruta: &Path) -> Resultado<Map<String, Value>> {
    let texto = std::fs::read_to_string(ruta)?;
    match serde_json::from_str::<Value>(&texto)? {
        Value::Object(m) => Ok(m),
        _ => Err(Error::Datos("no es un objeto { id: documento }".into())),
    }
}

fn importar_doc<T: Entidad>(conn: &Connection, id: &str, doc: Value) -> Resultado<()> {
    if !doc.is_object() {
        return Err(Error::Datos("el documento no es un objeto".into()));
    }
    let mut d: T = serde_json::from_value(doc)?;
    d.poner_id(id.to_string());
    guardar_en(conn, d)?;
    Ok(())
}

/// Las pasadas muy antiguas guardaban el equipo (`groupId`) en vez de los personajes:
/// se les ponen los personajes de ese equipo.
fn completar_pasadas_antiguas(conn: &Connection) -> Resultado<()> {
    let equipos: Vec<Equipo> = listar_en(conn, "", &[], None)?;
    let pasadas: Vec<Pasada> = listar_en(conn, "WHERE personajes = '[]' AND equipo_id IS NOT NULL", &[], None)?;
    for mut p in pasadas {
        if let Some(e) = equipos.iter().find(|e| Some(&e.id) == p.equipo_id.as_ref()) {
            p.personajes = e.personajes();
            guardar_en(conn, p)?;
        }
    }
    Ok(())
}
