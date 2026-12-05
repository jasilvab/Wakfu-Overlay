//! Cómo se guarda cada tipo de `wakfu_modelo` en su tabla.
//!
//! Cada entidad declara su colección (que es también el nombre de su tabla), sus columnas y el
//! orden en que se listan. La conversión es genérica a través de serde: el documento se pasa a
//! JSON y cada campo va a la columna del mismo nombre; las listas y mapas anidados (piezas de una
//! build, misiones de una pasada…) van en columnas de texto con JSON.
//!
//! Las columnas tienen que cubrir todos los campos del tipo: lo comprueba una prueba
//! (`tests/almacen.rs`, `todas_las_columnas`).

use rusqlite::types::{Value as Sql, ValueRef};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Map, Number, Value};

use wakfu_modelo::almacen::{
    Amigo, Coleccion, CombateGuardado, Combo, Diario, Equipo, LogVisto, Mazmorra, Mision, OgrestMes, Pasada, Personaje, Semanal,
};
use wakfu_modelo::botin::Aviso;
use wakfu_modelo::builds::Build;

use crate::Error;

/// Tipo de una columna.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tipo {
    Texto,
    Entero,
    Real,
    /// guardado como 0/1
    Bool,
    /// texto con JSON (listas y mapas anidados)
    Json,
}

/// Una columna de una tabla: se llama igual que el campo del tipo.
#[derive(Clone, Copy, Debug)]
pub struct Columna {
    pub nombre: &'static str,
    pub tipo: Tipo,
}

const fn t(nombre: &'static str) -> Columna {
    Columna { nombre, tipo: Tipo::Texto }
}
const fn e(nombre: &'static str) -> Columna {
    Columna { nombre, tipo: Tipo::Entero }
}
const fn r(nombre: &'static str) -> Columna {
    Columna { nombre, tipo: Tipo::Real }
}
const fn b(nombre: &'static str) -> Columna {
    Columna { nombre, tipo: Tipo::Bool }
}
const fn j(nombre: &'static str) -> Columna {
    Columna { nombre, tipo: Tipo::Json }
}

/// Un tipo que se guarda en su propia tabla.
pub trait Entidad: Serialize + DeserializeOwned + Clone {
    /// Colección (y tabla).
    const COLECCION: Coleccion;
    /// Columnas, empezando por `id`.
    const COLUMNAS: &'static [Columna];
    /// `ORDER BY` al listar.
    const ORDEN: &'static str;
    /// Prefijo de los ids nuevos.
    const PREFIJO: &'static str;

    fn id(&self) -> &str;
    fn poner_id(&mut self, id: String);
    /// Id que sale de los propios datos (la fecha de un día, el mes…), si lo hay.
    fn id_natural(&self) -> Option<String> {
        None
    }
    /// Arregla lo que haga falta antes de guardar.
    fn normalizar(&mut self) {}
}

/// Documento → valores de las columnas, en el orden de `COLUMNAS`.
pub(crate) fn a_fila<T: Entidad>(doc: &T) -> Result<Vec<Sql>, Error> {
    let v = serde_json::to_value(doc)?;
    let Value::Object(map) = v else { return Err(Error::Datos("el documento no es un objeto".into())) };
    T::COLUMNAS.iter().map(|c| a_sql(c, map.get(c.nombre).unwrap_or(&Value::Null))).collect()
}

fn a_sql(c: &Columna, v: &Value) -> Result<Sql, Error> {
    Ok(match (c.tipo, v) {
        (_, Value::Null) => Sql::Null,
        (Tipo::Json, v) => Sql::Text(serde_json::to_string(v)?),
        (Tipo::Bool, Value::Bool(x)) => Sql::Integer(i64::from(*x)),
        (_, Value::Bool(x)) => Sql::Integer(i64::from(*x)),
        (_, Value::Number(n)) => match n.as_i64() {
            Some(i) if c.tipo != Tipo::Real => Sql::Integer(i),
            _ => Sql::Real(n.as_f64().unwrap_or(0.0)),
        },
        (_, Value::String(s)) => Sql::Text(s.clone()),
        (_, otro) => Sql::Text(serde_json::to_string(otro)?),
    })
}

/// Fila → documento.
pub(crate) fn de_fila<T: Entidad>(fila: &rusqlite::Row<'_>) -> Result<T, Error> {
    let mut map = Map::new();
    for (i, c) in T::COLUMNAS.iter().enumerate() {
        map.insert(c.nombre.to_string(), de_sql(c, fila.get_ref(i)?)?);
    }
    Ok(serde_json::from_value(Value::Object(map))?)
}

fn de_sql(c: &Columna, v: ValueRef<'_>) -> Result<Value, Error> {
    Ok(match v {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(i) => match c.tipo {
            Tipo::Bool => Value::Bool(i != 0),
            Tipo::Real => Number::from_f64(i as f64).map(Value::Number).unwrap_or(Value::Null),
            _ => Value::Number(i.into()),
        },
        ValueRef::Real(f) => Number::from_f64(f).map(Value::Number).unwrap_or(Value::Null),
        ValueRef::Text(s) => {
            let s = String::from_utf8_lossy(s);
            if c.tipo == Tipo::Json {
                serde_json::from_str(&s)?
            } else {
                Value::String(s.into_owned())
            }
        }
        ValueRef::Blob(_) => Value::Null,
    })
}

// ───────────────────────── cada entidad ─────────────────────────

macro_rules! id_comun {
    () => {
        fn id(&self) -> &str {
            &self.id
        }
        fn poner_id(&mut self, id: String) {
            self.id = id;
        }
    };
}

impl Entidad for Personaje {
    const COLECCION: Coleccion = Coleccion::Personajes;
    const COLUMNAS: &'static [Columna] = &[t("id"), t("nombre"), t("clase"), e("nivel"), t("rol"), e("cuenta"), t("notas"), r("orden")];
    const ORDEN: &'static str = "cuenta, orden, nombre";
    const PREFIJO: &'static str = "c-";
    id_comun!();
    fn normalizar(&mut self) {
        self.nombre = self.nombre.trim().to_string();
        self.nivel = self.nivel.max(1);
        if self.cuenta == 0 {
            self.cuenta = 1;
        }
    }
}

impl Entidad for Build {
    const COLECCION: Coleccion = Coleccion::Builds;
    const COLUMNAS: &'static [Columna] = &[
        t("id"),
        t("nombre"),
        t("clase"),
        e("nivel"),
        t("personaje_id"),
        t("estado"),
        t("url"),
        t("notas"),
        r("orden"),
        j("objetivos"),
        t("origen"),
        t("uuid"),
        t("autor"),
        t("version"),
        j("piezas"),
        j("sublimaciones"),
        j("totales_wakfuli"),
        j("editor"),
    ];
    const ORDEN: &'static str = "orden, nombre";
    const PREFIJO: &'static str = "b-";
    id_comun!();
    fn normalizar(&mut self) {
        if self.estado.is_empty() {
            self.estado = "Objetivo".into();
        }
        if self.personaje_id.as_deref().is_some_and(|p| p.trim().is_empty()) {
            self.personaje_id = None;
        }
    }
}

impl Entidad for Combo {
    const COLECCION: Coleccion = Coleccion::Combos;
    const COLUMNAS: &'static [Columna] = &[t("id"), t("personaje_id"), t("nombre"), j("pasos"), t("notas"), t("origen"), r("orden")];
    const ORDEN: &'static str = "orden, nombre";
    const PREFIJO: &'static str = "k-";
    id_comun!();
    fn normalizar(&mut self) {
        if self.origen.is_empty() {
            self.origen = "manual".into();
        }
    }
}

impl Entidad for Equipo {
    const COLECCION: Coleccion = Coleccion::Equipos;
    const COLUMNAS: &'static [Columna] = &[t("id"), t("nombre"), j("miembros"), t("notas"), r("orden")];
    const ORDEN: &'static str = "orden, nombre";
    const PREFIJO: &'static str = "g-";
    id_comun!();
}

impl Entidad for Amigo {
    const COLECCION: Coleccion = Coleccion::Amigos;
    const COLUMNAS: &'static [Columna] = &[t("id"), t("nombre"), t("clase"), e("nivel"), t("notas"), r("orden")];
    const ORDEN: &'static str = "orden, nombre";
    const PREFIJO: &'static str = "fr-";
    id_comun!();
}

impl Entidad for Mazmorra {
    const COLECCION: Coleccion = Coleccion::Mazmorras;
    const COLUMNAS: &'static [Columna] = &[
        t("id"),
        t("nombre"),
        t("nombre_fr"),
        t("origen_nombre"),
        e("nivel"),
        t("tipo"),
        t("zona"),
        b("estelas"),
        j("jefes"),
        j("coincidencias"),
        b("catalogo"),
        t("notas"),
        r("orden"),
    ];
    const ORDEN: &'static str = "orden, nombre";
    const PREFIJO: &'static str = "d-";
    id_comun!();
    fn normalizar(&mut self) {
        Mazmorra::normalizar(self);
    }
}

impl Entidad for Pasada {
    const COLECCION: Coleccion = Coleccion::Pasadas;
    const COLUMNAS: &'static [Columna] = &[
        t("id"),
        t("fecha"),
        t("mazmorra_id"),
        j("personajes"),
        j("amigos"),
        t("equipo_id"),
        j("misiones"),
        t("modo"),
        e("estasis"),
        e("estelas"),
        t("resultado"),
        t("notas"),
    ];
    const ORDEN: &'static str = "fecha DESC, id";
    const PREFIJO: &'static str = "r-";
    id_comun!();
    fn normalizar(&mut self) {
        if self.modo.is_empty() {
            self.modo = "modulado".into();
        }
        if self.resultado.is_empty() {
            self.resultado = "victoria".into();
        }
    }
}

impl Entidad for Mision {
    const COLECCION: Coleccion = Coleccion::Misiones;
    const COLUMNAS: &'static [Columna] = &[t("id"), t("nombre"), t("frecuencia"), t("notas"), j("hecha"), r("orden")];
    const ORDEN: &'static str = "orden, nombre";
    const PREFIJO: &'static str = "q-";
    id_comun!();
    fn normalizar(&mut self) {
        if self.frecuencia.is_empty() {
            self.frecuencia = "diaria".into();
        }
    }
}

impl Entidad for Diario {
    const COLECCION: Coleccion = Coleccion::Diario;
    const COLUMNAS: &'static [Columna] = &[t("id"), t("fecha"), t("semana"), j("jefe_modulox"), j("propias"), j("modulox_antiguo")];
    const ORDEN: &'static str = "fecha DESC, id";
    const PREFIJO: &'static str = "dia-";
    id_comun!();
    fn id_natural(&self) -> Option<String> {
        Some(self.fecha.clone()).filter(|f| !f.is_empty())
    }
    fn normalizar(&mut self) {
        if self.fecha.is_empty() {
            self.fecha = self.id.clone();
        }
    }
}

impl Entidad for Semanal {
    const COLECCION: Coleccion = Coleccion::Semanal;
    const COLUMNAS: &'static [Columna] = &[t("id"), t("semana"), j("propias")];
    const ORDEN: &'static str = "semana DESC, id";
    const PREFIJO: &'static str = "sem-";
    id_comun!();
    fn id_natural(&self) -> Option<String> {
        Some(self.semana.clone()).filter(|f| !f.is_empty())
    }
    fn normalizar(&mut self) {
        if self.semana.is_empty() {
            self.semana = self.id.clone();
        }
    }
}

impl Entidad for OgrestMes {
    const COLECCION: Coleccion = Coleccion::Ogrest;
    const COLUMNAS: &'static [Columna] = &[t("id"), t("mes"), b("calmado"), t("desde"), e("objetivo")];
    const ORDEN: &'static str = "mes DESC, id";
    const PREFIJO: &'static str = "mes-";
    id_comun!();
    fn id_natural(&self) -> Option<String> {
        Some(self.mes.clone()).filter(|f| !f.is_empty())
    }
    fn normalizar(&mut self) {
        if self.mes.is_empty() {
            self.mes = self.id.clone();
        }
    }
}

impl Entidad for CombateGuardado {
    const COLECCION: Coleccion = Coleccion::Combates;
    const COLUMNAS: &'static [Columna] =
        &[t("id"), t("combate_id"), e("numero"), t("fecha"), t("hora"), t("duracion"), t("enemigos"), t("grupo"), j("pestanas")];
    const ORDEN: &'static str = "numero DESC, id";
    const PREFIJO: &'static str = "f";
    id_comun!();
    fn id_natural(&self) -> Option<String> {
        (!self.combate_id.is_empty()).then(|| format!("f{}", self.combate_id))
    }
}

impl Entidad for LogVisto {
    const COLECCION: Coleccion = Coleccion::LogsVistos;
    const COLUMNAS: &'static [Columna] = &[t("id"), t("estado"), t("pasada_id"), t("fecha")];
    const ORDEN: &'static str = "fecha DESC, id";
    const PREFIJO: &'static str = "v-";
    id_comun!();
}

impl Entidad for Aviso {
    const COLECCION: Coleccion = Coleccion::Avisos;
    const COLUMNAS: &'static [Columna] = &[t("id"), e("ts"), t("hora"), t("objeto"), e("cantidad"), t("tipo"), j("builds"), b("visto")];
    const ORDEN: &'static str = "ts DESC, id";
    const PREFIJO: &'static str = "a-";
    id_comun!();
}

/// Ejecuta `$cuerpo` con `$T` igual al tipo de la colección `$col`.
#[macro_export]
#[doc(hidden)]
macro_rules! por_coleccion {
    ($col:expr, $T:ident => $cuerpo:expr) => {{
        use wakfu_modelo::almacen as m;
        match $col {
            m::Coleccion::Personajes => {
                type $T = m::Personaje;
                $cuerpo
            }
            m::Coleccion::Builds => {
                type $T = wakfu_modelo::builds::Build;
                $cuerpo
            }
            m::Coleccion::Combos => {
                type $T = m::Combo;
                $cuerpo
            }
            m::Coleccion::Equipos => {
                type $T = m::Equipo;
                $cuerpo
            }
            m::Coleccion::Amigos => {
                type $T = m::Amigo;
                $cuerpo
            }
            m::Coleccion::Mazmorras => {
                type $T = m::Mazmorra;
                $cuerpo
            }
            m::Coleccion::Pasadas => {
                type $T = m::Pasada;
                $cuerpo
            }
            m::Coleccion::Misiones => {
                type $T = m::Mision;
                $cuerpo
            }
            m::Coleccion::Diario => {
                type $T = m::Diario;
                $cuerpo
            }
            m::Coleccion::Semanal => {
                type $T = m::Semanal;
                $cuerpo
            }
            m::Coleccion::Ogrest => {
                type $T = m::OgrestMes;
                $cuerpo
            }
            m::Coleccion::Combates => {
                type $T = m::CombateGuardado;
                $cuerpo
            }
            m::Coleccion::LogsVistos => {
                type $T = m::LogVisto;
                $cuerpo
            }
            m::Coleccion::Avisos => {
                type $T = wakfu_modelo::botin::Aviso;
                $cuerpo
            }
        }
    }};
}
