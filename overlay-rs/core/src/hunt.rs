//! Caza Modulox en curso, por cliente.
//!
//! Los dos clientes escriben en el mismo wakfu_chat.log sin decir de quién es cada línea,
//! así que la caza NO se lee del chat: cada wakfu.log trae también los mensajes de juego de
//! su cliente ("La misión Caza de los jefes, 96 a 110 ha comenzado", "Has recogido 4x Ficha
//! frágil"). Se lleva un estado por archivo y se asocia a los personajes de ese archivo.

use std::sync::LazyLock;

use chrono::{DateTime, Duration, Local, NaiveTime, TimeZone};
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::parser::{split_channel, split_line};

static RE_QUEST_START: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:La misión|La quête|The quest|A missão) (.+?) (?:ha comenzado|a commencé|has started|começou)\.?$").unwrap()
});
static RE_LOOT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:Has recogido|Vous avez ramassé|You have picked up|Você coletou) (\d+)x (.+?)\s*\.?$").unwrap());
static RE_HUNT_RANGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:Caza de los jefes|Chasse aux boss|Boss Hunt)[ ,:]+(\d+) (?:a|à|to) (\d+)$").unwrap());
static RE_HUNT_BOSS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(?:Caza del jefe|Chasse au boss|Boss Hunt) ?: (.+)$").unwrap());
static RE_TOKENS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:Ficha|Jeton|Token) ").unwrap());

const INFO_CHANNELS: [&str; 4] = ["Información (juego)", "Information (jeu)", "Information (game)", "Informação (jogo)"];
/// una caza Modulox es del día: se mira lo de las últimas 18 h
pub const HUNT_WINDOW_SECS: i64 = 18 * 3600;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hunt {
    pub min: Option<u32>,
    pub max: Option<u32>,
    pub boss: Option<String>,
    pub tokens: u64,
    /// hora (epoch) del último mensaje de esta caza
    pub at: i64,
}

impl Hunt {
    pub fn fresh(&self, now: i64) -> bool {
        now - self.at <= HUNT_WINDOW_SECS
    }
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

/// La caza de un cliente, a partir de su wakfu.log.
#[derive(Debug, Default)]
pub struct HuntTracker {
    pub hunt: Option<Hunt>,
}

impl HuntTracker {
    /// Devuelve true si la caza cambió.
    pub fn feed(&mut self, line: &str, reference: DateTime<Local>, now: DateTime<Local>) -> bool {
        let Some((ts, msg)) = split_line(line) else { return false };
        let Some((channel, text)) = split_channel(msg) else { return false };
        if !INFO_CHANNELS.iter().any(|c| channel.starts_with(c)) {
            return false;
        }
        let Some(when) = date_line(ts, reference) else { return false };
        if (now - when).num_seconds() > HUNT_WINDOW_SECS {
            return false;
        }
        let at = when.timestamp();
        if let Some(m) = RE_QUEST_START.captures(text) {
            let name = &m[1];
            if let Some(r) = RE_HUNT_RANGE.captures(name) {
                let band = (r[1].parse().ok(), r[2].parse().ok());
                let same = self.hunt.as_ref().is_some_and(|h| (h.min, h.max) == band && h.min.is_some());
                if same {
                    if let Some(h) = self.hunt.as_mut() {
                        h.at = at;
                    }
                } else {
                    self.hunt = Some(Hunt { min: band.0, max: band.1, boss: None, tokens: 0, at });
                }
                return true;
            }
            if let Some(b) = RE_HUNT_BOSS.captures(name) {
                let boss = b[1].trim().to_string();
                match self.hunt.as_mut() {
                    Some(h) => {
                        h.boss = Some(boss);
                        h.at = at;
                    }
                    None => self.hunt = Some(Hunt { min: None, max: None, boss: Some(boss), tokens: 0, at }),
                }
                return true;
            }
            return false;
        }
        if let Some(m) = RE_LOOT.captures(text) {
            if RE_TOKENS.is_match(m[2].trim()) {
                if let Some(h) = self.hunt.as_mut().filter(|h| h.min.is_some()) {
                    h.tokens += m[1].parse::<u64>().unwrap_or(0);
                    h.at = at;
                    return true;
                }
            }
        }
        false
    }
}

/// Caza guardada en la carpeta del overlay, para no perderla cuando el log rota.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedHunt {
    pub allies: Vec<String>,
    #[serde(flatten)]
    pub hunt: Hunt,
}
