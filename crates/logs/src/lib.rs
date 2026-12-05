//! Lectura de los logs del juego en modo SOLO LECTURA.
//!
//! Regla número uno: cada archivo se abre solo para leer, se lee lo nuevo y se cierra en cada
//! pasada. Nunca se escribe, borra ni renombra nada en la carpeta del juego, y nunca se deja un
//! archivo abierto. En Windows, Rust abre los archivos compartiendo lectura, escritura y borrado,
//! así que el juego puede seguir escribiendo y rotando.
//!
//! - [`LogWatcher`] vigila `wakfu.log` y sus rotaciones (`wakfu.log.1`, …). Cada archivo se
//!   identifica por su inode (fecha de creación en Windows): con varios clientes abiertos, cada uno
//!   sigue escribiendo en el archivo que abrió aunque el juego lo renombre.
//! - Cada [`Batch`] dice qué líneas ya estaban escritas al abrir el programa (`viejas`) y cuáles
//!   son nuevas: el botín solo mira las nuevas.
//! - [`split_line`] / [`split_channel`] parten una línea en hora, canal y texto.
//! - [`date_line`] pone fecha a la hora de una línea a partir de la fecha de modificación del archivo.

use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::SystemTime;

use chrono::{DateTime, Duration, Local, NaiveTime, TimeZone};
use indexmap::IndexMap;
use regex::Regex;

/// Identifica de qué archivo de log sale cada línea (inode en Linux).
pub type SourceId = u64;

/// Canales de los mensajes del juego (botín, misiones…) en cada idioma del cliente.
pub const INFO_CHANNELS: [&str; 4] = ["Información (juego)", "Information (jeu)", "Information (game)", "Informação (jogo)"];

/// ¿Es el canal de los mensajes del juego (`[Información (juego)]`)?
pub fn es_canal_info(channel: &str) -> bool {
    INFO_CHANNELS.iter().any(|c| channel.starts_with(c))
}

/// Carpeta de los logs del juego (solo se lee).
pub fn default_log_dir() -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    if cfg!(windows) {
        let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| home.join("AppData").join("Roaming"));
        return base.join("zaap").join("gamesLogs").join("wakfu").join("logs");
    }
    if cfg!(target_os = "macos") {
        return home.join("Library/Application Support/zaap/gamesLogs/wakfu/logs");
    }
    home.join(".config/zaap/gamesLogs/wakfu/logs")
}

/// Carpeta propia del programa para su configuración (nunca la del juego).
pub fn config_dir() -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| home.join("AppData").join("Roaming"))
    } else if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else {
        std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| home.join(".config"))
    };
    base.join("wakfu-overlay")
}

// ── partir líneas ──────────────────────────────────────────────────────────────

static RE_LOG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*[A-Z]+\s+(\d{1,2}:\d{2}:\d{2}),\d+\s+\[[^\]]*\]\s+\([^)]*\)\s+-\s+(.*)$").expect("regex RE_LOG"));
static RE_CHAT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d{1,2}:\d{2}:\d{2}),\d+\s+-\s+(.*)$").expect("regex RE_CHAT"));
static RE_CHANNEL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[([^\]]+)\]\s?(.*)$").expect("regex RE_CHANNEL"));

/// Hora y mensaje de una línea de wakfu.log o del chat.
pub fn split_line(line: &str) -> Option<(&str, &str)> {
    let c = RE_LOG.captures(line).or_else(|| RE_CHAT.captures(line))?;
    Some((c.get(1)?.as_str(), c.get(2)?.as_str()))
}

/// Canal y texto: "[Información (combate)] X lanza..." -> ("Información (combate)", "X lanza...").
pub fn split_channel(msg: &str) -> Option<(&str, &str)> {
    let c = RE_CHANNEL.captures(msg)?;
    Some((c.get(1)?.as_str(), c.get(2)?.as_str().trim()))
}

/// Pone fecha a la hora de una línea: el último momento con esa hora antes de `reference`
/// (la fecha de modificación del archivo). Un wakfu.log cubre menos de un día.
pub fn date_line(ts: &str, reference: DateTime<Local>) -> Option<DateTime<Local>> {
    let t = NaiveTime::parse_from_str(ts, "%H:%M:%S").ok()?;
    let mut dt = Local.from_local_datetime(&reference.date_naive().and_time(t)).earliest()?;
    if dt > reference + Duration::minutes(2) {
        dt -= Duration::days(1);
    }
    Some(dt)
}

// ── lectura ────────────────────────────────────────────────────────────────────

/// Identidad del archivo que sobrevive a los renombres de la rotación.
fn file_id(meta: &fs::Metadata, path: &Path) -> u64 {
    #[cfg(unix)]
    {
        let _ = path;
        use std::os::unix::fs::MetadataExt;
        meta.ino()
    }
    #[cfg(windows)]
    {
        let _ = path;
        use std::os::windows::fs::MetadataExt;
        meta.creation_time()
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = meta;
        use std::hash::{Hash, Hasher};
        let mut s = std::collections::hash_map::DefaultHasher::new();
        path.hash(&mut s);
        s.finish()
    }
}

/// Lee como mucho `max_bytes` desde `offset`. Abre en solo lectura y cierra al salir.
pub fn read_only_chunk(path: &Path, offset: u64, max_bytes: u64) -> std::io::Result<Vec<u8>> {
    let mut fh = File::open(path)?; // solo lectura
    fh.seek(SeekFrom::Start(offset))?;
    let mut out = Vec::new();
    fh.take(max_bytes).read_to_end(&mut out)?;
    Ok(out)
}

/// Archivo identificado por inode: sigue leyéndolo aunque el juego lo renombre.
#[derive(Debug)]
pub struct TrackedFile {
    pub id: SourceId,
    pub path: PathBuf,
    pos: u64,
    buf: Vec<u8>,
    /// tamaño del archivo cuando el programa lo vio por primera vez (lo de antes es «viejo»)
    inicio: u64,
}

impl TrackedFile {
    /// Lee lo nuevo. Devuelve las líneas completas y cuántas de ellas (las primeras) ya estaban
    /// escritas cuando el programa abrió el archivo.
    pub fn poll(&mut self) -> (Vec<String>, usize) {
        let Ok(meta) = fs::metadata(&self.path) else { return (Vec::new(), 0) };
        let size = meta.len();
        if size < self.pos {
            // truncado: todo lo que venga ahora es nuevo
            self.pos = 0;
            self.buf.clear();
            self.inicio = 0;
        }
        if size == self.pos {
            return (Vec::new(), 0);
        }
        let Ok(data) = read_only_chunk(&self.path, self.pos, 8 * 1024 * 1024) else { return (Vec::new(), 0) };
        // posición en el archivo del primer byte de `buf`
        let base = self.pos - self.buf.len() as u64;
        self.pos += data.len() as u64;
        self.buf.extend_from_slice(&data);
        let mut lines = Vec::new();
        let mut viejas = 0;
        let mut start = 0;
        for (i, b) in self.buf.iter().enumerate() {
            if *b == b'\n' {
                let raw = String::from_utf8_lossy(&self.buf[start..i]);
                lines.push(raw.trim_end_matches('\r').to_string());
                if base + (i as u64) < self.inicio {
                    viejas += 1;
                }
                start = i + 1;
            }
        }
        self.buf.drain(..start); // la última puede estar a medio escribir
        (lines, viejas)
    }
}

/// Lo nuevo de un archivo en una pasada.
pub struct Batch {
    pub id: SourceId,
    pub path: PathBuf,
    pub modified: SystemTime,
    pub lines: Vec<String>,
    /// las primeras `viejas` líneas ya estaban escritas al abrir el programa; `lines[viejas..]` son nuevas
    pub viejas: usize,
}

impl Batch {
    /// Las líneas escritas después de abrir el programa.
    pub fn nuevas(&self) -> &[String] {
        &self.lines[self.viejas.min(self.lines.len())..]
    }
}

/// Vigila wakfu.log y sus rotaciones. Cada archivo (inode) es una fuente distinta, porque
/// con varios clientes abiertos cada uno sigue escribiendo en el archivo que abrió.
#[derive(Debug)]
pub struct LogWatcher {
    pub dir: PathBuf,
    base: String,
    from_start: bool,
    files: IndexMap<SourceId, TrackedFile>,
    first: bool,
}

impl LogWatcher {
    /// `target` es la carpeta de los logs o un archivo concreto. Con `from_start` lee también lo
    /// que ya estaba escrito (marcado como viejo); sin él empieza al final de cada archivo.
    pub fn new(target: &Path, from_start: bool) -> Self {
        let (dir, base) = if target.is_dir() {
            (target.to_path_buf(), "wakfu.log".to_string())
        } else {
            (
                target.parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from(".")),
                target.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "wakfu.log".into()),
            )
        };
        LogWatcher { dir, base, from_start, files: IndexMap::new(), first: true }
    }

    fn candidates(&self) -> Vec<(PathBuf, fs::Metadata)> {
        let Ok(rd) = fs::read_dir(&self.dir) else { return Vec::new() };
        let mut out: Vec<(PathBuf, fs::Metadata)> = rd
            .flatten()
            .filter(|e| {
                let n = e.file_name().to_string_lossy().into_owned();
                n == self.base
                    || n.strip_prefix(&self.base)
                        .and_then(|r| r.strip_prefix('.'))
                        .is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit()))
            })
            .filter_map(|e| {
                let m = e.metadata().ok()?;
                m.is_file().then(|| (e.path(), m))
            })
            .collect();
        out.sort_by_key(|(_, m)| m.modified().unwrap_or(SystemTime::UNIX_EPOCH)); // el más antiguo primero
        out
    }

    /// Lee lo nuevo de cada archivo. Devuelve también los archivos que ya no existen.
    ///
    /// Los archivos que ya existían en la primera pasada marcan como viejo todo lo que tenían
    /// escrito entonces (aunque se lea en varias pasadas si es muy grande). Los que aparecen
    /// después (rotación) son nuevos desde el primer byte.
    pub fn poll(&mut self) -> (Vec<Batch>, Vec<SourceId>) {
        let mut seen: IndexMap<SourceId, (PathBuf, fs::Metadata)> = IndexMap::new();
        for (p, m) in self.candidates() {
            seen.insert(file_id(&m, &p), (p, m));
        }
        let mut out = Vec::new();
        for (id, (path, meta)) in &seen {
            let first = self.first;
            let tf = self.files.entry(*id).or_insert_with(|| TrackedFile {
                id: *id,
                path: path.clone(),
                pos: if first && !self.from_start { meta.len() } else { 0 },
                buf: Vec::new(),
                inicio: if first { meta.len() } else { 0 },
            });
            tf.path = path.clone();
            let (lines, viejas) = tf.poll();
            if !lines.is_empty() {
                let modified = fs::metadata(path).and_then(|m| m.modified()).unwrap_or_else(|_| SystemTime::now());
                out.push(Batch { id: *id, path: path.clone(), modified, lines, viejas });
            }
        }
        let gone: Vec<SourceId> = self.files.keys().copied().filter(|k| !seen.contains_key(k)).collect();
        for k in &gone {
            self.files.shift_remove(k);
        }
        self.first = false;
        (out, gone)
    }

    /// Nombres de los archivos que se están leyendo.
    pub fn watched(&self) -> Vec<String> {
        self.files.values().map(|f| f.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()).collect()
    }
}
