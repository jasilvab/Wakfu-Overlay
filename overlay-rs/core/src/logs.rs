//! Lectura de los logs del juego en modo SOLO LECTURA.
//!
//! Cada archivo se abre solo para leer, se lee lo nuevo y se cierra en cada pasada:
//! nunca se escribe ni se deja abierto. En Windows, Rust abre los archivos compartiendo
//! lectura, escritura y borrado, así que el juego puede seguir escribiendo y rotando.

use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use indexmap::IndexMap;

use crate::model::SourceId;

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

/// Carpeta propia del overlay para su configuración (nunca la del juego).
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
}

impl TrackedFile {
    pub fn poll(&mut self) -> Vec<String> {
        let Ok(meta) = fs::metadata(&self.path) else { return Vec::new() };
        let size = meta.len();
        if size < self.pos {
            // truncado
            self.pos = 0;
            self.buf.clear();
        }
        if size == self.pos {
            return Vec::new();
        }
        let Ok(data) = read_only_chunk(&self.path, self.pos, 8 * 1024 * 1024) else { return Vec::new() };
        self.pos += data.len() as u64;
        self.buf.extend_from_slice(&data);
        let mut lines = Vec::new();
        let mut start = 0;
        for (i, b) in self.buf.iter().enumerate() {
            if *b == b'\n' {
                let raw = String::from_utf8_lossy(&self.buf[start..i]);
                lines.push(raw.trim_end_matches('\r').to_string());
                start = i + 1;
            }
        }
        self.buf.drain(..start); // la última puede estar a medio escribir
        lines
    }
}

/// Lo nuevo de un archivo en una pasada.
pub struct Batch {
    pub id: SourceId,
    pub path: PathBuf,
    pub modified: SystemTime,
    pub lines: Vec<String>,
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
    pub fn poll(&mut self) -> (Vec<Batch>, Vec<SourceId>) {
        let mut seen: IndexMap<SourceId, (PathBuf, fs::Metadata)> = IndexMap::new();
        for (p, m) in self.candidates() {
            seen.insert(file_id(&m, &p), (p, m));
        }
        let mut out = Vec::new();
        for (id, (path, meta)) in &seen {
            let tf = self.files.entry(*id).or_insert_with(|| TrackedFile {
                id: *id,
                path: path.clone(),
                pos: if self.first && !self.from_start { meta.len() } else { 0 },
                buf: Vec::new(),
            });
            tf.path = path.clone();
            let lines = tf.poll();
            if !lines.is_empty() {
                let modified = fs::metadata(path).and_then(|m| m.modified()).unwrap_or_else(|_| SystemTime::now());
                out.push(Batch { id: *id, path: path.clone(), modified, lines });
            }
        }
        let gone: Vec<SourceId> = self.files.keys().copied().filter(|k| !seen.contains_key(k)).collect();
        for k in &gone {
            self.files.shift_remove(k);
        }
        self.first = false;
        (out, gone)
    }

    pub fn watched(&self) -> Vec<String> {
        self.files.values().map(|f| f.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()).collect()
    }
}
