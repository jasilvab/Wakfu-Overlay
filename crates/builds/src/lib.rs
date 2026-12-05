//! Cálculo de una build: características finales con su desglose, validación y daño estimado.
//!
//! - [`calcular`]: base del personaje + aptitudes + equipo + runas + sublimaciones (a mano) →
//!   [`Totales`], con los avisos de [`validar`].
//! - [`validar`]: avisos («dos reliquias», «pieza de nivel mayor que el personaje»…).
//! - [`danio`]: daño estimado de un hechizo cuyo daño base pone la persona.
//! - [`aptitudes`]: claves de `EditorBuild.aptitudes` y lo que da cada punto.
//!
//! Fórmulas y fuentes:
//! - **Base del personaje** (WakForge, `src/models/useLevels.js` → `getBaseStatsForLevel`, y la
//!   guía de fórmulas de WakfuCalc, sites.google.com/view/wakfucalc/en/guides/formulas):
//!   PdV = 50 + 10 × nivel; 6 PA; 3 PM; 6 PW (12 el Xelor); 3 % de golpe crítico.
//!   PdV totales = (50 + 10 × nivel + PdV planos) × (1 + % PdV / 100), redondeado hacia abajo.
//! - **Topes** (WakForge `useStats.js`): PW ≤ 20; golpe crítico entre −10 % y 100 %; anticipación ≤ 100 %.
//! - **Resistencia en %** (WakfuCalc): `floor((1 − 0,8^(resistencia / 100)) × 100)`, como mucho 90 %.
//! - **Dominio de un elemento**: dominio elemental + dominio de ese elemento + los «en N elementos»
//!   asignados a él (lo mismo con las resistencias).
//! - **Runas**: valor por nivel de la tabla del catálogo (sacada de los datos del juego, ver
//!   `wakfu_catalogo::compilar`); se duplica en las ranuras de `doble`. El nivel de runa máximo lo
//!   marca el nivel de la pieza (`nivelesRuna`: 0, 36, 51, 66, 81, 96, 126, 141, 171, 186, 216).
//! - **Sublimaciones**: los datos públicos solo dan el estado que aplican, no sus efectos; lo que
//!   den en características se puede poner a mano en `EditorBuild.opciones["sublimaciones"]`
//!   (`{ "dom_critico": 60, … }`) y cuenta en la columna «sublimaciones».
//! - **Conjuntos**: los datos públicos actuales no traen bonos de conjunto: la columna va a 0.
//! - **Daño** (WakfuCalc, «Direct damage»): ver [`danio`].

pub mod aptitudes;

use std::collections::{BTreeMap, HashMap};

use wakfu_catalogo::{normalizar, Catalogo};
use wakfu_modelo::builds::{Build, Pieza};
use wakfu_modelo::calculo::{Alcance, AvisoValidacion, Danio, Desglose, Gravedad, Hechizo, TotalStat, Totales};
use wakfu_modelo::catalogo::{rareza_clave, rareza_numero, stat_conocido, Efecto, Objeto, ELEMENTOS, STATS_CONOCIDOS};

/// Nivel que se usa si la build no tiene.
pub const NIVEL_POR_DEFECTO: u32 = 245;
/// Multiplicador del daño base en crítico (WakfuCalc: «the base value is multiplied by 1.25»).
pub const MULT_CRITICO: f64 = 1.25;
/// Multiplicador por la espalda / de lado (WakfuCalc: 1,25 / 1,10).
pub const MULT_ESPALDA: f64 = 1.25;
pub const MULT_LADO: f64 = 1.10;
/// Tope de resistencia en %.
pub const TOPE_RESISTENCIA: i64 = 90;

/// Características que salen siempre en los totales aunque valgan 0.
const PRINCIPALES: &[&str] = &[
    "pv",
    "pa",
    "pm",
    "pw",
    "golpe_critico",
    "dom_fuego",
    "dom_agua",
    "dom_tierra",
    "dom_aire",
    "res_fuego",
    "res_agua",
    "res_tierra",
    "res_aire",
    "res_fuego_pct",
    "res_agua_pct",
    "res_tierra_pct",
    "res_aire_pct",
];

#[derive(Clone, Copy)]
enum Origen {
    Base,
    Aptitudes,
    Equipo,
    Runas,
    Sublimaciones,
}

#[derive(Default)]
struct Acumulado(BTreeMap<String, Desglose>);

impl Acumulado {
    fn sumar(&mut self, stat: &str, origen: Origen, v: i64) {
        let d = self.0.entry(stat.to_string()).or_default();
        match origen {
            Origen::Base => d.base += v,
            Origen::Aptitudes => d.aptitudes += v,
            Origen::Equipo => d.equipo += v,
            Origen::Runas => d.runas += v,
            Origen::Sublimaciones => d.sublimaciones += v,
        }
    }

    fn get(&self, stat: &str) -> Desglose {
        self.0.get(stat).cloned().unwrap_or_default()
    }
}

fn mas(a: &Desglose, b: &Desglose) -> Desglose {
    Desglose {
        base: a.base + b.base,
        aptitudes: a.aptitudes + b.aptitudes,
        equipo: a.equipo + b.equipo,
        runas: a.runas + b.runas,
        sublimaciones: a.sublimaciones + b.sublimaciones,
        conjuntos: a.conjuntos + b.conjuntos,
    }
}

fn aviso(gravedad: Gravedad, codigo: &str, texto: String, ranura: Option<&str>) -> AvisoValidacion {
    AvisoValidacion { gravedad, codigo: codigo.into(), texto, ranura: ranura.map(String::from) }
}

/// Nivel de la build (o el de por defecto).
pub fn nivel_de(build: &Build) -> u32 {
    build.nivel.filter(|n| *n > 0).unwrap_or(NIVEL_POR_DEFECTO)
}

/// El objeto del catálogo de una pieza: por id o, si no tiene, por nombre + nivel + rareza.
pub fn objeto_de<'a>(pieza: &Pieza, catalogo: Option<&'a Catalogo>) -> Option<&'a Objeto> {
    let c = catalogo?;
    if let Some(o) = pieza.id.and_then(|id| c.objeto(id)) {
        return Some(o);
    }
    if pieza.nombre.trim().is_empty() {
        return None;
    }
    c.buscar_pieza(&pieza.nombre, pieza.nivel, &pieza.rareza)
}

/// Un efecto de Wakfuli en texto (" 1 PA", "350 Dominio en 2 elementos", " 1% de golpe crítico")
/// → efecto. Sirve cuando la pieza no está en el catálogo.
pub fn efecto_desde_texto(texto: &str) -> Option<Efecto> {
    let t = texto.trim();
    let fin_num = t.char_indices().find(|(i, c)| !(c.is_ascii_digit() || (*i == 0 && (*c == '-' || *c == '+')))).map(|(i, _)| i)?;
    let valor: i32 = t[..fin_num].parse().ok()?;
    let resto = t[fin_num..].trim_start();
    let resto = resto.strip_prefix('%').unwrap_or(resto).trim_start();
    let resto = resto.strip_prefix("de ").unwrap_or(resto);
    let n = normalizar(resto);
    for (prefijo, stat) in [("dominio en ", "dom_elem_aleatorio"), ("resistencia en ", "res_elem_aleatorio")] {
        if let Some(r) = n.strip_prefix(prefijo) {
            let elementos: u32 = r.split(' ').next()?.parse().ok()?;
            return Some(Efecto { stat: stat.into(), valor, elementos: Some(elementos) });
        }
    }
    let alias: &[(&str, &str)] = &[
        ("pdv", "pv"),
        ("puntos de vida", "pv"),
        ("punto de vida", "pv"),
        ("pa max.", "pa"),
        ("pm max.", "pm"),
        ("pw max.", "pw"),
        ("dominio mele", "dom_mele"),
        ("dominio de distancia", "dom_distancia"),
        ("resistencia espalda", "res_espalda"),
        ("de resistencia por la espalda", "res_espalda"),
        ("armadura dada", "armadura_dada"),
        ("armadura recibida", "armadura_recibida"),
    ];
    if let Some((_, s)) = alias.iter().find(|(a, _)| *a == n) {
        return Some(Efecto { stat: s.to_string(), valor, elementos: None });
    }
    STATS_CONOCIDOS.iter().find(|(_, nombre, _)| normalizar(nombre) == n).map(|(clave, _, _)| Efecto {
        stat: clave.to_string(),
        valor,
        elementos: None,
    })
}

/// Efectos de una pieza: los del catálogo o, si no está, los de su texto.
fn efectos_de(pieza: &Pieza, objeto: Option<&Objeto>) -> Vec<Efecto> {
    match objeto {
        Some(o) => o.efectos.clone(),
        None => pieza.efectos.iter().filter_map(|t| efecto_desde_texto(t)).collect(),
    }
}

/// Elementos para un efecto «en N elementos»: los elegidos en la pieza y, si faltan, el elemento
/// principal de la build y luego el orden del juego (fuego, agua, tierra, aire).
pub fn elementos_para(pieza: &Pieza, n: u32, principal: Option<&str>) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    let candidatos =
        pieza.elementos.iter().map(|e| normalizar(e)).chain(principal.map(normalizar)).chain(ELEMENTOS.iter().map(|e| e.to_string()));
    for e in candidatos {
        if v.len() as u32 >= n.min(4) {
            break;
        }
        if ELEMENTOS.contains(&e.as_str()) && !v.contains(&e) {
            v.push(e);
        }
    }
    v
}

/// ¿La segunda mano es la misma arma de dos manos repetida (como la manda Wakfuli)?
fn es_copia_de_dos_manos(p: &Pieza, primera: Option<(&Pieza, bool)>) -> bool {
    match primera {
        Some((arma, true)) if p.ranura == "SECOND_WEAPON" => {
            (p.id.is_some() && p.id == arma.id) || (!p.nombre.is_empty() && normalizar(&p.nombre) == normalizar(&arma.nombre))
        }
        _ => false,
    }
}

/// Calcula los totales de una build. Ver [`calcular_con`] para hacerlo sin catálogo.
pub fn calcular(build: &Build, catalogo: &Catalogo) -> Totales {
    calcular_con(build, Some(catalogo))
}

/// Calcula los totales con o sin catálogo (sin catálogo, los efectos salen del texto de cada pieza).
pub fn calcular_con(build: &Build, catalogo: Option<&Catalogo>) -> Totales {
    let nivel = nivel_de(build);
    let mut acc = Acumulado::default();
    let editor = build.editor.clone().unwrap_or_default();
    let principal = editor.elemento.as_deref();

    // base del personaje
    acc.sumar("pv", Origen::Base, 50 + 10 * nivel as i64);
    acc.sumar("pa", Origen::Base, 6);
    acc.sumar("pm", Origen::Base, 3);
    acc.sumar("pw", Origen::Base, if normalizar(&build.clase) == "xelor" { 12 } else { 6 });
    acc.sumar("golpe_critico", Origen::Base, 3);

    // aptitudes
    for (clave, puntos) in &editor.aptitudes {
        if let Some(a) = aptitudes::aptitud(clave) {
            for (stat, por_punto) in a.aporta {
                acc.sumar(stat, Origen::Aptitudes, por_punto * *puntos as i64);
            }
        }
    }

    // equipo y runas
    let primera = build.piezas.iter().find(|p| p.ranura == "FIRST_WEAPON").map(|p| {
        let dos = objeto_de(p, catalogo).is_some_and(|o| catalogo.is_some_and(|c| c.dos_manos(o)));
        (p, dos)
    });
    let mut elementos_usados = Vec::new();
    for pieza in &build.piezas {
        if es_copia_de_dos_manos(pieza, primera) {
            continue;
        }
        let objeto = objeto_de(pieza, catalogo);
        let mut elegidos: Vec<String> = Vec::new();
        for e in efectos_de(pieza, objeto) {
            match (e.stat.as_str(), e.elementos) {
                ("dom_elem_aleatorio" | "res_elem_aleatorio", Some(n)) => {
                    let prefijo = if e.stat.starts_with("dom") { "dom_" } else { "res_" };
                    let els = elementos_para(pieza, n, principal);
                    for el in &els {
                        acc.sumar(&format!("{prefijo}{el}"), Origen::Equipo, e.valor as i64);
                    }
                    if els.len() > elegidos.len() {
                        elegidos = els;
                    }
                }
                _ => acc.sumar(&e.stat, Origen::Equipo, e.valor as i64),
            }
        }
        if !elegidos.is_empty() {
            elementos_usados.push((pieza.ranura.clone(), elegidos));
        }
        if let (Some(c), Some(o)) = (catalogo, objeto) {
            let max = c.nivel_max_runa(o.nivel);
            for eng in &pieza.engarces {
                let Some(runa) = eng.runa.and_then(|id| c.runa(id)) else { continue };
                let n = if eng.nivel == 0 { max } else { eng.nivel.min(max) }.max(1);
                let mut v = runa.valores.get(n as usize - 1).copied().unwrap_or(0) as i64;
                if runa.doble.iter().any(|r| r == &pieza.ranura) {
                    v *= 2;
                }
                acc.sumar(&runa.stat, Origen::Runas, v);
            }
        }
    }

    // sublimaciones introducidas a mano
    if let Some(serde_json::Value::Object(m)) = editor.opciones.get("sublimaciones") {
        for (stat, v) in m {
            if let Some(v) = v.as_f64() {
                acc.sumar(stat, Origen::Sublimaciones, v.round() as i64);
            }
        }
    }

    // finales
    let mut finales: HashMap<String, Desglose> = acc.0.clone().into_iter().collect();
    for el in ELEMENTOS {
        for (general, prefijo) in [("dom_elemental", "dom_"), ("res_elemental", "res_")] {
            let clave = format!("{prefijo}{el}");
            finales.insert(clave.clone(), mas(&acc.get(general), &acc.get(&clave)));
        }
    }
    // PdV con el % de Intelecto (lo que suma el % se apunta en «aptitudes»)
    let pct_pv = acc.get("pct_pv").suma();
    let mut pv = acc.get("pv");
    let planos = pv.suma();
    let total_pv = (planos as f64 * (1.0 + pct_pv as f64 / 100.0)).floor() as i64;
    pv.aptitudes += total_pv - planos;
    finales.insert("pv".into(), pv);

    let mut stats: Vec<TotalStat> = Vec::new();
    for (clave, nombre_def, pct) in STATS_CONOCIDOS {
        if *clave == "dom_elem_aleatorio" || *clave == "res_elem_aleatorio" {
            continue;
        }
        let nombre = catalogo.and_then(|c| c.stat(clave)).map(|s| s.nombre.clone()).unwrap_or_else(|| nombre_def.to_string());
        if let Some(el) = clave.strip_prefix("res_").and_then(|r| r.strip_suffix("_pct")) {
            let res = finales.get(&format!("res_{el}")).map(Desglose::suma).unwrap_or(0);
            stats.push(TotalStat {
                clave: clave.to_string(),
                nombre,
                pct: true,
                total: resistencia_pct(res),
                desglose: Desglose::default(),
                derivado: true,
            });
            continue;
        }
        let desglose = finales.get(*clave).cloned().unwrap_or_default();
        let mut total = desglose.suma();
        total = match *clave {
            "pw" => total.min(20),
            "golpe_critico" => total.clamp(-10, 100),
            "anticipacion" => total.min(100),
            _ => total,
        };
        if total == 0 && desglose == Desglose::default() && !PRINCIPALES.contains(clave) {
            continue;
        }
        stats.push(TotalStat { clave: clave.to_string(), nombre, pct: *pct, total, desglose, derivado: false });
    }
    // características de los datos que no están en la lista maestra
    for (clave, desglose) in &acc.0 {
        if stat_conocido(clave).is_none() {
            let (nombre, pct) = catalogo.and_then(|c| c.stat(clave)).map(|s| (s.nombre.clone(), s.pct)).unwrap_or((clave.clone(), false));
            stats.push(TotalStat {
                clave: clave.clone(),
                nombre,
                pct,
                total: desglose.suma(),
                desglose: desglose.clone(),
                derivado: false,
            });
        }
    }

    Totales {
        nivel,
        stats,
        aptitudes: aptitudes::ramas(&editor.aptitudes, nivel),
        avisos: validar(build, catalogo),
        elementos: elementos_usados,
    }
}

/// Resistencia plana → % (WakfuCalc): `floor((1 − 0,8^(res/100)) × 100)`, como mucho 90.
pub fn resistencia_pct(res: i64) -> i64 {
    // el 1e-9 evita que 19,999… (por la coma flotante) se quede en 19
    (((1.0 - 0.8f64.powf(res as f64 / 100.0)) * 100.0 + 1e-9).floor() as i64).min(TOPE_RESISTENCIA)
}

/// ¿Los engarces de una pieza contienen el patrón seguido y en orden? (B blanco vale por cualquiera)
pub fn engarces_cumplen(engarces: &[String], patron: &str) -> bool {
    let p: Vec<char> = patron.chars().collect();
    if p.is_empty() {
        return true;
    }
    if engarces.len() < p.len() {
        return false;
    }
    engarces.windows(p.len()).any(|w| w.iter().zip(&p).all(|(e, c)| e.eq_ignore_ascii_case("B") || e.starts_with(*c)))
}

/// Avisos sobre la build. Con catálogo se comprueban también ranuras, dos manos, engarces y sublimaciones.
pub fn validar(build: &Build, catalogo: Option<&Catalogo>) -> Vec<AvisoValidacion> {
    let mut av = Vec::new();
    let nivel = nivel_de(build);
    let editor = build.editor.clone().unwrap_or_default();

    let mut reliquias = Vec::new();
    let mut epicos = Vec::new();
    let mut por_ranura: BTreeMap<&str, usize> = BTreeMap::new();
    let primera = build.piezas.iter().find(|p| p.ranura == "FIRST_WEAPON").map(|p| {
        let dos = objeto_de(p, catalogo).is_some_and(|o| catalogo.is_some_and(|c| c.dos_manos(o)));
        (p, dos)
    });
    let hay_engarces = build.piezas.iter().any(|p| !p.engarces.is_empty());
    let mut anillos: Vec<(&Pieza, Option<u32>)> = Vec::new();

    for pieza in &build.piezas {
        let ranura = Some(pieza.ranura.as_str());
        if es_copia_de_dos_manos(pieza, primera) {
            continue;
        }
        *por_ranura.entry(pieza.ranura.as_str()).or_default() += 1;
        let objeto = objeto_de(pieza, catalogo);
        let nombre = objeto.map(|o| o.nombre.as_str()).unwrap_or(pieza.nombre.as_str());
        let rareza =
            objeto.map(|o| o.rareza.clone()).unwrap_or_else(|| rareza_numero(&pieza.rareza).map(rareza_clave).unwrap_or("").to_string());
        match rareza.as_str() {
            "RELIC" => reliquias.push(nombre.to_string()),
            "EPIC" => epicos.push(nombre.to_string()),
            _ => {}
        }
        let nivel_pieza = objeto.map(|o| o.nivel).or(pieza.nivel).unwrap_or(0);
        if nivel_pieza > nivel {
            av.push(aviso(
                Gravedad::Error,
                "nivel_pieza",
                format!("{nombre} es de nivel {nivel_pieza} y el personaje es de nivel {nivel}: no te la puedes equipar."),
                ranura,
            ));
        }
        if pieza.ranura == "LEFT_HAND" || pieza.ranura == "RIGHT_HAND" {
            anillos.push((pieza, objeto.map(|o| o.id).or(pieza.id)));
        }
        if catalogo.is_some() && objeto.is_none() && !pieza.nombre.trim().is_empty() {
            av.push(aviso(
                Gravedad::Info,
                "sin_catalogo",
                format!("No encuentro «{}» en el catálogo: uso los efectos de su texto.", pieza.nombre),
                ranura,
            ));
        }
        let (Some(c), Some(o)) = (catalogo, objeto) else { continue };
        let ranuras = c.ranuras_de(o);
        if !ranuras.is_empty() && !ranuras.iter().any(|r| r == &pieza.ranura) {
            let donde: Vec<String> = ranuras.iter().map(|r| wakfu_modelo::catalogo::ranura_nombre(r)).collect();
            av.push(aviso(
                Gravedad::Error,
                "ranura_incorrecta",
                format!("{nombre} no va en {}: va en {}.", wakfu_modelo::catalogo::ranura_nombre(&pieza.ranura), donde.join(" o ")),
                ranura,
            ));
        }
        if pieza.engarces.len() as u32 > o.engarces_max {
            av.push(aviso(
                Gravedad::Error,
                "engarces_max",
                format!("{nombre} admite como mucho {} engarces y tiene {}.", o.engarces_max, pieza.engarces.len()),
                ranura,
            ));
        }
        let max_runa = c.nivel_max_runa(o.nivel);
        for eng in &pieza.engarces {
            let Some(id) = eng.runa else { continue };
            let Some(runa) = c.runa(id) else {
                av.push(aviso(Gravedad::Aviso, "runa_desconocida", format!("{nombre}: no conozco la runa {id}."), ranura));
                continue;
            };
            if eng.nivel > max_runa {
                av.push(aviso(
                    Gravedad::Error,
                    "runa_nivel",
                    format!(
                        "{nombre}: una pieza de nivel {} admite runas de nivel {max_runa} como mucho (la de {} es de nivel {}). Cuento nivel {max_runa}.",
                        o.nivel, runa.nombre, eng.nivel
                    ),
                    ranura,
                ));
            }
            if !eng.color.is_empty() && !eng.color.eq_ignore_ascii_case("B") && !eng.color.eq_ignore_ascii_case(&runa.color) {
                av.push(aviso(
                    Gravedad::Error,
                    "runa_color",
                    format!(
                        "{nombre}: la runa {} es de color {} y el engarce es {}.",
                        runa.nombre,
                        color_nombre(&runa.color),
                        color_nombre(&eng.color)
                    ),
                    ranura,
                ));
            }
        }
        for e in &o.efectos {
            if let (Some(n), true) = (e.elementos, e.stat.ends_with("_elem_aleatorio")) {
                let elegidos = pieza.elementos.iter().filter(|x| ELEMENTOS.contains(&normalizar(x).as_str())).count() as u32;
                if elegidos < n.min(4) {
                    let que = if e.stat.starts_with("dom") { "dominio" } else { "resistencia" };
                    av.push(aviso(
                        Gravedad::Info,
                        "elementos_sin_elegir",
                        format!("{nombre}: elige {n} elemento(s) para su {que} en {n} elementos (mientras tanto uso el principal y luego fuego, agua, tierra, aire)."),
                        ranura,
                    ));
                    break;
                }
            }
        }
    }

    // dos manos con segunda mano
    if let Some((arma, true)) = primera {
        if let Some(seg) = build.piezas.iter().find(|p| p.ranura == "SECOND_WEAPON" && !es_copia_de_dos_manos(p, primera)) {
            av.push(aviso(
                Gravedad::Error,
                "dos_manos",
                format!("{} es de dos manos: no puedes llevar además {}.", arma.nombre, seg.nombre),
                Some("SECOND_WEAPON"),
            ));
        }
    }
    for (r, n) in por_ranura {
        if n > 1 {
            av.push(aviso(
                Gravedad::Error,
                "ranura_repetida",
                format!("Hay {n} piezas en {}.", wakfu_modelo::catalogo::ranura_nombre(r)),
                Some(r),
            ));
        }
    }
    if anillos.len() == 2 {
        let (a, b) = (&anillos[0], &anillos[1]);
        let mismo = match (a.1, b.1) {
            (Some(x), Some(y)) => x == y,
            _ => !a.0.nombre.is_empty() && normalizar(&a.0.nombre) == normalizar(&b.0.nombre),
        };
        if mismo {
            av.push(aviso(
                Gravedad::Error,
                "anillo_repetido",
                format!("No puedes llevar dos anillos iguales ({}).", a.0.nombre),
                Some("RIGHT_HAND"),
            ));
        }
    }
    if reliquias.len() > 1 {
        av.push(aviso(
            Gravedad::Error,
            "dos_reliquias",
            format!("Solo puedes llevar una reliquia y hay {}: {}.", reliquias.len(), reliquias.join(", ")),
            None,
        ));
    }
    if epicos.len() > 1 {
        av.push(aviso(
            Gravedad::Error,
            "dos_epicos",
            format!("Solo puedes llevar un objeto épico y hay {}: {}.", epicos.len(), epicos.join(", ")),
            None,
        ));
    }

    // aptitudes
    for rama in aptitudes::ramas(&editor.aptitudes, nivel) {
        if rama.usados > rama.limite {
            av.push(aviso(
                Gravedad::Error,
                "aptitudes_rama",
                format!("{}: usas {} puntos y a nivel {nivel} tienes {}.", rama.nombre, rama.usados, rama.limite),
                None,
            ));
        }
    }
    for (clave, puntos) in &editor.aptitudes {
        match aptitudes::aptitud(clave) {
            Some(a) => {
                if let Some(max) = a.max.filter(|m| puntos > m) {
                    av.push(aviso(
                        Gravedad::Error,
                        "aptitudes_max",
                        format!("{}: como mucho {max} puntos (tienes {puntos}).", a.nombre),
                        None,
                    ));
                }
            }
            None if *puntos > 0 => {
                av.push(aviso(Gravedad::Aviso, "aptitud_desconocida", format!("No conozco la aptitud «{clave}»; no la cuento."), None))
            }
            None => {}
        }
    }

    // sublimaciones
    if let Some(c) = catalogo {
        let mut epicas = 0;
        let mut de_reliquia = 0;
        for s in &build.sublimaciones {
            let Some(sc) = s.id.and_then(|id| c.sublimacion(id)).or_else(|| c.sublimacion_por_nombre(&s.nombre)) else { continue };
            epicas += usize::from(sc.epica);
            de_reliquia += usize::from(sc.reliquia);
            if hay_engarces && !sc.engarces.is_empty() {
                let cumple = build.piezas.iter().any(|p| {
                    let colores: Vec<String> = p.engarces.iter().map(|e| e.color.to_ascii_uppercase()).collect();
                    engarces_cumplen(&colores, &sc.engarces)
                });
                if !cumple {
                    av.push(aviso(
                        Gravedad::Aviso,
                        "sublimacion_engarces",
                        format!("{} pide engarces {} seguidos en una pieza y ninguna los tiene.", sc.nombre, colores_texto(&sc.engarces)),
                        None,
                    ));
                }
            }
        }
        if epicas > 1 {
            av.push(aviso(Gravedad::Error, "sublimaciones_epicas", format!("Solo cabe una sublimación épica y hay {epicas}."), None));
        }
        if de_reliquia > 1 {
            av.push(aviso(
                Gravedad::Error,
                "sublimaciones_reliquia",
                format!("Solo cabe una sublimación de reliquia y hay {de_reliquia}."),
                None,
            ));
        }
    }
    av
}

fn color_nombre(c: &str) -> &'static str {
    match c.to_ascii_uppercase().as_str() {
        "R" => "rojo",
        "V" => "verde",
        "A" => "azul",
        "B" => "blanco",
        _ => "desconocido",
    }
}

fn colores_texto(patron: &str) -> String {
    patron.chars().map(|c| color_nombre(&c.to_string())).collect::<Vec<_>>().join("-")
}

/// Daño estimado de un hechizo con los totales de una build.
///
/// Fórmula (WakfuCalc, «Direct damage», simplificada sin barrera, anticipación ni daño fijo):
///
/// ```text
/// daño = base × (1 + dominios / 100) × posición × (1 + % daños infligidos / 100) × (1 − resistencia % / 100)
/// ```
///
/// - dominios = dominio del elemento (ya incluye el elemental) + melé o distancia + berserker (si
///   estás a ≤ 50 % de PdV) + espalda (si golpeas por la espalda) + objetivo único o zona.
/// - En crítico, la base es la crítica (o base × 1,25) y se suma el Dominio crítico.
/// - posición: 1,25 por la espalda, 1,10 de lado, 1 de frente.
/// - % daños infligidos: el de la build + `danios_extra`; si es menor que −50 se queda en −50.
/// - Media = normal × (1 − p) + crítico × p, con p = golpe crítico (0…100 %).
///
/// La base del hechizo la pone la persona: el catálogo no trae hechizos.
pub fn danio(build: &Build, totales: &Totales, h: &Hechizo) -> Danio {
    let elemento = if !h.elemento.is_empty() {
        normalizar(&h.elemento)
    } else if let Some(e) = build.editor.as_ref().and_then(|e| e.elemento.clone()).filter(|e| ELEMENTOS.contains(&normalizar(e).as_str())) {
        normalizar(&e)
    } else {
        ELEMENTOS.iter().max_by_key(|e| totales.valor(&format!("dom_{e}"))).map(|e| e.to_string()).unwrap_or_else(|| "fuego".into())
    };
    let mut pasos = Vec::new();
    let dom_elem = totales.valor(&format!("dom_{elemento}"));
    let mut dominio = dom_elem;
    let mut partes = vec![format!("{dom_elem} de {elemento}")];
    let (clave_alcance, txt_alcance) = match h.alcance {
        Alcance::Mele => ("dom_mele", "melé"),
        Alcance::Distancia => ("dom_distancia", "distancia"),
    };
    let v = totales.valor(clave_alcance);
    dominio += v;
    partes.push(format!("{v} de {txt_alcance}"));
    let (clave_obj, txt_obj) = if h.zona { ("dom_zona", "zona") } else { ("dom_objetivo_unico", "objetivo único") };
    let v = totales.valor(clave_obj);
    if v != 0 {
        dominio += v;
        partes.push(format!("{v} de {txt_obj}"));
    }
    if h.berserker {
        let v = totales.valor("dom_berserker");
        dominio += v;
        partes.push(format!("{v} berserker"));
    }
    if h.espalda {
        let v = totales.valor("dom_espalda");
        dominio += v;
        partes.push(format!("{v} de espalda"));
    }
    let dom_crit = totales.valor("dom_critico");
    let dominio_critico = dominio + dom_crit;
    pasos.push(format!("Dominios: {} = {dominio} (en crítico, + {dom_crit} de Dominio crítico = {dominio_critico}).", partes.join(" + ")));

    let posicion = if h.espalda {
        MULT_ESPALDA
    } else if h.lado {
        MULT_LADO
    } else {
        1.0
    };
    let mut di = totales.valor("danios_infligidos") as f64 + h.danios_extra;
    if di < -50.0 {
        di = -50.0;
    }
    let res = h.resistencia_objetivo.min(TOPE_RESISTENCIA as f64);
    let base_crit = h.base_critico.unwrap_or(h.base * MULT_CRITICO);
    let comun = posicion * (1.0 + di / 100.0) * (1.0 - res / 100.0);
    let normal = (h.base * (1.0 + dominio as f64 / 100.0) * comun).floor();
    let critico = (base_crit * (1.0 + dominio_critico as f64 / 100.0) * comun).floor();
    let p = (totales.valor("golpe_critico") as f64 / 100.0).clamp(0.0, 1.0);
    let medio = ((normal * (1.0 - p) + critico * p) * 10.0).round() / 10.0;
    pasos.push(format!(
        "Normal: {} × (1 + {dominio}/100) × {posicion} (posición) × (1 + {di}/100) (daños infligidos) × (1 − {res}/100) (resistencia) = {normal}.",
        h.base
    ));
    pasos.push(format!("Crítico: {base_crit} × (1 + {dominio_critico}/100) × {posicion} × (1 + {di}/100) × (1 − {res}/100) = {critico}."));
    pasos.push(format!("Media con {:.0} % de crítico: {normal} × {:.2} + {critico} × {:.2} = {medio}.", p * 100.0, 1.0 - p, p));
    Danio { normal, critico, medio, prob_critico: p, dominio, dominio_critico, danios_infligidos: di, pasos }
}
