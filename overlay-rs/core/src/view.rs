//! Lo que la interfaz necesita para dibujar: el combate elegido, la lista de equipos
//! (uno por cliente/cuenta) y la caza. Todo en JSON.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::data::class_color;
use crate::hunt::Hunt;
use crate::model::{Fight, TABS};
use crate::Core;

pub fn fmt_num(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

pub fn fmt_dur(sec: i64) -> String {
    format!("{}:{:02}", sec / 60, sec % 60)
}

/// Mientras el combate que se ve siga vivo, no se salta a otro cliente.
const STICKY_SECS: u64 = 20;

#[derive(Debug, Default, Deserialize)]
pub struct ViewReq {
    /// equipo elegido (clave de `equipos`); None = automático
    #[serde(default)]
    pub equipo: Option<String>,
    /// combate fijado; None = seguir el último
    #[serde(default)]
    pub combate: Option<u64>,
    /// combate que se está viendo ahora (para no saltar entre clientes)
    #[serde(default)]
    pub actual: Option<u64>,
    #[serde(default = "yes")]
    pub solo_aliados: bool,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Serialize)]
pub struct TeamOpt {
    pub key: String,
    pub label: String,
    pub names: Vec<String>,
    /// tiene un combate en curso ahora
    pub live: bool,
}

#[derive(Debug, Serialize)]
pub struct Row {
    pub actor: String,
    pub total: i64,
    pub breed: Option<i32>,
    pub class: Option<&'static str>,
    pub color: Option<&'static str>,
    pub img: Option<String>,
    pub turns: u32,
    pub sources: Vec<(String, i64)>,
}

#[derive(Debug, Serialize)]
pub struct Foe {
    pub name: String,
    pub img: Option<String>,
    pub boss: bool,
    pub received: i64,
    pub dealt: i64,
}

#[derive(Debug, Serialize)]
pub struct FightView {
    pub id: u64,
    pub n: usize,
    pub total: usize,
    pub ended: bool,
    pub elapsed: i64,
    pub fight_id: Option<String>,
    pub clients: u32,
    pub allies: Vec<String>,
    /// filas de cada pestaña, en el orden de TABS
    pub tabs: Vec<Vec<Row>>,
    pub foes: Vec<Foe>,
}

#[derive(Debug, Serialize)]
pub struct View {
    pub version: u64,
    pub teams: Vec<TeamOpt>,
    pub team: Option<String>,
    pub ids: Vec<u64>,
    pub following: bool,
    pub fight: Option<FightView>,
    pub hunt: Option<Hunt>,
    pub reading: String,
    pub clients: usize,
}

fn short_label(names: &[String]) -> String {
    match names.len() {
        0 => "—".into(),
        1 => names[0].clone(),
        n => format!("{} +{}", names[0], n - 1),
    }
}

impl Core {
    /// Equipos para elegir a quién seguir: las cuentas de cuentas.json si existe; si no,
    /// cada grupo distinto de personajes de los últimos combates (uno por cliente).
    pub fn teams(&self) -> Vec<TeamOpt> {
        let visible = self.history.visible();
        let live_names: HashSet<&String> = visible.iter().filter(|f| !f.ended).flat_map(|f| f.allies.iter()).collect();
        if !self.accounts.is_empty() {
            return self
                .accounts
                .iter()
                .map(|(name, chars)| TeamOpt {
                    key: format!("cuenta:{name}"),
                    label: name.clone(),
                    names: chars.clone(),
                    live: chars.iter().any(|c| live_names.contains(c)),
                })
                .collect();
        }
        let mut out: Vec<TeamOpt> = Vec::new();
        for f in visible.iter().rev() {
            if f.allies.is_empty() {
                continue;
            }
            let mut names: Vec<String> = f.allies.iter().cloned().collect();
            let key = {
                let mut k = names.clone();
                k.sort();
                k.join("|")
            };
            if out.iter().any(|t| t.key == key) {
                continue;
            }
            names.sort_by_key(|n| std::cmp::Reverse(f.total(crate::model::DANO, n)));
            out.push(TeamOpt { label: short_label(&names), live: !f.ended, key, names });
            if out.len() >= 6 {
                break;
            }
        }
        out
    }

    fn team_names(&self, key: &str) -> Option<HashSet<String>> {
        if let Some(acc) = key.strip_prefix("cuenta:") {
            return self.accounts.get(acc).map(|v| v.iter().cloned().collect());
        }
        let set: HashSet<String> = key.split('|').filter(|s| !s.is_empty()).map(str::to_string).collect();
        (!set.is_empty()).then_some(set)
    }

    pub fn view(&self, req: &ViewReq) -> View {
        let names = req.equipo.as_deref().and_then(|k| self.team_names(k));
        let fights: Vec<&Fight> = self
            .history
            .visible()
            .into_iter()
            .filter(|f| names.as_ref().is_none_or(|ns| f.allies.iter().any(|a| ns.contains(a))))
            .collect();
        let ids: Vec<u64> = fights.iter().map(|f| f.seq).collect();

        let pinned = req.combate.filter(|c| ids.contains(c));
        let chosen: Option<&Fight> = match pinned {
            Some(c) => fights.iter().copied().find(|f| f.seq == c),
            None => {
                let latest = fights.iter().copied().max_by_key(|f| f.activity);
                let keep = req
                    .actual
                    .and_then(|a| fights.iter().copied().find(|f| f.seq == a))
                    .filter(|f| !f.ended && f.last_seen.is_some_and(|t| t.elapsed().as_secs() <= STICKY_SECS));
                keep.or(latest)
            }
        };

        let fight = chosen.map(|f| self.fight_view(f, &ids, req.solo_aliados));
        let hunt_names: Option<HashSet<String>> = chosen.map(|f| f.allies.iter().cloned().collect()).or(names.clone());
        let hunt = self.hunt_for(hunt_names.as_ref(), chosen.map(|f| f.source));
        let watched = self.watcher.watched();
        View {
            version: self.version,
            teams: self.teams(),
            team: req.equipo.clone().filter(|_| names.is_some()),
            ids,
            following: pinned.is_none(),
            fight,
            hunt,
            reading: if watched.is_empty() { "no encuentro wakfu.log".into() } else { format!("leyendo {}", watched.join(", ")) },
            clients: self.active_clients(120),
        }
    }

    fn fight_view(&self, f: &Fight, ids: &[u64], allies_only: bool) -> FightView {
        let tabs = (0..TABS.len())
            .map(|t| {
                f.rows(t, allies_only)
                    .into_iter()
                    .map(|(actor, total, sources)| {
                        let breed = f.breed.get(actor).copied();
                        let class = f.class_of(actor);
                        let img = match breed {
                            Some(b) => self.images.class_icon(b),
                            None => self.images.monster(actor),
                        };
                        let mut src: Vec<(String, i64)> = sources.iter().map(|(k, e)| (k.clone(), e.value)).collect();
                        src.sort_by(|a, b| b.1.cmp(&a.1));
                        src.truncate(5);
                        Row {
                            actor: actor.to_string(),
                            total,
                            breed,
                            class,
                            color: class.and_then(class_color),
                            img,
                            turns: f.turns.get(actor).copied().unwrap_or(0),
                            sources: src,
                        }
                    })
                    .collect()
            })
            .collect();
        let foes = f
            .monsters()
            .into_iter()
            .take(6)
            .map(|m| Foe {
                img: self.images.monster(&m),
                boss: self.images.is_boss(&m),
                received: f.received(&m),
                dealt: f.dealt(&m),
                name: m,
            })
            .collect();
        FightView {
            id: f.seq,
            n: ids.iter().position(|i| *i == f.seq).map(|p| p + 1).unwrap_or(ids.len()),
            total: ids.len(),
            ended: f.ended,
            elapsed: f.elapsed,
            fight_id: f.fight_id.clone(),
            clients: f.clients,
            allies: f.allies.iter().cloned().collect(),
            tabs,
            foes,
        }
    }
}
