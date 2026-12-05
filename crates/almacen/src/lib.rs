//! Base de datos SQLite de Wakfu Companion (`~/.config/wakfu-overlay/companion.db`).
//!
//! Una tabla por colección ([`wakfu_modelo::almacen::Coleccion`]); las columnas se llaman igual
//! que los campos de los tipos de `wakfu_modelo`. Hay dos formas de usarla:
//!
//! - **tipada**, con [`Entidad`]: `listar::<Personaje>()`, `guardar(&build)`, `actualizar::<Pasada>(id, cambios)`…
//! - **por nombre de colección**, con JSON (lo que usan los comandos de Tauri): `listar_json`,
//!   `guardar_json`, `actualizar_json`, `borrar_json`.
//!
//! Nada de esto toca el juego: este crate solo escribe en su propia base de datos.

mod entidad;
pub mod esquema;
mod importar;

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params_from_iter, Connection, OptionalExtension};
use serde_json::Value;

use wakfu_modelo::almacen::{
    Amigo, Coleccion, Combo, Confirmacion, Equipo, LogVisto, Mazmorra, Mision, Pasada, Personaje, ResumenImportacion,
};
use wakfu_modelo::botin::Aviso;
use wakfu_modelo::builds::Build;

pub use entidad::{Columna, Entidad, Tipo};

// ───────────────────────── errores ─────────────────────────

/// Error del almacén. `to_string()` da un mensaje en español para la persona.
#[derive(Debug)]
pub enum Error {
    Sqlite(rusqlite::Error),
    Json(serde_json::Error),
    Io(std::io::Error),
    /// el nombre no es de ninguna colección
    ColeccionDesconocida(String),
    NoEncontrado {
        coleccion: Coleccion,
        id: String,
    },
    /// `importar_json_antiguo` con datos ya en la base
    NoVacia,
    /// datos que no tienen sentido (con explicación)
    Datos(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Sqlite(e) => write!(f, "Error de la base de datos: {e}"),
            Error::Json(e) => write!(f, "Los datos no tienen el formato esperado: {e}"),
            Error::Io(e) => write!(f, "No se pudo leer o escribir el archivo: {e}"),
            Error::ColeccionDesconocida(c) => write!(f, "No existe la colección «{c}»"),
            Error::NoEncontrado { coleccion, id } => write!(f, "No encuentro «{id}» en {}", coleccion.nombre()),
            Error::NoVacia => write!(f, "La base de datos ya tiene datos: solo se importa lo antiguo en una base vacía"),
            Error::Datos(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error::Sqlite(e)
    }
}
impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Json(e)
    }
}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

pub type Resultado<T> = Result<T, Error>;

// ───────────────────────── rutas ─────────────────────────

/// Carpeta propia del programa (nunca la del juego): `~/.config/wakfu-overlay`
/// (`%APPDATA%\wakfu-overlay` en Windows, `~/Library/Application Support/wakfu-overlay` en macOS).
pub fn carpeta_config() -> PathBuf {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_default();
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| home.join("AppData").join("Roaming"))
    } else if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else {
        std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| home.join(".config"))
    };
    base.join("wakfu-overlay")
}

/// Ruta por defecto de la base de datos: `<carpeta_config>/companion.db`.
pub fn ruta_por_defecto() -> PathBuf {
    carpeta_config().join("companion.db")
}

/// Carpeta de los datos de la app anterior: `<carpeta_config>/datos`.
pub fn carpeta_datos_antiguos() -> PathBuf {
    carpeta_config().join("datos")
}

/// Id nuevo y único: `<prefijo><milisegundos en base 36><contador>` (p. ej. `"r-mh7k2x1a3"`).
pub fn nuevo_id(prefijo: &str) -> String {
    static CONTADOR: AtomicU64 = AtomicU64::new(0);
    let ms = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
    let n = CONTADOR.fetch_add(1, Ordering::Relaxed) % (36 * 36);
    format!("{prefijo}{}{}", base36(ms), base36(n))
}

fn base36(mut n: u64) -> String {
    const D: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut out = Vec::new();
    loop {
        out.push(D[(n % 36) as usize]);
        n /= 36;
        if n == 0 {
            break;
        }
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

// ───────────────────────── almacén ─────────────────────────

/// La base de datos abierta.
pub struct Almacen {
    conn: Connection,
}

impl fmt::Debug for Almacen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Almacen").field("ruta", &self.conn.path()).finish()
    }
}

impl Almacen {
    /// Abre (o crea) la base de datos en `ruta`, crea la carpeta si hace falta y migra el esquema.
    pub fn abrir(ruta: &Path) -> Resultado<Almacen> {
        if let Some(dir) = ruta.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir)?;
        }
        let conn = Connection::open(ruta)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        Almacen::preparar(conn)
    }

    /// Base de datos en memoria (para pruebas).
    pub fn abrir_en_memoria() -> Resultado<Almacen> {
        Almacen::preparar(Connection::open_in_memory()?)
    }

    fn preparar(mut conn: Connection) -> Resultado<Almacen> {
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        esquema::migrar(&mut conn)?;
        Ok(Almacen { conn })
    }

    /// Versión del esquema (`PRAGMA user_version`).
    pub fn version_esquema(&self) -> Resultado<i64> {
        Ok(self.conn.query_row("PRAGMA user_version", [], |f| f.get(0))?)
    }

    /// Conexión, para consultas que aquí no estén (solo lectura, por favor).
    pub fn conexion(&self) -> &Connection {
        &self.conn
    }

    // ── tipado ──

    /// Todos los documentos de una colección, en su orden ([`Entidad::ORDEN`]).
    pub fn listar<T: Entidad>(&self) -> Resultado<Vec<T>> {
        listar_en(&self.conn, "", &[], None)
    }

    /// Un documento por id.
    pub fn obtener<T: Entidad>(&self, id: &str) -> Resultado<Option<T>> {
        obtener_en(&self.conn, id)
    }

    /// Guarda (crea o reemplaza) un documento. Si no tiene id, se le da uno nuevo.
    /// Devuelve el documento tal como quedó guardado.
    pub fn guardar<T: Entidad>(&mut self, doc: &T) -> Resultado<T> {
        guardar_en(&self.conn, doc.clone())
    }

    /// Cambia solo los campos de `cambios` (objeto JSON con nombres de campo en español).
    /// Los objetos anidados se combinan; las listas se reemplazan enteras.
    pub fn actualizar<T: Entidad>(&mut self, id: &str, cambios: &Value) -> Resultado<T> {
        let tx = self.conn.transaction()?;
        let doc = actualizar_en::<T>(&tx, id, cambios)?;
        tx.commit()?;
        Ok(doc)
    }

    /// Borra un documento. Devuelve si existía.
    pub fn borrar<T: Entidad>(&mut self, id: &str) -> Resultado<bool> {
        borrar_en(&self.conn, T::COLECCION, id)
    }

    /// Cuántos documentos tiene una colección.
    pub fn contar(&self, col: Coleccion) -> Resultado<usize> {
        let n: i64 = self.conn.query_row(&format!("SELECT COUNT(*) FROM {}", col.nombre()), [], |f| f.get(0))?;
        Ok(n as usize)
    }

    /// ¿No hay nada guardado? (Los avisos de botín no cuentan: los crea el lector de logs por su cuenta.)
    pub fn esta_vacia(&self) -> Resultado<bool> {
        for col in Coleccion::TODAS.into_iter().filter(|c| *c != Coleccion::Avisos) {
            if self.contar(col)? > 0 {
                return Ok(false);
            }
        }
        Ok(true)
    }

    // ── por nombre de colección (JSON) ──

    /// Todos los documentos de la colección, como JSON con los nombres en español.
    pub fn listar_json(&self, col: Coleccion) -> Resultado<Vec<Value>> {
        por_coleccion!(col, T => self.listar::<T>()?.iter().map(|d| Ok(serde_json::to_value(d)?)).collect())
    }

    /// Un documento de la colección, como JSON.
    pub fn obtener_json(&self, col: Coleccion, id: &str) -> Resultado<Option<Value>> {
        por_coleccion!(col, T => match self.obtener::<T>(id)? {
            Some(d) => Ok(Some(serde_json::to_value(d)?)),
            None => Ok(None),
        })
    }

    /// Guarda un documento JSON en la colección (acepta también los nombres de campo antiguos).
    /// Sin `id` (o vacío), se crea con uno nuevo. Devuelve el documento guardado.
    pub fn guardar_json(&mut self, col: Coleccion, doc: Value) -> Resultado<Value> {
        if !doc.is_object() {
            return Err(Error::Datos("El documento tiene que ser un objeto JSON".into()));
        }
        por_coleccion!(col, T => {
            let d: T = serde_json::from_value(doc)?;
            Ok(serde_json::to_value(self.guardar(&d)?)?)
        })
    }

    /// Ver [`Almacen::actualizar`].
    pub fn actualizar_json(&mut self, col: Coleccion, id: &str, cambios: &Value) -> Resultado<Value> {
        por_coleccion!(col, T => Ok(serde_json::to_value(self.actualizar::<T>(id, cambios)?)?))
    }

    /// Borra un documento de la colección. Devuelve si existía.
    pub fn borrar_json(&mut self, col: Coleccion, id: &str) -> Resultado<bool> {
        borrar_en(&self.conn, col, id)
    }

    // ── atajos ──

    pub fn builds(&self) -> Resultado<Vec<Build>> {
        self.listar()
    }
    pub fn personajes(&self) -> Resultado<Vec<Personaje>> {
        self.listar()
    }
    pub fn amigos(&self) -> Resultado<Vec<Amigo>> {
        self.listar()
    }
    pub fn equipos(&self) -> Resultado<Vec<Equipo>> {
        self.listar()
    }
    pub fn combos(&self) -> Resultado<Vec<Combo>> {
        self.listar()
    }
    pub fn mazmorras(&self) -> Resultado<Vec<Mazmorra>> {
        self.listar()
    }
    pub fn pasadas(&self) -> Resultado<Vec<Pasada>> {
        self.listar()
    }
    pub fn misiones(&self) -> Resultado<Vec<Mision>> {
        self.listar()
    }
    pub fn logs_vistos(&self) -> Resultado<Vec<LogVisto>> {
        self.listar()
    }

    /// Pasadas de un día ("AAAA-MM-DD").
    pub fn pasadas_del_dia(&self, fecha: &str) -> Resultado<Vec<Pasada>> {
        listar_en(&self.conn, "WHERE fecha = ?1", &[fecha], None)
    }

    /// Marca (o desmarca) que tienes una pieza o sublimación de una build. Devuelve la build guardada.
    pub fn pieza_tengo(&mut self, build_id: &str, indice: usize, sublimacion: bool, tengo: bool) -> Resultado<Build> {
        let tx = self.conn.transaction()?;
        let mut b: Build =
            obtener_en(&tx, build_id)?.ok_or_else(|| Error::NoEncontrado { coleccion: Coleccion::Builds, id: build_id.into() })?;
        let hueco = if sublimacion {
            b.sublimaciones.get_mut(indice).map(|s| &mut s.tengo)
        } else {
            b.piezas.get_mut(indice).map(|p| &mut p.tengo)
        };
        let Some(hueco) = hueco else {
            let que = if sublimacion { "sublimación" } else { "pieza" };
            return Err(Error::Datos(format!("La build «{}» no tiene la {que} número {indice}", b.nombre)));
        };
        *hueco = tengo;
        let b = guardar_en(&tx, b)?;
        tx.commit()?;
        Ok(b)
    }

    /// Guarda de una vez (en una transacción) lo que devuelve `wakfu_pasadas::confirmar`:
    /// la pasada, la marca de propuesta vista y, si aprendió el jefe, la mazmorra.
    pub fn guardar_confirmacion(&mut self, c: &Confirmacion) -> Resultado<Pasada> {
        let tx = self.conn.transaction()?;
        let pasada = guardar_en(&tx, c.pasada.clone())?;
        let mut visto = c.visto.clone();
        visto.pasada_id = Some(pasada.id.clone());
        guardar_en(&tx, visto)?;
        if let Some(m) = &c.mazmorra {
            guardar_en(&tx, m.clone())?;
        }
        tx.commit()?;
        Ok(pasada)
    }

    // ── avisos de botín ──

    pub fn guardar_aviso(&mut self, aviso: &Aviso) -> Resultado<Aviso> {
        self.guardar(aviso)
    }

    /// Los últimos `limite` avisos, del más reciente al más antiguo.
    pub fn avisos(&self, limite: usize) -> Resultado<Vec<Aviso>> {
        listar_en(&self.conn, "", &[], Some(limite))
    }

    /// Marca un aviso como visto. Devuelve si existía.
    pub fn marcar_aviso_visto(&mut self, id: &str) -> Resultado<bool> {
        Ok(self.conn.execute("UPDATE avisos SET visto = 1 WHERE id = ?1", [id])? > 0)
    }

    /// Marca todos los avisos como vistos. Devuelve cuántos cambiaron.
    pub fn marcar_avisos_vistos(&mut self) -> Resultado<usize> {
        Ok(self.conn.execute("UPDATE avisos SET visto = 1 WHERE visto = 0", [])?)
    }

    // ── importar ──

    /// Importa los datos de la app anterior: un archivo `<colección antigua>.json` por colección
    /// (`chars.json`, `runs.json`…), cada uno `{ id: documento }`. Solo con la base vacía
    /// ([`Almacen::esta_vacia`]); todo en una transacción. Los documentos que no se entienden se
    /// saltan y se cuentan en `omitidos`.
    pub fn importar_json_antiguo(&mut self, dir: &Path) -> Resultado<ResumenImportacion> {
        if !self.esta_vacia()? {
            return Err(Error::NoVacia);
        }
        if !dir.is_dir() {
            return Err(Error::Datos(format!("No encuentro la carpeta de datos antiguos: {}", dir.display())));
        }
        let tx = self.conn.transaction()?;
        let resumen = importar::importar(&tx, dir)?;
        tx.commit()?;
        Ok(resumen)
    }
}

// ───────────────────────── operaciones sobre una conexión ─────────────────────────

fn columnas<T: Entidad>() -> String {
    T::COLUMNAS.iter().map(|c| c.nombre).collect::<Vec<_>>().join(", ")
}

pub(crate) fn listar_en<T: Entidad>(conn: &Connection, filtro: &str, params: &[&str], limite: Option<usize>) -> Resultado<Vec<T>> {
    let limite = limite.map(|l| format!(" LIMIT {}", l.min(i64::MAX as usize))).unwrap_or_default();
    let sql = format!("SELECT {} FROM {} {filtro} ORDER BY {}{limite}", columnas::<T>(), T::COLECCION.nombre(), T::ORDEN);
    let mut st = conn.prepare_cached(&sql)?;
    let mut filas = st.query(params_from_iter(params.iter()))?;
    let mut out = Vec::new();
    while let Some(f) = filas.next()? {
        out.push(entidad::de_fila(f)?);
    }
    Ok(out)
}

pub(crate) fn obtener_en<T: Entidad>(conn: &Connection, id: &str) -> Resultado<Option<T>> {
    let sql = format!("SELECT {} FROM {} WHERE id = ?1", columnas::<T>(), T::COLECCION.nombre());
    let mut st = conn.prepare_cached(&sql)?;
    let fila = st.query_row([id], |f| Ok(entidad::de_fila::<T>(f))).optional()?;
    fila.transpose()
}

pub(crate) fn guardar_en<T: Entidad>(conn: &Connection, mut doc: T) -> Resultado<T> {
    doc.normalizar();
    if doc.id().trim().is_empty() {
        let id = doc.id_natural().unwrap_or_else(|| nuevo_id(T::PREFIJO));
        doc.poner_id(id);
    }
    let valores = entidad::a_fila(&doc)?;
    let marcas = (1..=T::COLUMNAS.len()).map(|i| format!("?{i}")).collect::<Vec<_>>().join(", ");
    let sql = format!("INSERT OR REPLACE INTO {} ({}) VALUES ({marcas})", T::COLECCION.nombre(), columnas::<T>());
    conn.prepare_cached(&sql)?.execute(params_from_iter(valores))?;
    Ok(doc)
}

fn actualizar_en<T: Entidad>(conn: &Connection, id: &str, cambios: &Value) -> Resultado<T> {
    let Value::Object(cambios) = cambios else { return Err(Error::Datos("Los cambios tienen que ser un objeto JSON".into())) };
    let actual: T = obtener_en(conn, id)?.ok_or_else(|| Error::NoEncontrado { coleccion: T::COLECCION, id: id.into() })?;
    let mut v = serde_json::to_value(&actual)?;
    let Value::Object(map) = &mut v else { return Err(Error::Datos("el documento no es un objeto".into())) };
    for clave in cambios.keys() {
        if clave == "id" {
            if cambios.get("id").and_then(Value::as_str) != Some(id) {
                return Err(Error::Datos("No se puede cambiar el id de un documento".into()));
            }
        } else if !map.contains_key(clave) {
            return Err(Error::Datos(format!("{} no tiene el campo «{clave}»", T::COLECCION.nombre())));
        }
    }
    for (k, nuevo) in cambios {
        match map.get_mut(k) {
            Some(viejo) => combinar(viejo, nuevo),
            None => {
                map.insert(k.clone(), nuevo.clone());
            }
        }
    }
    let mut doc: T = serde_json::from_value(v)?;
    doc.poner_id(id.to_string());
    guardar_en(conn, doc)
}

/// Combina como el `deepMerge` de la app anterior: objetos campo a campo; lo demás se reemplaza.
fn combinar(viejo: &mut Value, nuevo: &Value) {
    match (viejo, nuevo) {
        (Value::Object(a), Value::Object(b)) => {
            for (k, v) in b {
                match a.get_mut(k) {
                    Some(x) if x.is_object() && v.is_object() => combinar(x, v),
                    _ => {
                        a.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        (viejo, nuevo) => *viejo = nuevo.clone(),
    }
}

fn borrar_en(conn: &Connection, col: Coleccion, id: &str) -> Resultado<bool> {
    Ok(conn.execute(&format!("DELETE FROM {} WHERE id = ?1", col.nombre()), [id])? > 0)
}

/// Colección por nombre (nuevo o antiguo), con error en español.
pub fn coleccion(nombre: &str) -> Resultado<Coleccion> {
    Coleccion::desde_nombre(nombre).ok_or_else(|| Error::ColeccionDesconocida(nombre.to_string()))
}
