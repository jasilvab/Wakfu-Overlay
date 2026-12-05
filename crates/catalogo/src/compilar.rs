//! Compila los datos públicos del juego en el catálogo compacto ([`ArchivoCatalogo`]).
//!
//! Entradas (de `https://wakfu.cdn.ankama.com/gamedata/<versión>/`): `items.json`, `actions.json`,
//! `equipmentItemTypes.json`, `itemTypes.json`, `states.json` y `recipeCategories.json`.
//!
//! Lo que se sabe de los datos (comprobado con la versión 1.93.1.62):
//! - Cada efecto de `equipEffects` lleva `actionId` y `params`. El parámetro N vale
//!   `params[2(N-1)] + params[2(N-1)+1] × nivel`. En casi todos los objetos el segundo es 0
//!   (p. ej. Botas de mimut, nivel 104: `actionId 20, params [81, 0, …]` → 81 PdV). Solo las
//!   mascotas, monturas y algunos objetos makabra crecen con el nivel (Miaumiau: `[15, 1.5]` →
//!   15 + 1,5 × 50 = 90 PdV a nivel 50); a esos se les calcula a nivel 50 (su máximo) y se marcan `esc`.
//! - Dominio / resistencia «en N elementos»: `actionId` 1068 / 1069, parámetro 1 = valor,
//!   parámetro 2 = nº de elementos (`[350, 0, 2, 0]` → 350 en 2 elementos).
//! - `actionId` 39 / 40 («característica pasada como parámetro»): el parámetro 3 (`params[4]`) es la
//!   característica: 120 = % armadura recibida, 121 = % armadura dada.
//! - `actionId` 304: aplica un estado (parámetro 1 = id del estado, parámetro 2 = nivel).
//! - Runas: tipo 811, `shardsParameters { color 1 rojo / 2 verde / 3 azul, doubleBonusPosition,
//!   shardLevelRequirement }`. Sus 4 efectos son tramos por nivel de runa: el 1.º para el nivel 1,
//!   el 2.º para 2–5, el 3.º para 6–9 y el 4.º para 10–11 (con 2 efectos: nivel 1 y 2–11); el valor
//!   es `floor(params[0] + params[1] × nivel)`. Así salen exactamente las tablas del juego
//!   (Dominio de melé: 1, 3, 4, 6, 7, 10, 15, 19, 24, 30, 33), las mismas que publican
//!   wakfu-autobuilder (`common-lib/src/main/resources/rune-values.json`, extraídas del cliente) y
//!   WakForge (`src/models/useStats.js`).
//! - Sublimaciones: tipo 812, `sublimationParameters { slotColorPattern, isEpic, isRelic }`.
//! - Los conjuntos (`itemSetId`) no tienen nombre ni bonos en los datos públicos.

use std::collections::{BTreeMap, HashMap};

use serde_json::Value;
use wakfu_modelo::catalogo::{RANURAS, RAREZAS, STATS_CONOCIDOS};

use crate::archivo::*;
use crate::plantilla::{parametro, rellenar};

/// Tipo de objeto de las runas.
pub const TIPO_RUNA: u32 = 811;
/// Tipo de objeto de los pergaminos de sublimación.
pub const TIPO_SUBLIMACION: u32 = 812;
/// Nivel al que se calculan los objetos que crecen con su nivel (mascotas, monturas…).
pub const NIVEL_MAX_ESCALA: u32 = 50;

/// Acción del juego → (característica, signo).
pub const ACCIONES: &[(u32, &str, i32)] = &[
    (20, "pv", 1),
    (21, "pv", -1),
    (26, "dom_cura", 1),
    (31, "pa", 1),
    (56, "pa", -1),
    (41, "pm", 1),
    (57, "pm", -1),
    (71, "res_espalda", 1),
    (1063, "res_espalda", -1),
    (80, "res_elemental", 1),
    (90, "res_elemental", -1),
    (100, "res_elemental", -1),
    (82, "res_fuego", 1),
    (97, "res_fuego", -1),
    (83, "res_agua", 1),
    (98, "res_agua", -1),
    (84, "res_tierra", 1),
    (96, "res_tierra", -1),
    (85, "res_aire", 1),
    (120, "dom_elemental", 1),
    (130, "dom_elemental", -1),
    (122, "dom_fuego", 1),
    (132, "dom_fuego", -1),
    (123, "dom_tierra", 1),
    (124, "dom_agua", 1),
    (125, "dom_aire", 1),
    (149, "dom_critico", 1),
    (1056, "dom_critico", -1),
    (150, "golpe_critico", 1),
    (168, "golpe_critico", -1),
    (160, "alcance", 1),
    (161, "alcance", -1),
    (162, "prospeccion", 1),
    (166, "sabiduria", 1),
    (171, "iniciativa", 1),
    (172, "iniciativa", -1),
    (173, "placaje", 1),
    (174, "placaje", -1),
    (175, "esquiva", 1),
    (176, "esquiva", -1),
    (177, "voluntad", 1),
    (180, "dom_espalda", 1),
    (181, "dom_espalda", -1),
    (183, "armadura_dada", 1),
    (185, "armadura_recibida", 1),
    (191, "pw", 1),
    (193, "pw", 1),
    (192, "pw", -1),
    (875, "anticipacion", 1),
    (876, "anticipacion", -1),
    (988, "res_critica", 1),
    (1062, "res_critica", -1),
    (1052, "dom_mele", 1),
    (1059, "dom_mele", -1),
    (1053, "dom_distancia", 1),
    (1060, "dom_distancia", -1),
    (1055, "dom_berserker", 1),
    (1061, "dom_berserker", -1),
    (1068, "dom_elem_aleatorio", 1),
    (1069, "res_elem_aleatorio", 1),
];

/// Acciones que no aportan nada que mostrar (efectos vacíos o internos del cliente).
const ACCIONES_IGNORADAS: &[u32] = &[330, 400, 843, 865, 999, 1020];

/// Los datos crudos del juego ya leídos.
#[derive(Debug, Clone, Default)]
pub struct Crudos {
    pub version: String,
    pub items: Value,
    pub actions: Value,
    pub equipment_item_types: Value,
    pub item_types: Value,
    pub states: Value,
    pub recipe_categories: Value,
}

fn titulo_es(v: &Value) -> String {
    v.get("title").and_then(|t| t.get("es")).and_then(Value::as_str).unwrap_or("").to_string()
}

fn num_u32(v: Option<&Value>) -> Option<u32> {
    v.and_then(Value::as_f64).filter(|n| *n >= 0.0).map(|n| n as u32)
}

fn params(def: &Value) -> Vec<f64> {
    def.get("params").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_f64).collect()).unwrap_or_default()
}

/// Nombre de una característica a partir de la descripción de su acción:
/// `"[#charac FEROCITY] [#1]% de golpe crítico"` → `"Golpe crítico"`.
pub fn nombre_desde_accion(descripcion: &str) -> Option<String> {
    if descripcion.contains('{') {
        return None;
    }
    let mut s = descripcion.to_string();
    while let Some(ini) = s.find("[#charac") {
        let fin = s[ini..].find(']').map(|f| ini + f + 1).unwrap_or(s.len());
        s.replace_range(ini..fin, "");
    }
    let s = s.replace("[#1]", "");
    let s = s.trim().trim_start_matches('-').trim_start_matches('%').trim();
    let s = s.strip_prefix("de ").unwrap_or(s).trim();
    let mut c = s.chars();
    let primera = c.next()?;
    Some(primera.to_uppercase().collect::<String>() + c.as_str())
}

/// Compila el catálogo. `generado` es la fecha ("2026-11-12").
pub fn compilar(c: &Crudos, generado: &str) -> ArchivoCatalogo {
    let mut out = ArchivoCatalogo {
        version: c.version.clone(),
        generado: generado.to_string(),
        rarezas: RAREZAS.iter().enumerate().map(|(i, r)| (i.to_string(), r.0.to_string())).collect(),
        ranuras: RANURAS.iter().map(|r| RanuraArchivo { k: r.0.into(), es: r.1.into() }).collect(),
        ..Default::default()
    };

    // acciones: id → descripción en español
    let mut acciones: HashMap<u32, String> = HashMap::new();
    for a in c.actions.as_array().into_iter().flatten() {
        if let Some(id) = num_u32(a.get("definition").and_then(|d| d.get("id"))) {
            let d = a.get("description").and_then(|d| d.get("es")).and_then(Value::as_str).unwrap_or("");
            acciones.insert(id, d.to_string());
        }
    }
    let estados: HashMap<u32, String> = c
        .states
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| Some((num_u32(s.get("definition").and_then(|d| d.get("id")))?, titulo_es(s))))
        .collect();
    let oficios: HashMap<u32, String> = c
        .recipe_categories
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| Some((num_u32(s.get("definition").and_then(|d| d.get("id")))?, titulo_es(s))))
        .collect();

    // características: la lista maestra, con el nombre del juego cuando lo hay
    for (clave, nombre, pct) in STATS_CONOCIDOS {
        let del_juego = ACCIONES
            .iter()
            .find(|(_, s, signo)| s == clave && *signo > 0)
            .and_then(|(id, _, _)| acciones.get(id))
            .and_then(|d| nombre_desde_accion(d));
        out.stats.insert(clave.to_string(), StatArchivo { es: del_juego.unwrap_or_else(|| nombre.to_string()), pct: *pct });
    }

    // tipos equipables
    let mut tipos_eq: HashMap<u32, TipoArchivo> = HashMap::new();
    for t in c.equipment_item_types.as_array().into_iter().flatten() {
        let def = t.get("definition").unwrap_or(&Value::Null);
        let Some(id) = num_u32(def.get("id")) else { continue };
        let lista = |k: &str| -> Vec<String> {
            def.get(k)
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                .unwrap_or_default()
        };
        let ranuras = lista("equipmentPositions");
        let dos_manos = lista("equipmentDisabledPositions").iter().any(|p| p == "SECOND_WEAPON");
        tipos_eq.insert(id, TipoArchivo { es: rellenar(&titulo_es(t), &[], 0), ranuras, dos_manos });
    }
    let nombres_tipos: HashMap<u32, String> = c
        .item_types
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| Some((num_u32(t.get("definition").and_then(|d| d.get("id")))?, rellenar(&titulo_es(t), &[], 0))))
        .collect();

    let mut conjuntos: BTreeMap<u32, Vec<(u32, u32, String)>> = BTreeMap::new();
    let mut usados: std::collections::HashSet<u32> = Default::default();

    for it in c.items.as_array().into_iter().flatten() {
        let def = it.get("definition").unwrap_or(&Value::Null);
        let item = def.get("item").unwrap_or(&Value::Null);
        let Some(id) = num_u32(item.get("id")) else { continue };
        let base = item.get("baseParameters").unwrap_or(&Value::Null);
        let Some(tipo) = num_u32(base.get("itemTypeId")) else { continue };
        let nivel = num_u32(item.get("level")).unwrap_or(0);
        let rareza = num_u32(base.get("rarity")).unwrap_or(0).min(7) as u8;
        let gfx = num_u32(item.get("graphicParameters").and_then(|g| g.get("gfxId"))).filter(|g| *g > 0);
        let nombre = titulo_es(it);
        let efectos: Vec<(u32, Vec<f64>)> = def
            .get("equipEffects")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|e| {
                let d = e.get("effect")?.get("definition")?;
                Some((num_u32(d.get("actionId"))?, params(d)))
            })
            .collect();

        if tipo == TIPO_RUNA {
            if let Some(r) = runa(id, &nombre, gfx, item, &efectos) {
                if out.niveles_runa.is_empty() {
                    out.niveles_runa = item
                        .get("shardsParameters")
                        .and_then(|s| s.get("shardLevelRequirement"))
                        .and_then(Value::as_array)
                        .map(|a| a.iter().filter_map(|v| num_u32(Some(v))).collect())
                        .unwrap_or_default();
                }
                out.runas.push(r);
            }
            continue;
        }
        if tipo == TIPO_SUBLIMACION {
            let sp = item.get("sublimationParameters").unwrap_or(&Value::Null);
            let engarces: String = sp
                .get("slotColorPattern")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|v| num_u32(Some(v)))
                .map(color_letra)
                .collect();
            let (estado, nivel_estado) = efectos
                .iter()
                .find(|(a, _)| *a == 304)
                .map(|(_, p)| (parametro(p, 1, nivel).unwrap_or(0.0) as u32, parametro(p, 2, nivel).unwrap_or(0.0).max(0.0) as u32))
                .unwrap_or((0, 0));
            let nombre_estado = estados.get(&estado).cloned().unwrap_or_else(|| nombre.clone());
            out.sublimaciones.push(SublimacionArchivo {
                id,
                n: nombre.clone(),
                r: rareza,
                g: gfx,
                engarces,
                epica: sp.get("isEpic").and_then(Value::as_bool).unwrap_or(false),
                reliquia: sp.get("isRelic").and_then(Value::as_bool).unwrap_or(false),
                estado,
                nivel: nivel_estado,
                txt: if nivel_estado > 0 { format!("{nombre_estado} (nivel {nivel_estado})") } else { nombre_estado },
            });
            continue;
        }
        if !tipos_eq.contains_key(&tipo) {
            continue;
        }
        usados.insert(tipo);

        let escala = efectos.iter().any(|(_, p)| p.chunks(2).any(|par| par.get(1).is_some_and(|v| *v != 0.0)));
        let nivel_efectos = if escala && nivel < NIVEL_MAX_ESCALA { NIVEL_MAX_ESCALA } else { nivel };
        let mut fx = Vec::new();
        let mut txt = Vec::new();
        for (accion, p) in &efectos {
            if let Some(f) = efecto(*accion, p, nivel_efectos) {
                if f.valor != 0 {
                    fx.push(f);
                }
                continue;
            }
            if ACCIONES_IGNORADAS.contains(accion) {
                continue;
            }
            if let Some(t) = texto_efecto(*accion, p, nivel_efectos, &acciones, &estados, &oficios) {
                txt.push(t);
            }
        }
        let propiedades: Vec<u32> = item
            .get("properties")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|v| num_u32(Some(v))).collect())
            .unwrap_or_default();
        let set = num_u32(base.get("itemSetId")).filter(|s| *s > 0);
        if let Some(s) = set {
            conjuntos.entry(s).or_default().push((id, nivel, nombre.clone()));
        }
        out.items.push(ItemArchivo {
            id,
            n: nombre,
            lvl: nivel,
            r: rareza,
            t: tipo,
            g: gfx,
            set,
            fx,
            txt,
            eng: num_u32(base.get("maximumShardSlotNumber")).unwrap_or(0),
            esc: escala,
            // 24 = EXCLUDE_FROM_ENCYCLOPEDIA (itemProperties.json)
            x: propiedades.contains(&24),
        });
    }

    for id in usados {
        if let Some(t) = tipos_eq.get(&id) {
            let mut t = t.clone();
            if t.es.is_empty() {
                t.es = nombres_tipos.get(&id).cloned().unwrap_or_default();
            }
            out.tipos.insert(id.to_string(), t);
        }
    }
    for (id, mut objetos) in conjuntos {
        objetos.sort_by_key(|o| (o.1, o.0));
        let n = objetos.first().map(|o| o.2.clone()).unwrap_or_default();
        out.conjuntos.insert(id.to_string(), ConjuntoArchivo { n, items: objetos.into_iter().map(|o| o.0).collect() });
    }
    out.items.sort_by_key(|i| i.id);
    out.runas.sort_by_key(|r| r.id);
    out.sublimaciones.sort_by_key(|s| s.id);
    out
}

/// 1 → "R", 2 → "V", 3 → "A", otro → "B" (blanco).
pub fn color_letra(n: u32) -> char {
    match n {
        1 => 'R',
        2 => 'V',
        3 => 'A',
        _ => 'B',
    }
}

/// Un efecto que es una característica.
fn efecto(accion: u32, p: &[f64], nivel: u32) -> Option<Fx> {
    let redondo = |v: f64| v.round() as i32;
    if accion == 39 || accion == 40 {
        let signo = if accion == 39 { 1 } else { -1 };
        let stat = match parametro(p, 3, nivel).map(|v| v as u32) {
            Some(120) => "armadura_recibida",
            Some(121) => "armadura_dada",
            _ => return None,
        };
        return Some(Fx { stat: stat.into(), valor: signo * redondo(parametro(p, 1, nivel)?), elementos: None });
    }
    let (_, stat, signo) = ACCIONES.iter().find(|(a, _, _)| *a == accion)?;
    let valor = signo * redondo(parametro(p, 1, nivel).unwrap_or(0.0));
    let elementos = if accion == 1068 || accion == 1069 { Some(parametro(p, 2, nivel).unwrap_or(1.0).max(1.0) as u32) } else { None };
    Some(Fx { stat: stat.to_string(), valor, elementos })
}

/// Texto de un efecto que no es una característica.
fn texto_efecto(
    accion: u32,
    p: &[f64],
    nivel: u32,
    acciones: &HashMap<u32, String>,
    estados: &HashMap<u32, String>,
    oficios: &HashMap<u32, String>,
) -> Option<String> {
    if accion == 304 {
        let estado = parametro(p, 1, nivel)? as u32;
        let nombre = estados.get(&estado)?;
        let n = parametro(p, 2, nivel).unwrap_or(0.0);
        return Some(if n >= 1.0 { format!("{nombre} (nivel {})", n as u32) } else { nombre.clone() });
    }
    let plantilla = acciones.get(&accion)?;
    if accion == 2001 {
        // "[#1]% de cantidad recolectada{[~2]? en [#2]:}": #2 es el oficio
        let v = parametro(p, 1, nivel)?;
        let oficio = parametro(p, 2, nivel).and_then(|o| oficios.get(&(o as u32)));
        return Some(match oficio {
            Some(o) => format!("{}% de cantidad recolectada en {o}", crate::plantilla::numero(v)),
            None => format!("{}% de cantidad recolectada", crate::plantilla::numero(v)),
        });
    }
    let t = rellenar(plantilla, p, nivel);
    (!t.is_empty()).then_some(t)
}

/// Una runa a partir de su objeto.
fn runa(id: u32, nombre: &str, gfx: Option<u32>, item: &Value, efectos: &[(u32, Vec<f64>)]) -> Option<RunaArchivo> {
    let sp = item.get("shardsParameters")?;
    let color = color_letra(num_u32(sp.get("color")).unwrap_or(0)).to_string();
    let accion = efectos.first()?.0;
    let stat = match ACCIONES.iter().find(|(a, _, s)| *a == accion && *s > 0) {
        Some((_, s, _)) => s.to_string(),
        // las de objetivo único y zona usan el efecto vacío (400): se reconocen por el nombre
        None => match crate::normalizar(nombre).as_str() {
            n if n.contains("objetivo unico") => "dom_objetivo_unico".into(),
            n if n.contains("zona") => "dom_zona".into(),
            _ => return None,
        },
    };
    let niveles = sp.get("shardLevelRequirement").and_then(Value::as_array).map(|a| a.len()).unwrap_or(11).max(1);
    let valores = (1..=niveles as u32)
        .map(|n| {
            let tramo = tramo_runa(efectos.len(), n);
            let p = &efectos[tramo].1;
            (p.first().copied().unwrap_or(0.0) + p.get(1).copied().unwrap_or(0.0) * n as f64).floor() as i32
        })
        .collect();
    let doble = sp
        .get("doubleBonusPosition")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|v| num_u32(Some(v)))
        .filter_map(|pos| RANURAS.iter().find(|r| r.2 == Some(pos)).map(|r| r.0.to_string()))
        .collect();
    Some(RunaArchivo { id, n: nombre.to_string(), stat, color, valores, doble, g: gfx })
}

/// Qué efecto de la runa vale para el nivel `n` (ver la cabecera del módulo).
pub fn tramo_runa(n_efectos: usize, n: u32) -> usize {
    let t = match n_efectos {
        0 | 1 => 0,
        2 | 3 => usize::from(n >= 2),
        _ => match n {
            0 | 1 => 0,
            2..=5 => 1,
            6..=9 => 2,
            _ => 3,
        },
    };
    t.min(n_efectos.saturating_sub(1))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    fn efecto_json(accion: u32, params: &[f64]) -> Value {
        json!({"effect": {"definition": {"id": 1, "actionId": accion, "params": params}}})
    }

    fn crudos() -> Crudos {
        Crudos {
            version: "1.0".into(),
            actions: json!([
                {"definition": {"id": 20}, "description": {"es": "[#charac HP] [#1] PdV"}},
                {"definition": {"id": 150}, "description": {"es": "[#charac FEROCITY] [#1]% de golpe crítico"}},
                {"definition": {"id": 2001}, "description": {"es": "[#1]% de cantidad recolectada{[~2]? en [#2]:}"}}
            ]),
            equipment_item_types: json!([
                {"definition": {"id": 119, "equipmentPositions": ["LEGS"], "equipmentDisabledPositions": []}, "title": {"es": "Botas"}},
                {"definition": {"id": 101, "equipmentPositions": ["FIRST_WEAPON"], "equipmentDisabledPositions": ["SECOND_WEAPON"]}, "title": {"es": "Hacha{[~1]?s:} (Dos manos)"}},
                {"definition": {"id": 582, "equipmentPositions": ["PET"], "equipmentDisabledPositions": []}, "title": {"es": "Mascota{[~1]?s:}"}},
                {"definition": {"id": 537, "equipmentPositions": ["ACCESSORY"], "equipmentDisabledPositions": []}, "title": {"es": "Herramienta{[~1]?s:}"}}
            ]),
            item_types: json!([]),
            states: json!([{"definition": {"id": 8519}, "title": {"es": "Congelación"}}]),
            recipe_categories: json!([{"definition": {"id": 64}, "title": {"es": "Campesino"}}]),
            items: json!([
                {"definition": {"item": {"id": 15948, "level": 104, "baseParameters": {"itemTypeId": 119, "itemSetId": 495, "rarity": 2, "maximumShardSlotNumber": 4},
                    "graphicParameters": {"gfxId": 11915948}, "properties": []},
                  "equipEffects": [efecto_json(20, &[81.0, 0.0, 1.0, 0.0]), efecto_json(1068, &[23.0, 0.0, 1.0, 0.0]), efecto_json(41, &[1.0, 0.0])]},
                 "title": {"es": "Botas de mimut"}},
                {"definition": {"item": {"id": 12128, "level": 0, "baseParameters": {"itemTypeId": 582, "itemSetId": 0, "rarity": 2},
                    "graphicParameters": {"gfxId": 58212128}, "properties": [24]},
                  "equipEffects": [efecto_json(20, &[15.0, 1.5]), efecto_json(150, &[0.0, 0.06]), efecto_json(39, &[2.0, 0.16, 0.0, 0.0, 121.0, 0.0])]},
                 "title": {"es": "Miaumiau"}},
                {"definition": {"item": {"id": 15098, "level": 0, "baseParameters": {"itemTypeId": 537, "rarity": 2},
                    "graphicParameters": {"gfxId": 1}, "properties": []},
                  "equipEffects": [efecto_json(2001, &[10.0, 0.0, 64.0, 0.0])]},
                 "title": {"es": "Guadaña"}},
                {"definition": {"item": {"id": 27097, "level": 0, "baseParameters": {"itemTypeId": 811, "rarity": 1},
                    "graphicParameters": {"gfxId": 2}, "properties": [],
                    "shardsParameters": {"color": 1, "doubleBonusPosition": [0, 13], "shardLevelRequirement": [0, 36, 51, 66, 81, 96, 126, 141, 171, 186, 216]}},
                  "equipEffects": [efecto_json(1052, &[1.0, 0.0]), efecto_json(1052, &[0.0, 1.5]), efecto_json(1052, &[-16.5, 4.5]), efecto_json(1052, &[0.0, 3.0])]},
                 "title": {"es": "Dominio de melé"}},
                {"definition": {"item": {"id": 27105, "level": 0, "baseParameters": {"itemTypeId": 811, "rarity": 1},
                    "graphicParameters": {"gfxId": 3}, "properties": [],
                    "shardsParameters": {"color": 2, "doubleBonusPosition": [5, 10], "shardLevelRequirement": [0, 36, 51, 66, 81, 96, 126, 141, 171, 186, 216]}},
                  "equipEffects": [efecto_json(82, &[2.0, 0.0]), efecto_json(82, &[0.0, 2.5])]},
                 "title": {"es": "Resistencia al fuego"}},
                {"definition": {"item": {"id": 31650, "level": 1, "baseParameters": {"itemTypeId": 812, "rarity": 4},
                    "graphicParameters": {"gfxId": 81227111}, "properties": [],
                    "sublimationParameters": {"slotColorPattern": [3, 3, 2], "isEpic": false, "isRelic": false}},
                  "equipEffects": [efecto_json(304, &[8519.0, 0.0, 3.0, 0.0, -1.0, 0.0])]},
                 "title": {"es": "Congelación III"}}
            ]),
        }
    }

    #[test]
    fn efectos_al_nivel_del_objeto() {
        let a = compilar(&crudos(), "2026-11-12");
        let botas = a.items.iter().find(|i| i.id == 15948).expect("botas");
        assert_eq!(botas.n, "Botas de mimut");
        assert_eq!(botas.lvl, 104);
        assert_eq!(botas.set, Some(495));
        assert_eq!(botas.eng, 4);
        assert!(!botas.esc);
        assert_eq!(
            botas.fx,
            vec![
                Fx { stat: "pv".into(), valor: 81, elementos: None },
                Fx { stat: "dom_elem_aleatorio".into(), valor: 23, elementos: Some(1) },
                Fx { stat: "pm".into(), valor: 1, elementos: None },
            ]
        );
        assert_eq!(a.tipos["119"].ranuras, vec!["LEGS"]);
        assert_eq!(a.conjuntos["495"].items, vec![15948]);
    }

    #[test]
    fn mascota_a_nivel_50_y_armadura_dada() {
        let a = compilar(&crudos(), "x");
        let m = a.items.iter().find(|i| i.id == 12128).expect("mascota");
        assert!(m.esc);
        assert!(m.x, "propiedad 24 = oculto");
        // 15 + 1,5 × 50 = 90; 0,06 × 50 = 3; 2 + 0,16 × 50 = 10
        assert_eq!(m.fx[0], Fx { stat: "pv".into(), valor: 90, elementos: None });
        assert_eq!(m.fx[1], Fx { stat: "golpe_critico".into(), valor: 3, elementos: None });
        assert_eq!(m.fx[2], Fx { stat: "armadura_dada".into(), valor: 10, elementos: None });
    }

    #[test]
    fn texto_de_oficio() {
        let a = compilar(&crudos(), "x");
        let g = a.items.iter().find(|i| i.id == 15098).expect("guadaña");
        assert_eq!(g.txt, vec!["10% de cantidad recolectada en Campesino"]);
    }

    #[test]
    fn runas_por_tramos() {
        let a = compilar(&crudos(), "x");
        let mele = a.runas.iter().find(|r| r.id == 27097).expect("runa");
        assert_eq!(mele.valores, vec![1, 3, 4, 6, 7, 10, 15, 19, 24, 30, 33]);
        assert_eq!(mele.color, "R");
        assert_eq!(mele.doble, vec!["HEAD", "BACK"]);
        let fuego = a.runas.iter().find(|r| r.id == 27105).expect("runa");
        assert_eq!(fuego.valores, vec![2, 5, 7, 10, 12, 15, 17, 20, 22, 25, 27]);
        assert_eq!(fuego.doble, vec!["CHEST", "BELT"]);
        assert_eq!(a.niveles_runa, vec![0, 36, 51, 66, 81, 96, 126, 141, 171, 186, 216]);
    }

    #[test]
    fn sublimaciones() {
        let a = compilar(&crudos(), "x");
        let s = &a.sublimaciones[0];
        assert_eq!(s.engarces, "AAV");
        assert_eq!(s.estado, 8519);
        assert_eq!(s.nivel, 3);
        assert_eq!(s.txt, "Congelación (nivel 3)");
    }

    #[test]
    fn nombres_de_stats_desde_acciones() {
        assert_eq!(nombre_desde_accion("[#charac FEROCITY] [#1]% de golpe crítico").as_deref(), Some("Golpe crítico"));
        assert_eq!(nombre_desde_accion("[#charac HP] [#1] PdV").as_deref(), Some("PdV"));
        assert_eq!(nombre_desde_accion("[#charac BLOCK] [#1]% de anticipación").as_deref(), Some("Anticipación"));
        let a = compilar(&crudos(), "x");
        assert_eq!(a.stats["golpe_critico"].es, "Golpe crítico");
        assert!(a.stats["golpe_critico"].pct);
        assert_eq!(a.stats["barrera"].es, "Barrera");
    }

    #[test]
    fn tipo_dos_manos() {
        let mut c = crudos();
        c.items.as_array_mut().expect("lista").push(json!({"definition": {"item": {"id": 1, "level": 10,
            "baseParameters": {"itemTypeId": 101, "rarity": 0}, "properties": []}, "equipEffects": []}, "title": {"es": "Hacha"}}));
        let a = compilar(&c, "x");
        assert!(a.tipos["101"].dos_manos);
        assert_eq!(a.tipos["101"].es, "Hacha (Dos manos)");
    }
}
