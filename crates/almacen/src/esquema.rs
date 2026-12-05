//! Esquema de la base de datos y sus migraciones (`PRAGMA user_version`).
//!
//! Cada migración lleva la base de la versión N a la N+1. Nunca se cambia una migración ya
//! publicada: para cambiar el esquema se añade otra al final de [`MIGRACIONES`].

use rusqlite::Connection;

use crate::Error;

/// Versión 1: una tabla por colección. Las columnas se llaman igual que los campos de los tipos
/// de `wakfu_modelo`; las listas y mapas anidados van como texto JSON.
const V1: &str = r#"
CREATE TABLE personajes (
    id      TEXT PRIMARY KEY NOT NULL,
    nombre  TEXT NOT NULL DEFAULT '',
    clase   TEXT NOT NULL DEFAULT '',
    nivel   INTEGER NOT NULL DEFAULT 1,
    rol     TEXT NOT NULL DEFAULT '',
    cuenta  INTEGER NOT NULL DEFAULT 1,
    notas   TEXT NOT NULL DEFAULT '',
    orden   REAL NOT NULL DEFAULT 0
);

CREATE TABLE builds (
    id              TEXT PRIMARY KEY NOT NULL,
    nombre          TEXT NOT NULL DEFAULT '',
    clase           TEXT NOT NULL DEFAULT '',
    nivel           INTEGER,
    personaje_id    TEXT,
    estado          TEXT NOT NULL DEFAULT 'Objetivo',
    url             TEXT NOT NULL DEFAULT '',
    notas           TEXT NOT NULL DEFAULT '',
    orden           REAL NOT NULL DEFAULT 0,
    objetivos       TEXT NOT NULL DEFAULT '[]',   -- JSON: [StatObjetivo]
    origen          TEXT,
    uuid            TEXT,
    autor           TEXT,
    version         TEXT,
    piezas          TEXT NOT NULL DEFAULT '[]',   -- JSON: [Pieza]
    sublimaciones   TEXT NOT NULL DEFAULT '[]',   -- JSON: [Sublimacion]
    totales_wakfuli TEXT NOT NULL DEFAULT '[]',   -- JSON: [TotalWakfuli]
    editor          TEXT                          -- JSON: EditorBuild
);
CREATE INDEX builds_personaje ON builds (personaje_id);

CREATE TABLE combos (
    id           TEXT PRIMARY KEY NOT NULL,
    personaje_id TEXT,
    nombre       TEXT NOT NULL DEFAULT '',
    pasos        TEXT NOT NULL DEFAULT '[]',      -- JSON: [texto]
    notas        TEXT NOT NULL DEFAULT '',
    origen       TEXT NOT NULL DEFAULT 'manual',
    orden        REAL NOT NULL DEFAULT 0
);
CREATE INDEX combos_personaje ON combos (personaje_id);

CREATE TABLE equipos (
    id       TEXT PRIMARY KEY NOT NULL,
    nombre   TEXT NOT NULL DEFAULT '',
    miembros TEXT NOT NULL DEFAULT '[]',          -- JSON: [id de personaje | "f:<id de amigo>"]
    notas    TEXT NOT NULL DEFAULT '',
    orden    REAL NOT NULL DEFAULT 0
);

CREATE TABLE amigos (
    id     TEXT PRIMARY KEY NOT NULL,
    nombre TEXT NOT NULL DEFAULT '',
    clase  TEXT,
    nivel  INTEGER,
    notas  TEXT NOT NULL DEFAULT '',
    orden  REAL NOT NULL DEFAULT 0
);

CREATE TABLE mazmorras (
    id            TEXT PRIMARY KEY NOT NULL,
    nombre        TEXT NOT NULL DEFAULT '',
    nombre_fr     TEXT,
    origen_nombre TEXT,
    nivel         INTEGER,
    tipo          TEXT NOT NULL DEFAULT 'mazmorra',
    zona          TEXT NOT NULL DEFAULT '',
    estelas       INTEGER NOT NULL DEFAULT 0,
    jefes         TEXT NOT NULL DEFAULT '[]',     -- JSON: [texto]
    coincidencias TEXT NOT NULL DEFAULT '[]',     -- JSON: [texto]
    catalogo      INTEGER NOT NULL DEFAULT 0,
    notas         TEXT NOT NULL DEFAULT '',
    orden         REAL NOT NULL DEFAULT 0
);

CREATE TABLE pasadas (
    id          TEXT PRIMARY KEY NOT NULL,
    fecha       TEXT NOT NULL DEFAULT '',
    mazmorra_id TEXT,
    personajes  TEXT NOT NULL DEFAULT '[]',       -- JSON: [id de personaje]
    amigos      TEXT NOT NULL DEFAULT '[]',       -- JSON: [id de amigo]
    equipo_id   TEXT,
    misiones    TEXT NOT NULL DEFAULT '[]',       -- JSON: [MisionPasada]
    modo        TEXT NOT NULL DEFAULT 'modulado',
    estasis     INTEGER,
    estelas     INTEGER NOT NULL DEFAULT 0,
    resultado   TEXT NOT NULL DEFAULT 'victoria',
    notas       TEXT NOT NULL DEFAULT ''
);
CREATE INDEX pasadas_fecha ON pasadas (fecha);
CREATE INDEX pasadas_mazmorra ON pasadas (mazmorra_id);

CREATE TABLE misiones (
    id         TEXT PRIMARY KEY NOT NULL,
    nombre     TEXT NOT NULL DEFAULT '',
    frecuencia TEXT NOT NULL DEFAULT 'diaria',
    notas      TEXT NOT NULL DEFAULT '',
    hecha      TEXT NOT NULL DEFAULT '{}',        -- JSON: {id de personaje: bool}
    orden      REAL NOT NULL DEFAULT 0
);

CREATE TABLE diario (
    id              TEXT PRIMARY KEY NOT NULL,    -- la fecha
    fecha           TEXT NOT NULL DEFAULT '',
    semana          TEXT NOT NULL DEFAULT '',
    jefe_modulox    TEXT NOT NULL DEFAULT '{}',   -- JSON: {"b<franja>": id de mazmorra}
    propias         TEXT NOT NULL DEFAULT '{}',   -- JSON: {id de misión: {id de personaje: bool}}
    modulox_antiguo TEXT NOT NULL DEFAULT '{}'    -- JSON: {id de personaje: {"b<franja>": bool}}
);

CREATE TABLE semanal (
    id      TEXT PRIMARY KEY NOT NULL,            -- la semana ISO
    semana  TEXT NOT NULL DEFAULT '',
    propias TEXT NOT NULL DEFAULT '{}'            -- JSON: {id de misión: {id de personaje: bool}}
);

CREATE TABLE ogrest (
    id       TEXT PRIMARY KEY NOT NULL,           -- el mes
    mes      TEXT NOT NULL DEFAULT '',
    calmado  INTEGER NOT NULL DEFAULT 0,
    desde    TEXT,
    objetivo INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE combates (
    id         TEXT PRIMARY KEY NOT NULL,
    combate_id TEXT NOT NULL DEFAULT '',
    numero     INTEGER NOT NULL DEFAULT 0,
    fecha      TEXT NOT NULL DEFAULT '',
    hora       TEXT NOT NULL DEFAULT '',
    duracion   TEXT NOT NULL DEFAULT '',
    enemigos   TEXT NOT NULL DEFAULT '',
    grupo      TEXT NOT NULL DEFAULT '',
    pestanas   TEXT NOT NULL DEFAULT '{}'         -- JSON: PestanasCombate
);
CREATE INDEX combates_numero ON combates (numero);

CREATE TABLE logs_vistos (
    id        TEXT PRIMARY KEY NOT NULL,          -- clave de la propuesta
    estado    TEXT NOT NULL DEFAULT 'confirmada',
    pasada_id TEXT,
    fecha     TEXT NOT NULL DEFAULT ''
);

CREATE TABLE avisos (
    id       TEXT PRIMARY KEY NOT NULL,
    ts       INTEGER NOT NULL DEFAULT 0,
    hora     TEXT NOT NULL DEFAULT '',
    objeto   TEXT NOT NULL DEFAULT '',
    cantidad INTEGER NOT NULL DEFAULT 0,
    tipo     TEXT NOT NULL DEFAULT 'necesitas',
    builds   TEXT NOT NULL DEFAULT '[]',          -- JSON: [AvisoBuild]
    visto    INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX avisos_ts ON avisos (ts);
"#;

/// Migraciones en orden: la posición i lleva de la versión i a la i+1.
pub const MIGRACIONES: &[&str] = &[V1];

/// Versión del esquema que deja [`migrar`].
pub const VERSION: i64 = MIGRACIONES.len() as i64;

/// Aplica las migraciones que falten, cada una en su transacción.
pub fn migrar(conn: &mut Connection) -> Result<(), Error> {
    let actual: i64 = conn.query_row("PRAGMA user_version", [], |f| f.get(0))?;
    if actual > VERSION {
        return Err(Error::Datos(format!(
            "la base de datos es de una versión más nueva de la app (esquema {actual}, esta app entiende hasta el {VERSION})"
        )));
    }
    for (i, sql) in MIGRACIONES.iter().enumerate().skip(actual as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", (i + 1) as i64)?;
        tx.commit()?;
    }
    Ok(())
}
