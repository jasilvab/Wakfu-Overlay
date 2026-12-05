//! Los hechos que el juego deja escritos en sus logs (port de `wakfu_overlay/pasadas.py`).
//!
//! - `wakfu.log`: cada combate con su fightId, hora de inicio y fin, los personajes
//!   (`isControlledByAI=false`) y los monstruos (`isControlledByAI=true`, sin obstáculo).
//! - `wakfu_chat.log` (canal «Información (juego)»): misiones empezadas y completadas, botín que
//!   importa al terminar cada combate (lágrimas de Ogrest, fichas, cofres), entregas («Has perdido
//!   22x Lágrima de Ogrest») y subidas de nivel.
//!
//! Lo que NO está en los logs: la fecha (solo la hora), la estasis, si fue modulado y de qué
//! personaje es cada mensaje de botín o de misión (con héroes se repite una vez por personaje).

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::OnceLock;

use chrono::{NaiveDate, NaiveDateTime};
use regex::Regex;

use crate::lectura::{archivos, lineas_con_fecha};

/// Segundos alrededor del fin de un combate en que cae su botín.
const BOTIN_ANTES: i64 = 5;
const BOTIN_DESPUES: i64 = 25;
/// Segundos: el mismo mensaje repetido es de varios personajes a la vez.
const MISMO_MENSAJE: i64 = 3;

const CANALES_INFO: [&str; 4] = ["Información (juego)", "Information (jeu)", "Information (game)", "Informação (jogo)"];
const LAGRIMAS: [&str; 3] = ["Lágrima de Ogrest", "Larme d'Ogrest", "Ogrest's Tear"];

struct Patrones {
    log: Regex,
    chat: Regex,
    union: Regex,
    fin: Regex,
    cuerpo: Regex,
    mision_empieza: Regex,
    mision_hecha: Regex,
    botin: Regex,
    perdido: Regex,
    nivel: Regex,
    caza_franja: Regex,
    caza_jefe: Regex,
    fichas: Regex,
    cofre: Regex,
}

fn re(p: &str) -> Regex {
    Regex::new(p).unwrap_or_else(|e| panic!("patrón inválido {p}: {e}"))
}

fn patrones() -> &'static Patrones {
    static P: OnceLock<Patrones> = OnceLock::new();
    P.get_or_init(|| Patrones {
        log: re(r"^\s*[A-Z]+\s+(\d{1,2}):(\d{2}):(\d{2}),\d+\s+\[[^\]]*\]\s+\([^)]*\)\s+-\s+(.*)$"),
        chat: re(r"^(\d{1,2}):(\d{2}):(\d{2}),\d+\s+-\s+(.*)$"),
        union: re(r"fightId=(-?\d+) (.+?) breed : (-?\d+) \[(-?\d+)\] isControlledByAI=(true|false) obstacleId : (-?\d+)"),
        fin: re(r"\[FIGHT\] End fight with id (-?\d+)"),
        cuerpo: re(r"^\[([^\]]+)\]\s?(.*)$"),
        mision_empieza: re(r"^(?:La misión|La quête|The quest|A missão) (.+?) (?:ha comenzado|a commencé|has started|começou)\.?$"),
        mision_hecha: re(
            r"^(?:Has completado con éxito la misión|Vous avez terminé avec succès la quête|You have successfully completed the quest) (.+?)\.?$",
        ),
        botin: re(r"^(?:Has recogido|Vous avez ramassé|You have picked up|Você coletou) (\d+)x (.+?)\s*\.?$"),
        perdido: re(r"^(?:Has perdido|Vous avez perdu|You have lost|Você perdeu) (\d+)x (.+?)\s*\.?$"),
        nivel: re(r"^(.+?) (?:ha ganado un nivel|a gagné un niveau|has gained a level), \((?:total|total ?): (\d+)\)"),
        caza_franja: re(r"(?i)^(?:Caza de los jefes|Chasse aux boss|Boss Hunt)[ ,:]+(\d+) (?:a|à|to) (\d+)$"),
        caza_jefe: re(r"(?i)^(?:Caza del jefe|Chasse au boss|Boss Hunt) ?: (.+)$"),
        fichas: re(r"^(?:Ficha|Jeton|Token) "),
        cofre: re(r"^(?:Cofre de|Coffre d|Chest of) "),
    })
}

/// Un combate leído de `wakfu.log`.
#[derive(Clone, Debug, PartialEq)]
pub struct CombateLeido {
    pub id: String,
    pub inicio: NaiveDateTime,
    pub fin: NaiveDateTime,
    /// nombre y breed, en el orden en que entran
    pub aliados: Vec<(String, i32)>,
    pub monstruos: Vec<String>,
    /// botín que importa: objeto → cantidad
    pub botin: BTreeMap<String, u32>,
    pub caza: Option<Caza>,
}

/// Caza Modulox activa en un combate.
#[derive(Clone, Debug, PartialEq)]
pub struct Caza {
    pub min: Option<u32>,
    pub max: Option<u32>,
    pub jefe: Option<String>,
    pub en_combate: bool,
}

/// Una misión empezada o completada (los repetidos en pocos segundos, juntos).
#[derive(Clone, Debug, PartialEq)]
pub struct EventoMision {
    pub cuando: NaiveDateTime,
    pub hecha: bool,
    pub nombre: String,
    /// cuántos personajes (mensajes repetidos)
    pub veces: u32,
}

/// Una entrega («Has perdido 22x Lágrima de Ogrest»), con la cantidad de cada personaje.
#[derive(Clone, Debug, PartialEq)]
pub struct Entrega {
    pub cuando: NaiveDateTime,
    pub objeto: String,
    pub cada_uno: Vec<u32>,
}

/// Una subida de nivel.
#[derive(Clone, Debug, PartialEq)]
pub struct Nivel {
    pub cuando: NaiveDateTime,
    pub nombre: String,
    pub nivel: u32,
}

/// Todo lo que interesa de los logs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hechos {
    /// combates con aliados, por hora de inicio
    pub combates: Vec<CombateLeido>,
    pub misiones: Vec<EventoMision>,
    pub entregas: Vec<Entrega>,
    pub niveles: Vec<Nivel>,
}

/// Lee los logs de `dir` (solo lectura) y saca los hechos desde el día `desde` (incluido).
pub fn leer_hechos(dir: &Path, desde: Option<NaiveDate>) -> Hechos {
    let p = patrones();
    let mut log = Vec::new();
    for (ruta, modificado) in archivos(dir, "wakfu.log") {
        log.extend(lineas_con_fecha(&ruta, modificado, &p.log));
    }
    let mut chat = Vec::new();
    for (ruta, modificado) in archivos(dir, "wakfu_chat.log") {
        chat.extend(lineas_con_fecha(&ruta, modificado, &p.chat));
    }
    hechos_de_lineas(&log, &chat, desde)
}

/// Saca los hechos de líneas ya fechadas: `log` de `wakfu.log` (archivo a archivo, del más
/// antiguo al más reciente) y `chat` de `wakfu_chat.log` (cuerpos con el canal `[…]` delante).
pub fn hechos_de_lineas(log: &[(NaiveDateTime, String)], chat: &[(NaiveDateTime, String)], desde: Option<NaiveDate>) -> Hechos {
    let p = patrones();
    let mut combates = leer_combates(log);
    let mut info: Vec<(NaiveDateTime, String)> = chat
        .iter()
        .filter_map(|(cuando, cuerpo)| {
            let c = p.cuerpo.captures(cuerpo)?;
            let canal = c.get(1)?.as_str();
            CANALES_INFO
                .iter()
                .any(|x| canal.starts_with(x))
                .then(|| (*cuando, c.get(2).map(|m| m.as_str().trim().to_string()).unwrap_or_default()))
        })
        .collect();
    info.sort_by_key(|(c, _)| *c);
    if let Some(d) = desde {
        combates.retain(|c| c.inicio.date() >= d);
        info.retain(|(c, _)| c.date() >= d);
    }

    let mut misiones = Vec::new();
    let mut entregas_sueltas = Vec::new();
    let mut niveles = Vec::new();
    let mut botin = Vec::new();
    for (cuando, texto) in &info {
        if let Some(c) = p.mision_empieza.captures(texto) {
            misiones.push(EventoMision { cuando: *cuando, hecha: false, nombre: c[1].to_string(), veces: 1 });
        } else if let Some(c) = p.mision_hecha.captures(texto) {
            misiones.push(EventoMision { cuando: *cuando, hecha: true, nombre: c[1].to_string(), veces: 1 });
        } else if let Some(c) = p.botin.captures(texto) {
            let objeto = c[2].trim().to_string();
            if es_lagrima(&objeto) || p.fichas.is_match(&objeto) || p.cofre.is_match(&objeto) {
                botin.push((*cuando, objeto, c[1].parse::<u32>().unwrap_or(0)));
            }
        } else if let Some(c) = p.perdido.captures(texto) {
            let objeto = c[2].trim().to_string();
            if es_lagrima(&objeto) || p.fichas.is_match(&objeto) {
                entregas_sueltas.push(Entrega { cuando: *cuando, objeto, cada_uno: vec![c[1].parse::<u32>().unwrap_or(0)] });
            }
        } else if let Some(c) = p.nivel.captures(texto) {
            niveles.push(Nivel { cuando: *cuando, nombre: c[1].trim().to_string(), nivel: c[2].parse().unwrap_or(0) });
        }
    }

    // el mismo mensaje repetido en pocos segundos es de varios personajes
    let mut juntas: Vec<EventoMision> = Vec::new();
    for m in misiones {
        let igual = juntas
            .iter_mut()
            .rev()
            .find(|o| o.hecha == m.hecha && o.nombre == m.nombre && (m.cuando - o.cuando).num_seconds() <= MISMO_MENSAJE);
        match igual {
            Some(o) => o.veces += 1,
            None => juntas.push(m),
        }
    }
    let mut entregas: Vec<Entrega> = Vec::new();
    for e in entregas_sueltas {
        let igual = entregas.iter_mut().rev().find(|o| o.objeto == e.objeto && (e.cuando - o.cuando).num_seconds() <= MISMO_MENSAJE);
        match igual {
            Some(o) => o.cada_uno.extend(e.cada_uno),
            None => entregas.push(e),
        }
    }

    // el botín cae justo al terminar el combate: va al combate que acaba más cerca
    for (cuando, objeto, cantidad) in botin {
        let mejor = combates
            .iter_mut()
            .filter(|c| (-BOTIN_ANTES..=BOTIN_DESPUES).contains(&(cuando - c.fin).num_seconds()))
            .min_by_key(|c| (cuando - c.fin).num_seconds().abs());
        if let Some(c) = mejor {
            *c.botin.entry(objeto).or_insert(0) += cantidad;
        }
    }

    // caza Modulox activa en cada combate: la última franja y el último jefe empezados ese día
    for c in &mut combates {
        let hoy: Vec<&EventoMision> =
            juntas.iter().filter(|m| !m.hecha && m.cuando <= c.inicio && m.cuando.date() == c.inicio.date()).collect();
        let franja = hoy.iter().rev().find_map(|m| p.caza_franja.captures(&m.nombre));
        let jefe = hoy.iter().rev().find_map(|m| p.caza_jefe.captures(&m.nombre)).map(|x| x[1].trim().to_string());
        if franja.is_some() || jefe.is_some() {
            let en_combate = jefe.as_ref().is_some_and(|j| c.monstruos.contains(j));
            c.caza = Some(Caza {
                min: franja.as_ref().and_then(|f| f[1].parse().ok()),
                max: franja.as_ref().and_then(|f| f[2].parse().ok()),
                jefe,
                en_combate,
            });
        }
    }

    Hechos { combates, misiones: juntas, entregas, niveles }
}

fn es_lagrima(objeto: &str) -> bool {
    LAGRIMAS.contains(&objeto)
}

fn leer_combates(log: &[(NaiveDateTime, String)]) -> Vec<CombateLeido> {
    let p = patrones();
    let mut por_id: HashMap<String, CombateLeido> = HashMap::new();
    let mut con_fin: HashMap<String, bool> = HashMap::new();
    for (cuando, cuerpo) in log {
        if let Some(c) = p.union.captures(cuerpo) {
            let id = c[1].to_string();
            let nombre = c[2].to_string();
            let breed: i32 = c[3].parse().unwrap_or(-1);
            let f = por_id.entry(id.clone()).or_insert_with(|| CombateLeido {
                id,
                inicio: *cuando,
                fin: *cuando,
                aliados: Vec::new(),
                monstruos: Vec::new(),
                botin: BTreeMap::new(),
                caza: None,
            });
            f.inicio = f.inicio.min(*cuando);
            if &c[5] == "false" {
                match f.aliados.iter_mut().find(|(n, _)| *n == nombre) {
                    Some(a) => a.1 = breed,
                    None => f.aliados.push((nombre, breed)),
                }
            } else if &c[6] == "-1" && !f.monstruos.contains(&nombre) {
                f.monstruos.push(nombre);
            }
            continue;
        }
        if let Some(c) = p.fin.captures(cuerpo) {
            if let Some(f) = por_id.get_mut(&c[1]) {
                let ya = con_fin.insert(f.id.clone(), true).is_some();
                f.fin = if ya { f.fin.max(*cuando) } else { *cuando };
            }
        }
    }
    let mut out: Vec<CombateLeido> = por_id
        .into_values()
        .filter(|f| !f.aliados.is_empty())
        .map(|mut f| {
            if !con_fin.contains_key(&f.id) {
                f.fin = f.inicio;
            }
            f
        })
        .collect();
    out.sort_by(|a, b| a.inicio.cmp(&b.inicio).then_with(|| a.id.cmp(&b.id)));
    out
}

/// ¿La franja `(min, max)` de una caza? Posición en `FRANJAS_MODULOX`.
pub(crate) fn franja_de_rango(min: Option<u32>, max: Option<u32>) -> Option<usize> {
    use wakfu_modelo::almacen::FRANJAS_MODULOX;
    let v = max.or(min)?;
    FRANJAS_MODULOX.iter().position(|&(a, b)| v >= a && v <= b)
}
