//! Convierte las líneas de wakfu.log en datos de combate.
//!
//! Cómo se atribuye cada número (la misma idea que usan Details Wakfu y Wakfu-Companion,
//! porque el log no dice quién hizo el daño, solo quién lo recibió):
//!
//!   1. "X lanza el hechizo Y."  -> X pasa a ser el lanzador actual, Y el hechizo actual.
//!   2. "T: -N PdV (elemento) (Fuente)" -> si "Fuente" es un hechizo o estado que alguien
//!      aplicó antes (veneno, marca, glifo...), el daño es de quien lo aplicó; si no,
//!      del lanzador actual.
//!   3. "N segundos devueltos para el siguiente turno" -> fin de turno: se olvida el lanzador.
//!   4. Las invocaciones ("X: Invoca un(a) Y") suman al invocador.
//!   5. "-N Armadura" en un objetivo es daño absorbido: cuenta como daño del atacante
//!      y como armadura absorbida (tanqueo) del objetivo.
//!   6. Aliados = personajes con isControlledByAI=false en las líneas "join the fight".
//!
//! Varios clientes: cada archivo tiene su propio Parser, y un mismo archivo puede llevar
//! varios combates a la vez (dos clientes que escriben en el mismo wakfu.log, cada uno en
//! su combate). Cada combate abierto guarda su propio contexto (quién lanzó qué), y cada
//! línea va al combate que conoce los nombres que aparecen en ella.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::{Captures, Regex};

use crate::data::{element_of, is_noise};
use crate::model::{History, SourceId, ARMADURA, CURAS, DANO, TANQUEO, UNATTRIBUTED};

macro_rules! re {
    ($name:ident, $pat:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($pat).unwrap());
    };
}

re!(RE_LOG, r"^\s*[A-Z]+\s+(\d{1,2}:\d{2}:\d{2}),\d+\s+\[[^\]]*\]\s+\([^)]*\)\s+-\s+(.*)$");
re!(RE_CHAT, r"^(\d{1,2}:\d{2}:\d{2}),\d+\s+-\s+(.*)$");
re!(RE_CHANNEL, r"^\[([^\]]+)\]\s?(.*)$");
re!(RE_CREATE, r"^CREATION DU COMBAT");
re!(RE_JOIN, r"fightId=(-?\d+) (.+?) breed : (-?\d+) \[(-?\d+)\] isControlledByAI=(true|false)(?: obstacleId : (-?\d+))?");
re!(RE_END, r"\[FIGHT\] End fight with id (-?\d+)");
re!(
    RE_CAST,
    r"^(.+?) (?:lanza el hechizo|lance le sort|casts the spell|casts|lança o feitiço|lança a magia) (.+?)\.?\s*(\((?:Crítico|Critique|Critical|Critico|Crítica)\))?\s*$"
);
re!(RE_HP, r"^(.+?): ([+-])\s?(\d[\d.,  \u{a0}\u{202f}]*?) (?:PdV|PV|HP)\b(.*)$");
re!(RE_ARMOR, r"^(.+?): ([+-]?)\s?(\d[\d.,  \u{a0}\u{202f}]*?) (?:Armadura|Armure|Armor)\b(.*)$");
re!(RE_SUMMON, r"^(.+?): (?:Invoca un\(a\)|Invoque un\(e\)|Invoque|Summons a|Summons|Invoca um\(a\)) (.+?)\s*$");
re!(RE_STATE, r"(?i)^(.+?): (.+?) \((?:[+-]?\d+ )?(?:niv|nv|lvl|lv)\.?(?: ?\d+)?\)");
re!(RE_TURN_END, r"^\d+ (?:segundos?|secondes?|seconds?) ");
re!(
    RE_FIGHT_OVER,
    r"^(?:Combate terminado|El combate ha terminado|Combat terminé|Le combat est terminé|Fight over|Fight is over|Luta terminada|A luta terminou)"
);
re!(RE_PARENS, r"\(([^()]*)\)");
re!(RE_ROMAN, r"\s+(?:I{1,3}|IV|V|VI{0,3}|IX|X)$");

pub const TANK_HP: &str = "PdV perdidos";
pub const TANK_ARMOR: &str = "Armadura absorbida";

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

fn to_int(s: &str) -> i64 {
    s.chars().filter_map(|c| c.to_digit(10)).fold(0i64, |acc, d| acc.saturating_mul(10).saturating_add(d as i64))
}

fn strip_roman(s: &str) -> String {
    RE_ROMAN.replace(s, "").into_owned()
}

/// (elemento, fuente) de lo que va entre paréntesis después de "PdV" o "Armadura".
fn split_tags(rest: &str) -> (Option<&'static str>, Option<String>) {
    let parens: Vec<&str> = RE_PARENS.captures_iter(rest).filter_map(|c| c.get(1)).map(|m| m.as_str()).collect();
    let element = parens.first().and_then(|p| element_of(p));
    let sources = if element.is_some() { &parens[1..] } else { &parens[..] };
    let src = sources.iter().find(|p| !is_noise(p)).map(|p| p.trim().to_string());
    (element, src)
}

#[derive(Debug)]
enum Line {
    Over,
    TurnEnd,
    Cast { who: String, spell: String, crit: bool },
    Hp { target: String, sign: char, value: i64, element: Option<&'static str>, src: Option<String> },
    Armor { target: String, minus: bool, value: i64, src: Option<String> },
    Summon { who: String, what: String },
    State { target: String, state: String },
    Other,
}

fn classify(body: &str) -> Line {
    if RE_FIGHT_OVER.is_match(body) {
        return Line::Over;
    }
    if RE_TURN_END.is_match(body) {
        return Line::TurnEnd;
    }
    let g = |c: &Captures, i: usize| c.get(i).map(|m| m.as_str()).unwrap_or("").to_string();
    if let Some(c) = RE_CAST.captures(body) {
        return Line::Cast { who: g(&c, 1).trim().to_string(), spell: g(&c, 2).trim().to_string(), crit: c.get(3).is_some() };
    }
    if let Some(c) = RE_HP.captures(body) {
        let (element, src) = split_tags(c.get(4).map(|m| m.as_str()).unwrap_or(""));
        return Line::Hp {
            target: g(&c, 1).trim().to_string(),
            sign: if &c[2] == "-" { '-' } else { '+' },
            value: to_int(&c[3]),
            element,
            src,
        };
    }
    if let Some(c) = RE_ARMOR.captures(body) {
        let (_, src) = split_tags(c.get(4).map(|m| m.as_str()).unwrap_or(""));
        return Line::Armor { target: g(&c, 1).trim().to_string(), minus: &c[2] == "-", value: to_int(&c[3]), src };
    }
    if let Some(c) = RE_SUMMON.captures(body) {
        return Line::Summon { who: g(&c, 1).trim().to_string(), what: g(&c, 2).trim().to_string() };
    }
    if let Some(c) = RE_STATE.captures(body) {
        return Line::State { target: g(&c, 1).trim().to_string(), state: g(&c, 2).trim().to_string() };
    }
    Line::Other
}

#[derive(Debug)]
struct PendingArmor {
    target: String,
    dmg: Option<(String, String)>,
    value: i64,
}

/// Lo que hace falta recordar de un combate para atribuir cada línea.
#[derive(Debug, Default)]
struct Ctx {
    caster: Option<String>,
    spell: Option<String>,
    crit: bool,
    turn_actor: Option<String>,
    label_owner: HashMap<String, String>,
    join_count: HashMap<(String, String), u32>,
    dup: HashMap<String, u32>,
    pending_armor: Option<PendingArmor>,
}

impl Ctx {
    /// El crítico del lanzamiento solo vale para golpes de ese mismo hechizo.
    fn crit_for(&self, src: Option<&str>) -> bool {
        self.crit && src.is_none_or(|s| Some(strip_roman(s).as_str()) == self.spell.as_deref())
    }

    fn resolve(&self, src: Option<&str>) -> String {
        if let Some(s) = src {
            if let Some(who) = self.label_owner.get(s).or_else(|| self.label_owner.get(&strip_roman(s))) {
                return who.clone();
            }
        }
        self.caster.clone().unwrap_or_else(|| UNATTRIBUTED.to_string())
    }
}

/// Lee las líneas de UN archivo de log (un cliente, o dos si comparten archivo).
#[derive(Debug)]
pub struct Parser {
    pub source: SourceId,
    open: Vec<u64>,
    ctx: HashMap<u64, Ctx>,
    /// contexto cuando todavía no hay combate (log empezado a mitad de combate)
    orphan: Ctx,
    last: Option<u64>,
    seen_creation: bool,
}

impl Parser {
    pub fn new(source: SourceId) -> Self {
        Parser { source, open: Vec::new(), ctx: HashMap::new(), orphan: Ctx::default(), last: None, seen_creation: false }
    }

    /// Combates que este archivo tiene abiertos ahora mismo.
    pub fn open_fights(&self) -> &[u64] {
        &self.open
    }

    fn prune(&mut self, h: &History) {
        self.open.retain(|s| h.is_open(*s));
        let open = &self.open;
        self.ctx.retain(|s, _| open.contains(s));
        if self.last.is_some_and(|l| !open.contains(&l)) {
            self.last = None;
        }
    }

    fn ctx_mut(&mut self, seq: Option<u64>) -> &mut Ctx {
        match seq {
            Some(s) => self.ctx.entry(s).or_default(),
            None => &mut self.orphan,
        }
    }

    pub fn feed(&mut self, h: &mut History, line: &str) {
        let Some((ts, msg)) = split_line(line) else { return };
        self.prune(h);

        if RE_CREATE.is_match(msg) {
            // un combate empezado antes de que existiera el log (sin id) termina cuando se crea otro
            for s in self.open.clone() {
                if let Some(f) = h.get_mut(s) {
                    if f.fight_id.is_none() {
                        f.ended = true;
                    }
                }
            }
            self.seen_creation = true;
            return;
        }

        if let Some(c) = RE_JOIN.captures(msg) {
            self.join(h, &c);
            return;
        }

        if let Some(c) = RE_END.captures(msg) {
            let fid = &c[1];
            let mut hit = false;
            for s in &self.open {
                if let Some(f) = h.get_mut(*s) {
                    if f.fight_id.as_deref() == Some(fid) {
                        f.ended = true;
                        hit = true;
                    }
                }
            }
            if !hit {
                for s in &self.open {
                    if let Some(f) = h.get_mut(*s) {
                        if f.fight_id.is_none() {
                            f.ended = true;
                        }
                    }
                }
            }
            return;
        }

        let Some((channel, body)) = split_channel(msg) else { return };
        let low = channel.to_lowercase();
        if !low.contains("combat") && !low.contains("fight") && !low.contains("luta") {
            return;
        }

        let line = classify(body);
        if matches!(line, Line::Other) {
            return;
        }
        let route = self.route(h, &line);
        if let Some(seq) = route {
            let clients = h.get(seq).map(|f| f.clients).unwrap_or(1);
            if clients > 1 {
                let key = format!("{channel}|{body}");
                let ctx = self.ctx_mut(Some(seq));
                let n = ctx.dup.entry(key).or_insert(0);
                *n += 1;
                if (*n - 1) % clients != 0 {
                    return; // copia de la misma línea escrita por otro cliente
                }
            }
        }
        self.combat(h, ts, line, route);
    }

    /// A qué combate abierto de este archivo va una línea.
    fn route(&self, h: &History, line: &Line) -> Option<u64> {
        match self.open.len() {
            0 => return None,
            1 => return Some(self.open[0]),
            _ => {}
        }
        let (name, src): (Option<&str>, Option<&str>) = match line {
            Line::Cast { who, .. } => (Some(who), None),
            Line::Hp { target, src, .. } => (Some(target), src.as_deref()),
            Line::Armor { target, src, .. } => (Some(target), src.as_deref()),
            Line::Summon { who, .. } => (Some(who), None),
            Line::State { target, .. } => (Some(target), None),
            _ => (None, None),
        };
        let matches: Vec<u64> = self
            .open
            .iter()
            .copied()
            .filter(|s| {
                let by_name = name.is_some_and(|n| h.get(*s).is_some_and(|f| f.knows(n)));
                let by_src = src.is_some_and(|l| self.ctx.get(s).is_some_and(|c| c.label_owner.contains_key(l)));
                by_name || by_src
            })
            .collect();
        let pool = if matches.is_empty() { &self.open } else { &matches };
        if pool.len() == 1 {
            return Some(pool[0]);
        }
        if let Some(l) = self.last {
            if pool.contains(&l) {
                return Some(l);
            }
        }
        pool.iter().copied().max_by_key(|s| h.get(*s).map(|f| f.activity).unwrap_or(0))
    }

    /// Sin combate abierto: continuar uno de otro archivo (rotación) o empezar uno sin id.
    fn activate(&mut self, h: &mut History, names: &[&str]) -> Option<u64> {
        if self.seen_creation {
            return None; // combate terminado: esperar al siguiente "CREATION DU COMBAT"
        }
        if let Some(seq) = h.adopt_open_fight(self.source, names) {
            self.open.push(seq);
            let ctx = std::mem::take(&mut self.orphan);
            self.ctx.insert(seq, ctx);
            return Some(seq);
        }
        let seq = h.new_fight(self.source, None);
        self.open.push(seq);
        self.orphan = Ctx::default();
        self.ctx.insert(seq, Ctx::default());
        Some(seq)
    }

    fn join(&mut self, h: &mut History, c: &Captures) {
        let fid = c[1].to_string();
        let name = c[2].to_string();
        let breed: i32 = c[3].parse().unwrap_or(-1);
        let eid = c[4].to_string();
        let ai = &c[5] == "true";
        let obstacle = c.get(6).map(|m| m.as_str().to_string());

        let found = self.open.iter().copied().find(|s| h.get(*s).is_some_and(|f| f.fight_id.as_deref() == Some(&fid)));
        // un combate empezado antes del log (sin id) recibe su id con la primera línea "join"
        // que llega sin "CREATION DU COMBAT" de por medio (alguien que entra a mitad de combate)
        let unnamed = self.open.iter().copied().find(|s| h.get(*s).is_some_and(|f| f.fight_id.is_none()));
        let seq = match found.or(unnamed) {
            Some(s) => {
                if found.is_none() {
                    h.claim_id(s, &fid);
                }
                s
            }
            None => {
                let s = h.new_fight(self.source, None);
                h.claim_id(s, &fid);
                self.open.push(s);
                self.ctx.insert(s, Ctx::default());
                s
            }
        };
        self.last = Some(seq);
        let ctx = self.ctx.entry(seq).or_default();
        let n = ctx.join_count.entry((fid.clone(), eid)).or_insert(0);
        *n += 1;
        let n = *n;
        let Some(f) = h.get_mut(seq) else { return };
        f.clients = f.clients.max(n);
        if ai {
            if !f.allies.contains(&name) {
                f.ai.insert(name.clone());
                if obstacle.as_deref().is_some_and(|o| o != "-1") {
                    f.obstacles.insert(name); // balizas y otros objetos del mapa: no son monstruos
                }
            }
        } else {
            f.allies.insert(name.clone());
            f.ai.shift_remove(&name);
            f.breed.insert(name.clone(), breed);
            // un personaje no puede estar en dos combates: el anterior de este archivo terminó
            for other in self.open.clone() {
                if other == seq {
                    continue;
                }
                if let Some(g) = h.get_mut(other) {
                    if g.allies.contains(&name) {
                        g.ended = true;
                    }
                }
            }
        }
    }

    fn combat(&mut self, h: &mut History, ts: &str, line: Line, route: Option<u64>) {
        match line {
            Line::Over => {
                if self.open.len() == 1 {
                    if let Some(f) = route.and_then(|s| h.get_mut(s)) {
                        f.ended = true;
                    }
                }
            }
            Line::TurnEnd => {
                let ctx = self.ctx_mut(route);
                ctx.caster = None;
                ctx.spell = None;
                ctx.turn_actor = None;
                ctx.crit = false;
            }
            Line::Cast { who, spell, crit } => {
                let Some(seq) = route.or_else(|| self.activate(h, &[&who])) else { return };
                self.last = Some(seq);
                h.touch(seq, Some(ts));
                let ctx = self.ctx.entry(seq).or_default();
                ctx.caster = Some(who.clone());
                ctx.spell = Some(spell.clone());
                ctx.crit = crit;
                ctx.label_owner.insert(spell, who.clone());
                // un turno nuevo empieza cuando lanza alguien distinto al anterior
                let Some(f) = h.get_mut(seq) else { return };
                let owner = f.owner_of(&who).to_string();
                if ctx.turn_actor.as_deref() != Some(owner.as_str()) {
                    *f.turns.entry(owner.clone()).or_insert(0) += 1;
                    ctx.turn_actor = Some(owner);
                }
            }
            Line::Hp { target, sign, value, element, src } => self.hp(h, ts, route, &target, sign, value, element, src),
            Line::Armor { target, minus, value, src } => self.armor(h, ts, route, &target, minus, value, src),
            Line::Summon { who, what } => {
                let Some(seq) = route.or_else(|| self.activate(h, &[&who])) else { return };
                self.last = Some(seq);
                if let Some(f) = h.get_mut(seq) {
                    f.summons.insert(what, who);
                }
            }
            Line::State { state, .. } => {
                let ctx = self.ctx_mut(route);
                if let Some(c) = ctx.caster.clone() {
                    ctx.label_owner.insert(state, c);
                }
            }
            Line::Other => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn hp(
        &mut self,
        h: &mut History,
        ts: &str,
        route: Option<u64>,
        target: &str,
        sign: char,
        value: i64,
        element: Option<&'static str>,
        src: Option<String>,
    ) {
        // la línea "-0 PdV (elemento)" que sigue a un golpe en armadura da su elemento
        let pa = self.ctx_mut(route).pending_armor.take();
        if let (Some(pa), Some(seq), Some(el)) = (pa, route, element) {
            if pa.target == target {
                if let Some(f) = h.get_mut(seq) {
                    if let Some((owner, label)) = &pa.dmg {
                        if let Some(e) = f.stats[DANO].get_mut(owner).and_then(|s| s.get_mut(label)) {
                            *e.elements.entry(el.to_string()).or_insert(0) += pa.value;
                        }
                    }
                    if let Some(e) = f.stats[TANQUEO].get_mut(target).and_then(|s| s.get_mut(TANK_ARMOR)) {
                        *e.elements.entry(el.to_string()).or_insert(0) += pa.value;
                    }
                }
            }
        }

        if value <= 0 {
            return;
        }
        let caster = self.ctx_mut(route).resolve(src.as_deref());
        let Some(seq) = route.or_else(|| self.activate(h, &[target, &caster])) else { return };
        self.last = Some(seq);
        h.touch(seq, Some(ts));
        let ctx = self.ctx.entry(seq).or_default();
        let crit = ctx.crit_for(src.as_deref());
        let Some(f) = h.get_mut(seq) else { return };
        let owner = f.owner_of(&caster).to_string();
        let mut label = src.clone().or_else(|| ctx.spell.clone()).unwrap_or_else(|| "—".to_string());
        if caster != owner {
            label = format!("{label} ({caster})");
        }
        if sign == '-' {
            f.add(TANQUEO, target, TANK_HP, value, element, false);
            if owner != target && !f.same_team(&owner, target) {
                f.add(DANO, &owner, &label, value, element, crit);
            }
        } else {
            // un aliado no "cura" a un enemigo: es una mecánica propia del objetivo
            let (mut who, mut lab) = (owner, label);
            if let (Some(a), Some(b)) = (f.team(&who), f.team(target)) {
                if a != b {
                    who = target.to_string();
                    lab = "Mecánica / pasivo".to_string();
                }
            }
            f.add(CURAS, &who, &lab, value, element, crit);
        }
    }

    fn armor(&mut self, h: &mut History, ts: &str, route: Option<u64>, target: &str, minus: bool, value: i64, src: Option<String>) {
        if value <= 0 {
            return;
        }
        if minus {
            let caster = self.ctx_mut(route).resolve(src.as_deref());
            let Some(seq) = route.or_else(|| self.activate(h, &[target, &caster])) else { return };
            self.last = Some(seq);
            h.touch(seq, Some(ts));
            let ctx = self.ctx.entry(seq).or_default();
            let crit = ctx.crit_for(src.as_deref());
            let Some(f) = h.get_mut(seq) else { return };
            let owner = f.owner_of(&caster).to_string();
            let mut label = src.clone().or_else(|| ctx.spell.clone()).unwrap_or_else(|| "—".to_string());
            if caster != owner {
                label = format!("{label} ({caster})");
            }
            f.add(TANQUEO, target, TANK_ARMOR, value, None, false);
            let mut dmg = None;
            if owner != target && !f.same_team(&owner, target) {
                f.add(DANO, &owner, &label, value, None, crit);
                dmg = Some((owner, label));
            }
            ctx.pending_armor = Some(PendingArmor { target: target.to_string(), dmg, value });
        } else {
            let ctx = self.ctx_mut(route);
            let caster = src
                .as_deref()
                .and_then(|s| ctx.label_owner.get(s).cloned())
                .or_else(|| ctx.caster.clone())
                .unwrap_or_else(|| target.to_string());
            let Some(seq) = route.or_else(|| self.activate(h, &[target, &caster])) else { return };
            self.last = Some(seq);
            h.touch(seq, Some(ts));
            let spell = self.ctx.get(&seq).and_then(|c| c.spell.clone());
            let Some(f) = h.get_mut(seq) else { return };
            let owner = f.owner_of(&caster).to_string();
            let label = src.or(spell).unwrap_or_else(|| "—".to_string());
            f.add(ARMADURA, &owner, &label, value, None, false);
        }
    }
}
