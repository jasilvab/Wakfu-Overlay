//! Caza Modulox en curso, por cliente.
//!
//! Los dos clientes escriben en el mismo wakfu_chat.log sin decir de quién es cada línea,
//! así que la caza NO se lee del chat: cada wakfu.log trae también los mensajes de juego de
//! su cliente ("La misión Caza de los jefes, 96 a 110 ha comenzado", "Has recogido 4x Ficha
//! frágil"). Se lleva un estado por archivo y se asocia a los personajes de ese archivo.

use std::sync::LazyLock;

use chrono::{DateTime, Local};
use regex::Regex;
use serde::{Deserialize, Serialize};

pub use wakfu_logs::date_line;
use wakfu_logs::{es_canal_info, split_channel, split_line};
pub use wakfu_modelo::combate::{Hunt, HUNT_WINDOW_SECS};

static RE_QUEST_START: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:La misión|La quête|The quest|A missão) (.+?) (?:ha comenzado|a commencé|has started|começou)\.?$").expect("RE_QUEST_START")
});
static RE_LOOT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:Has recogido|Vous avez ramassé|You have picked up|Você coletou) (\d+)x (.+?)\s*\.?$").expect("RE_LOOT")
});
static RE_HUNT_RANGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:Caza de los jefes|Chasse aux boss|Boss Hunt)[ ,:]+(\d+) (?:a|à|to) (\d+)$").expect("RE_HUNT_RANGE")
});
static RE_HUNT_BOSS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:Caza del jefe|Chasse au boss|Boss Hunt) ?: (.+)$").expect("RE_HUNT_BOSS"));
static RE_TOKENS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:Ficha|Jeton|Token) ").expect("RE_TOKENS"));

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
        if !es_canal_info(channel) {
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
