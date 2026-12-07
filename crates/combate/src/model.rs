//! Un combate y el historial de combates (solo en memoria).

use std::collections::HashSet;
use std::time::Instant;

use indexmap::{IndexMap, IndexSet};

use crate::data::breed_name;

/// clave interna y título en la interfaz
pub use wakfu_modelo::combate::TABS;
pub const UNATTRIBUTED: &str = "Sin atribuir";

pub const DANO: usize = 0;
pub const CURAS: usize = 1;
pub const ARMADURA: usize = 2;
pub const TANQUEO: usize = 3;

pub fn tab_index(key: &str) -> Option<usize> {
    TABS.iter().position(|(k, _)| *k == key)
}

/// Identifica de qué archivo de log sale cada combate (inode en Linux).
pub use wakfu_logs::SourceId;

pub fn ts_seconds(ts: &str) -> i64 {
    let mut it = ts.split(':').map(|p| p.parse::<i64>().unwrap_or(0));
    let (h, m, s) = (it.next().unwrap_or(0), it.next().unwrap_or(0), it.next().unwrap_or(0));
    h * 3600 + m * 60 + s
}

/// Un hechizo/fuente dentro del desglose de un personaje.
#[derive(Debug, Default, Clone)]
pub struct Entry {
    pub value: i64,
    pub hits: u32,
    pub crits: u32,
    pub elements: IndexMap<String, i64>,
}

pub type Sources = IndexMap<String, Entry>;

#[derive(Debug)]
pub struct Fight {
    /// número interno, creciente: también sirve de identificador estable para la interfaz
    pub seq: u64,
    pub activity: u64,
    pub source: SourceId,
    pub fight_id: Option<String>,
    pub ended: bool,
    pub duplicate: bool,
    pub first_ts: Option<String>,
    pub last_ts: Option<String>,
    pub elapsed: i64,
    pub allies: IndexSet<String>,
    pub ai: IndexSet<String>,
    pub obstacles: HashSet<String>,
    pub breed: IndexMap<String, i32>,
    pub summons: IndexMap<String, String>,
    pub turns: IndexMap<String, u32>,
    /// cuántos clientes del juego escriben este combate en el mismo archivo
    pub clients: u32,
    /// stats[pestaña][actor][fuente]
    pub stats: [IndexMap<String, Sources>; 4],
    /// cuándo llegó la última línea de este combate (para no saltar de combate con varios clientes)
    pub last_seen: Option<Instant>,
}

impl Fight {
    fn new(seq: u64, source: SourceId, fight_id: Option<String>) -> Self {
        Fight {
            seq,
            activity: seq,
            source,
            fight_id,
            ended: false,
            duplicate: false,
            first_ts: None,
            last_ts: None,
            elapsed: 0,
            allies: IndexSet::new(),
            ai: IndexSet::new(),
            obstacles: HashSet::new(),
            breed: IndexMap::new(),
            summons: IndexMap::new(),
            turns: IndexMap::new(),
            clients: 1,
            stats: Default::default(),
            last_seen: None,
        }
    }

    // ── equipos ──────────────────────────────────────────────────────────────
    pub fn owner_of<'a>(&'a self, name: &'a str) -> &'a str {
        let mut name = name;
        for _ in 0..5 {
            match self.summons.get(name) {
                Some(next) if next != name => name = next,
                _ => break,
            }
        }
        name
    }

    pub fn team(&self, name: &str) -> Option<char> {
        let o = self.owner_of(name);
        if self.allies.contains(o) {
            Some('A')
        } else if self.ai.contains(o) || self.ai.contains(name) {
            Some('E')
        } else {
            None
        }
    }

    pub fn same_team(&self, a: &str, b: &str) -> bool {
        match (self.team(a), self.team(b)) {
            (Some(x), Some(y)) => x == y,
            _ => false,
        }
    }

    pub fn total(&self, tab: usize, name: &str) -> i64 {
        self.stats[tab].get(name).map(|s| s.values().map(|e| e.value).sum()).unwrap_or(0)
    }

    pub fn received(&self, name: &str) -> i64 {
        self.total(TANQUEO, name)
    }

    pub fn dealt(&self, name: &str) -> i64 {
        self.total(DANO, name)
    }

    /// Monstruos del combate (sin balizas ni invocaciones), en orden de daño recibido.
    pub fn monsters(&self) -> Vec<String> {
        let mut names: Vec<String> =
            self.ai.iter().filter(|n| !self.obstacles.contains(*n) && !self.summons.contains_key(*n)).cloned().collect();
        names.sort_by_key(|n| -self.received(n));
        names
    }

    pub fn knows(&self, name: &str) -> bool {
        self.allies.contains(name) || self.ai.contains(name) || self.summons.contains_key(name)
    }

    pub fn class_of(&self, name: &str) -> Option<&'static str> {
        self.breed.get(name).and_then(|b| breed_name(*b))
    }

    // ── datos ────────────────────────────────────────────────────────────────
    pub fn add(&mut self, tab: usize, actor: &str, source: &str, value: i64, element: Option<&str>, crit: bool) {
        let e = self.stats[tab].entry(actor.to_string()).or_default().entry(source.to_string()).or_default();
        e.value += value;
        e.hits += 1;
        if crit {
            e.crits += 1;
        }
        if let Some(el) = element {
            *e.elements.entry(el.to_string()).or_insert(0) += value;
        }
    }

    /// [(actor, total, fuentes)] ordenado de mayor a menor. Con `allies_only`, solo tu equipo (y sus
    /// invocaciones); si aún no se sabe quién es tu equipo (el programa se abrió a mitad del combate),
    /// al menos fuera los que el juego marca como IA.
    pub fn rows(&self, tab: usize, allies_only: bool) -> Vec<(&str, i64, &Sources)> {
        let conocidos = !self.allies.is_empty();
        let mut out: Vec<(&str, i64, &Sources)> = self.stats[tab]
            .iter()
            .filter(|(actor, _)| match (allies_only, conocidos) {
                (false, _) => true,
                (true, true) => self.team(actor) == Some('A'),
                (true, false) => self.team(actor) != Some('E'),
            })
            .map(|(actor, s)| (actor.as_str(), s.values().map(|e| e.value).sum::<i64>(), s))
            .filter(|r| r.1 > 0)
            .collect();
        out.sort_by_key(|r| std::cmp::Reverse(r.1));
        out
    }

    pub fn is_empty(&self) -> bool {
        self.stats.iter().all(|t| t.is_empty())
    }
}

#[derive(Debug)]
pub struct History {
    pub keep: usize,
    pub fights: Vec<Fight>,
    counter: u64,
}

impl Default for History {
    fn default() -> Self {
        History::new(60)
    }
}

impl History {
    pub fn new(keep: usize) -> Self {
        History { keep, fights: Vec::new(), counter: 0 }
    }

    pub fn get(&self, seq: u64) -> Option<&Fight> {
        self.fights.iter().find(|f| f.seq == seq)
    }

    pub fn get_mut(&mut self, seq: u64) -> Option<&mut Fight> {
        self.fights.iter_mut().find(|f| f.seq == seq)
    }

    pub fn is_open(&self, seq: u64) -> bool {
        self.get(seq).is_some_and(|f| !f.ended)
    }

    pub fn new_fight(&mut self, source: SourceId, fight_id: Option<String>) -> u64 {
        self.counter += 1;
        let seq = self.counter;
        self.fights.push(Fight::new(seq, source, fight_id));
        let visible: Vec<u64> = self.visible().iter().map(|f| f.seq).collect();
        if visible.len() > self.keep {
            let drop: HashSet<u64> = visible[..visible.len() - self.keep].iter().copied().collect();
            self.fights.retain(|f| !drop.contains(&f.seq));
        }
        seq
    }

    pub fn touch(&mut self, seq: u64, ts: Option<&str>) {
        self.counter += 1;
        let c = self.counter;
        let Some(f) = self.get_mut(seq) else { return };
        f.activity = c;
        f.last_seen = Some(Instant::now());
        let Some(ts) = ts else { return };
        match &f.first_ts {
            None => f.first_ts = Some(ts.to_string()),
            Some(_) => {
                if let Some(last) = &f.last_ts {
                    let mut d = ts_seconds(ts) - ts_seconds(last);
                    if d < -43200 {
                        d += 86400; // pasó la medianoche
                    }
                    if (0..3600).contains(&d) {
                        f.elapsed += d;
                    }
                }
            }
        }
        f.last_ts = Some(ts.to_string());
    }

    pub fn visible(&self) -> Vec<&Fight> {
        let mut v: Vec<&Fight> = self.fights.iter().filter(|f| !f.duplicate && !f.is_empty()).collect();
        v.sort_by_key(|f| f.seq);
        v
    }

    pub fn latest(&self) -> Option<&Fight> {
        self.visible().into_iter().max_by_key(|f| f.activity)
    }

    /// El mismo combate registrado por otro cliente en otro archivo se marca como duplicado.
    pub fn claim_id(&mut self, seq: u64, fight_id: &str) {
        let source = match self.get(seq) {
            Some(f) => f.source,
            None => return,
        };
        let dup = self.fights.iter().any(|f| f.seq != seq && f.fight_id.as_deref() == Some(fight_id) && f.source != source);
        if let Some(f) = self.get_mut(seq) {
            f.fight_id = Some(fight_id.to_string());
            if dup {
                f.duplicate = true;
            }
        }
    }

    /// Tras una rotación del log a mitad de combate, continuar el combate que ya estaba abierto.
    pub fn adopt_open_fight(&self, source: SourceId, names: &[&str]) -> Option<u64> {
        self.fights
            .iter()
            .filter(|f| f.source != source && !f.ended && !f.duplicate && names.iter().any(|n| !n.is_empty() && f.knows(n)))
            .max_by_key(|f| f.activity)
            .map(|f| f.seq)
    }
}
