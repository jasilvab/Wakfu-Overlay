//! Combates de Wakfu: lee los logs (solo lectura, con wakfu-logs) y lleva los combates de cada
//! cliente abierto, la caza Modulox y la vista que dibuja el overlay. No sabe nada de ventanas:
//! la app de escritorio le pide una "vista" ([`Core::view`]).
//!
//! - [`parser`]: líneas de wakfu.log → combates ([`model::History`]).
//! - [`hunt`]: caza Modulox por cliente.
//! - [`view`]: la vista del overlay (tipos en `wakfu_modelo::combate`).
//! - [`data`], [`images`]: clases, colores, elementos e iconos de clase/monstruo.
//! - [`Core::summary`]: el resumen en texto de `wakfu-tools resumen`.

pub mod data;
pub mod hunt;
pub mod images;
pub mod model;
pub mod parser;
pub mod view;

/// La lectura de logs (solo lectura) vive en su propio crate.
pub use wakfu_logs as logs;

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use chrono::{DateTime, Local};
use indexmap::IndexMap;

use hunt::{Hunt, HuntTracker, SavedHunt};
use images::Images;
use logs::{split_channel, split_line, LogWatcher};
use model::{History, SourceId, TABS};
use parser::Parser;

/// Lo que se sabe de un archivo de log (un cliente del juego).
#[derive(Debug)]
pub struct Source {
    pub parser: Parser,
    pub hunt: HuntTracker,
    pub last_line: Option<Instant>,
    pub file: String,
}

/// Una línea nueva del canal `[Información (juego)]` (para el detector de botín).
#[derive(Debug, Clone)]
pub struct LineaInfo {
    pub fuente: SourceId,
    pub linea: String,
    /// fecha de modificación del archivo al leerla: con ella se pone fecha a la hora de la línea
    pub referencia: DateTime<Local>,
}

/// Lo que entró en una pasada de [`Core::poll_lineas`].
#[derive(Debug, Default)]
pub struct Lectura {
    /// cuántas líneas se leyeron (viejas y nuevas)
    pub lineas: usize,
    /// las líneas de `[Información (juego)]` escritas DESPUÉS de abrir el programa
    /// (nunca lo que ya estaba en los logs: eso lo marca wakfu-logs como viejo)
    pub info_nuevas: Vec<LineaInfo>,
}

pub struct Core {
    pub watcher: LogWatcher,
    pub history: History,
    pub sources: IndexMap<SourceId, Source>,
    pub images: Images,
    /// cuentas definidas a mano: nombre -> personajes (cuentas.json, opcional)
    pub accounts: IndexMap<String, Vec<String>>,
    saved_hunts: Vec<SavedHunt>,
    state_dir: Option<PathBuf>,
    /// sube cada vez que cambia algo que la interfaz deba volver a pedir
    pub version: u64,
}

impl Core {
    /// `assets` es la carpeta assets/ del proyecto y `monsters_txt` data/monstruos.txt.
    /// `state_dir` es la carpeta propia del overlay (None en pruebas: no se guarda nada).
    pub fn new(log_target: &Path, from_start: bool, assets: &Path, monsters_txt: &Path, state_dir: Option<PathBuf>) -> Self {
        let mut core = Core {
            watcher: LogWatcher::new(log_target, from_start),
            history: History::default(),
            sources: IndexMap::new(),
            images: Images::new(assets, monsters_txt),
            accounts: IndexMap::new(),
            saved_hunts: Vec::new(),
            state_dir,
            version: 0,
        };
        if let Some(dir) = &core.state_dir {
            if let Ok(t) = fs::read_to_string(dir.join("cuentas.json")) {
                core.accounts = serde_json::from_str(&t).unwrap_or_default();
            }
            if let Ok(t) = fs::read_to_string(dir.join("cazas.json")) {
                core.saved_hunts = serde_json::from_str(&t).unwrap_or_default();
            }
        }
        core
    }

    /// Lee lo nuevo de todos los archivos. Devuelve cuántas líneas entraron.
    pub fn poll(&mut self) -> usize {
        self.poll_lineas().lineas
    }

    /// Como [`Core::poll`], pero devuelve además las líneas nuevas de `[Información (juego)]`.
    pub fn poll_lineas(&mut self) -> Lectura {
        let (batches, gone) = self.watcher.poll();
        let mut info_nuevas = Vec::new();
        let now = Local::now();
        let mut n = 0;
        let mut hunt_changed = false;
        for b in batches {
            let reference: DateTime<Local> = b.modified.into();
            let src = self.sources.entry(b.id).or_insert_with(|| Source {
                parser: Parser::new(b.id),
                hunt: HuntTracker::default(),
                last_line: None,
                file: String::new(),
            });
            src.file = b.path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
            src.last_line = Some(Instant::now());
            for line in &b.lines {
                src.parser.feed(&mut self.history, line);
                hunt_changed |= src.hunt.feed(line, reference, now);
            }
            for line in b.nuevas() {
                let es_info = split_line(line).and_then(|(_, msg)| split_channel(msg)).is_some_and(|(canal, _)| logs::es_canal_info(canal));
                if es_info {
                    info_nuevas.push(LineaInfo { fuente: b.id, linea: line.clone(), referencia: reference });
                }
            }
            n += b.lines.len();
        }
        if hunt_changed || !gone.is_empty() {
            self.save_hunts();
        }
        for g in gone {
            self.sources.shift_remove(&g);
        }
        if n > 0 || hunt_changed {
            self.version += 1;
        }
        Lectura { lineas: n, info_nuevas }
    }

    /// Personajes de los combates de un archivo (los del cliente que lo escribe).
    pub fn source_allies(&self, id: SourceId) -> HashSet<String> {
        self.history.fights.iter().filter(|f| f.source == id).flat_map(|f| f.allies.iter().cloned()).collect()
    }

    fn save_hunts(&mut self) {
        let now = Local::now().timestamp();
        let live: Vec<(Vec<String>, Hunt)> = self
            .sources
            .keys()
            .filter_map(|id| {
                let h = self.sources[id].hunt.hunt.clone()?;
                let mut allies: Vec<String> = self.source_allies(*id).into_iter().collect();
                allies.sort();
                (!allies.is_empty()).then_some((allies, h))
            })
            .collect();
        for (allies, h) in live {
            self.saved_hunts.retain(|s| s.allies != allies);
            self.saved_hunts.push(SavedHunt { allies, hunt: h });
        }
        self.saved_hunts.retain(|s| s.hunt.fresh(now));
        self.saved_hunts.sort_by_key(|s| -s.hunt.at);
        self.saved_hunts.truncate(10);
        if let Some(dir) = &self.state_dir {
            if fs::create_dir_all(dir).is_ok() {
                let tmp = dir.join("cazas.json.part");
                if let Ok(t) = serde_json::to_string_pretty(&self.saved_hunts) {
                    if fs::write(&tmp, t).is_ok() {
                        let _ = fs::rename(&tmp, dir.join("cazas.json"));
                    }
                }
            }
        }
    }

    /// La caza que corresponde a unos personajes (los del combate que se ve, o el equipo elegido).
    /// `prefer` es el archivo del combate que se ve: su caza gana.
    pub fn hunt_for(&self, names: Option<&HashSet<String>>, prefer: Option<SourceId>) -> Option<Hunt> {
        let now = Local::now().timestamp();
        let mut best: Option<(u8, i64, Hunt)> = None;
        let mut offer = |prio: u8, h: &Hunt| {
            if h.fresh(now) && best.as_ref().is_none_or(|(p, at, _)| (prio, h.at) > (*p, *at)) {
                best = Some((prio, h.at, h.clone()));
            }
        };
        for (id, src) in &self.sources {
            let Some(h) = &src.hunt.hunt else { continue };
            if prefer == Some(*id) {
                offer(3, h);
                continue;
            }
            match names {
                None => offer(1, h),
                Some(ns) => {
                    if self.source_allies(*id).iter().any(|a| ns.contains(a)) {
                        offer(2, h);
                    }
                }
            }
        }
        for s in &self.saved_hunts {
            if names.is_none_or(|ns| s.allies.iter().any(|a| ns.contains(a))) {
                offer(0, &s.hunt);
            }
        }
        best.map(|b| b.2)
    }

    /// Cuántos archivos han recibido líneas hace poco (clientes del juego activos).
    pub fn active_clients(&self, secs: u64) -> usize {
        self.sources.values().filter(|s| s.last_line.is_some_and(|t| t.elapsed().as_secs() <= secs)).count()
    }

    /// Texto igual al de `python3 -m wakfu_overlay --resumen` (y al del overlay anterior en Rust).
    pub fn summary(&self, allies_only: bool) -> String {
        let fights = self.history.visible();
        if fights.is_empty() {
            return "No se encontraron combates en los logs.\n".into();
        }
        let mut out = String::new();
        for (i, f) in fights.iter().enumerate() {
            let estado = if f.ended { "terminado" } else { "en curso" };
            let multi = if f.clients > 1 { format!("  ({} clientes)", f.clients) } else { String::new() };
            out += &format!(
                "\n═══ Combate {}/{}  id={}  {}  duración {}  ({}){}\n",
                i + 1,
                fights.len(),
                f.fight_id.as_deref().unwrap_or("?"),
                f.first_ts.as_deref().unwrap_or(""),
                view::fmt_dur(f.elapsed),
                estado,
                multi
            );
            if !f.allies.is_empty() {
                let mut allies: Vec<&String> = f.allies.iter().collect();
                allies.sort();
                let list: Vec<String> = allies.iter().map(|a| format!("{} [{}]", a, f.class_of(a).unwrap_or("?"))).collect();
                out += &format!("    Aliados: {}\n", list.join(", "));
            }
            for (t, (_, title)) in TABS.iter().enumerate() {
                let rows = f.rows(t, allies_only);
                if rows.is_empty() {
                    continue;
                }
                let total = rows.iter().map(|r| r.1).sum::<i64>().max(1);
                out += &format!("  ─ {title}\n");
                for (actor, val, sources) in rows.iter().take(8) {
                    let mut top: Vec<(&String, i64)> = sources.iter().map(|(k, e)| (k, e.value)).collect();
                    top.sort_by_key(|x| std::cmp::Reverse(x.1));
                    let det: Vec<String> = top.iter().take(3).map(|(k, v)| format!("{} {}", k, view::fmt_num(*v))).collect();
                    out += &format!(
                        "    {:<22} {:>9} {:5.1}%   [{}]\n",
                        actor,
                        view::fmt_num(*val),
                        100.0 * *val as f64 / total as f64,
                        det.join(", ")
                    );
                }
            }
        }
        out
    }
}
