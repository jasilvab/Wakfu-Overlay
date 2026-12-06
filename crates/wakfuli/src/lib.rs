//! Importar UNA build pública de Wakfuli (wakfuli.com) a partir de su enlace.
//!
//! Usa la misma API que la propia página de Wakfuli usa para mostrar una build
//! (`https://api.wakfuli.com/api/v2/builds/<uuid>`): **una sola petición GET por build y solo
//! cuando la persona lo pide**. No recorre listados ni descarga el sitio: los términos de Wakfuli
//! prohíben «hacer scraping de sus datos a gran escala por medios automáticos», así que esto se
//! limita a lo que harías abriendo la build en el navegador. Nunca toca el juego.
//!
//! - [`importar`]: enlace → [`Build`] (sin guardar; guardar es cosa del almacén).
//! - [`normalizar`]: respuesta de la API (o el JSON que ya imprimía el importador antiguo) → [`Build`].
//! - [`completar_con_catalogo`]: rellena `id`/`gfx` de las piezas y sublimaciones que no los traigan.
//!
//! Porta el importador de la versión Python anterior y `parseWakfuli` de la app HTML antigua, con estas
//! mejoras: las rarezas de Wakfuli `MYTHICAL`/`MEMORY` se pasan a las del juego (`MYTHIC`/`SOUVENIR`);
//! el arma de dos manos que Wakfuli repite en la segunda mano se guarda una sola vez; se guardan el
//! id y la imagen de cada pieza (Wakfuli los trae), los elementos elegidos para los «en N elementos»
//! (el orden de `masteriesSlots`) y los puntos de aptitud (`subAptitudes`, ver [`APTITUDES_WAKFULI`]).
//! Las runas no se importan: Wakfuli las da con un id propio (`runeDataID`) sin correspondencia publicada.

use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use serde_json::{json, Map, Value};
use wakfu_catalogo::Catalogo;
use wakfu_modelo::builds::{Build, EditorBuild, Pieza, Sublimacion, TotalWakfuli};
use wakfu_modelo::catalogo::{ranura_nombre, rareza_clave, rareza_numero};

pub const API: &str = "https://api.wakfuli.com/api/v2/builds/";
const USER_AGENT: &str = "WakfuOverlay/0.3 (importador personal: una build a peticion del usuario)";

/// Clase en Wakfuli → nombre en el cliente en español.
pub const CLASES: &[(&str, &str)] = &[
    ("feca", "Feca"),
    ("osamodas", "Osamodas"),
    ("enutrof", "Anutrof"),
    ("sram", "Sram"),
    ("xelor", "Xelor"),
    ("ecaflip", "Zurcarák"),
    ("eniripsa", "Aniripsa"),
    ("iop", "Yopuka"),
    ("cra", "Ocra"),
    ("sadida", "Sadida"),
    ("sacrier", "Sacrógrito"),
    ("sacrieur", "Sacrógrito"),
    ("pandawa", "Pandawa"),
    ("rogue", "Tymador"),
    ("roublard", "Tymador"),
    ("zobal", "Zobal"),
    ("masqueraider", "Zobal"),
    ("ouginak", "Uginak"),
    ("steamer", "Steamer"),
    ("foggernaut", "Steamer"),
    ("eliotrope", "Selatrop"),
    ("huppermage", "Hipermago"),
];

/// Ranuras que no son del juego base y solo trae Wakfuli.
const RANURAS_EXTRA: &[(&str, &str)] = &[("AURA", "Aura"), ("RUN", "Carrera")];

/// `subAptitudes[].id` de Wakfuli → clave de aptitud de wakfu-builds.
///
/// Deducido de una build pública real (nivel 245): los ids de cada rama (`aptitudeID` 0…4) salen
/// en el mismo orden que las aptitudes del juego, y los puntos cuadran con sus topes (10 en
/// Resistencia elemental de Intelecto, 40 en Dominio de melé, 20 en Iniciativa, Voluntad,
/// Anticipación, Resistencia por la espalda y crítica; 1 en cada mayor). Los mayores 38 y 39 no
/// tienen equivalente conocido y no se importan.
pub const APTITUDES_WAKFULI: &[(u32, &str)] = &[
    (1, "intelecto.pct_pv"),
    (16, "intelecto.res_elemental"),
    (17, "intelecto.barrera"),
    (27, "intelecto.curas_recibidas"),
    (36, "intelecto.pct_armadura"),
    (23, "fuerza.dom_elemental"),
    (26, "fuerza.dom_mele"),
    (30, "fuerza.dom_distancia"),
    (31, "fuerza.pv"),
    (18, "agilidad.placaje"),
    (19, "agilidad.esquiva"),
    (20, "agilidad.iniciativa"),
    (21, "agilidad.placaje_esquiva"),
    (37, "agilidad.voluntad"),
    (9, "suerte.golpe_critico"),
    (10, "suerte.anticipacion"),
    (11, "suerte.dom_critico"),
    (12, "suerte.dom_espalda"),
    (13, "suerte.dom_berserker"),
    (14, "suerte.dom_cura"),
    (15, "suerte.res_espalda"),
    (34, "suerte.res_critica"),
    (2, "mayor.pa"),
    (3, "mayor.pm_dominio"),
    (4, "mayor.alcance_dominio"),
    (5, "mayor.pw"),
    (6, "mayor.control_dominio"),
    (8, "mayor.danios_infligidos"),
    (35, "mayor.res_elemental"),
];

/// Icono de `masteriesSlots` → elemento.
const ICONOS_ELEMENTO: &[(&str, &str)] =
    &[("DMG_FIRE_PERCENT", "fuego"), ("DMG_WATER_PERCENT", "agua"), ("DMG_EARTH_PERCENT", "tierra"), ("DMG_AIR_PERCENT", "aire")];

#[derive(Debug)]
pub enum Error {
    /// el enlace no tiene el identificador (uuid) de la build
    EnlaceSinId,
    /// la build no existe o es privada
    NoExiste,
    Red(String),
    Formato(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::EnlaceSinId => write!(
                f,
                "No encuentro el identificador de la build en ese enlace. Debe parecerse a https://wakfuli.com/builder/0dd86739-207f-40c7-b701-4c2e4e9d94fa"
            ),
            Error::NoExiste => write!(f, "Wakfuli dice que esa build no existe o no es pública."),
            Error::Red(e) => write!(f, "No pude conectar con Wakfuli: {e}"),
            Error::Formato(e) => write!(f, "No reconozco los datos de la build: {e}"),
        }
    }
}

impl std::error::Error for Error {}

/// Identificador (uuid, en minúsculas) de la build en un enlace cualquiera de Wakfuli.
pub fn uuid_de(enlace: &str) -> Result<String, Error> {
    let s = enlace.as_bytes();
    let grupos = [8, 4, 4, 4, 12];
    let largo = 36;
    if s.len() < largo {
        return Err(Error::EnlaceSinId);
    }
    'inicio: for i in 0..=s.len() - largo {
        let cand = &s[i..i + largo];
        let mut p = 0;
        for (g, n) in grupos.iter().enumerate() {
            if !cand[p..p + n].iter().all(u8::is_ascii_hexdigit) {
                continue 'inicio;
            }
            p += n;
            if g < 4 {
                if cand[p] != b'-' {
                    continue 'inicio;
                }
                p += 1;
            }
        }
        return Ok(String::from_utf8_lossy(cand).to_ascii_lowercase());
    }
    Err(Error::EnlaceSinId)
}

/// UNA petición GET a la API pública de Wakfuli. Devuelve el JSON tal cual.
pub fn descargar(enlace: &str) -> Result<Value, Error> {
    let uuid = uuid_de(enlace)?;
    let agente = ureq::AgentBuilder::new().timeout(Duration::from_secs(15)).user_agent(USER_AGENT).build();
    let r = agente.get(&format!("{API}{uuid}")).set("Accept", "application/json").set("Accept-Language", "es").call();
    match r {
        Ok(resp) => resp.into_json::<Value>().map_err(|e| Error::Formato(e.to_string())),
        Err(ureq::Error::Status(403 | 404, _)) => Err(Error::NoExiste),
        Err(ureq::Error::Status(c, _)) => Err(Error::Red(format!("respuesta {c}"))),
        Err(e) => Err(Error::Red(e.to_string())),
    }
}

/// Descarga una build de Wakfuli y la convierte (sin catálogo: `id`/`gfx` vienen de Wakfuli).
pub fn importar(enlace: &str) -> Result<Build, Error> {
    importar_con(enlace, None)
}

/// Igual que [`importar`] y, con catálogo, rellena `id`/`gfx` que falten.
pub fn importar_con(enlace: &str, catalogo: Option<&Catalogo>) -> Result<Build, Error> {
    let raw = descargar(enlace)?;
    let mut b = normalizar(&raw, Some(enlace))?;
    completar_con_catalogo(&mut b, catalogo);
    Ok(b)
}

fn texto(v: Option<&Value>) -> String {
    v.and_then(Value::as_str).unwrap_or("").to_string()
}

fn entero(v: Option<&Value>) -> Option<u32> {
    match v? {
        Value::Number(n) => n.as_f64().filter(|n| *n >= 0.0).map(|n| n as u32),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

/// Rareza de Wakfuli → clave del juego (MYTHICAL → MYTHIC, MEMORY → SOUVENIR). Si no se conoce, tal cual.
pub fn rareza(r: &str) -> String {
    rareza_numero(r).map(|n| rareza_clave(n).to_string()).unwrap_or_else(|| r.trim().to_string())
}

/// Clase en español.
pub fn clase(c: &str) -> String {
    let l = c.trim().to_lowercase();
    if let Some((_, es)) = CLASES.iter().find(|(k, _)| *k == l) {
        return es.to_string();
    }
    let mut ch = l.chars();
    ch.next().map(|p| p.to_uppercase().collect::<String>() + ch.as_str()).unwrap_or_default()
}

/// Etiqueta de un efecto sin el número del principio (" 625 PdV" → "PdV").
fn etiqueta(formato: &str, tipo: &str) -> String {
    let t = formato.trim();
    let sin_num = t.trim_start_matches(|c: char| c.is_ascii_digit() || c == '-' || c == '.' || c == ',');
    let sin_num = if sin_num.len() == t.len() { t } else { sin_num.trim_start().trim_start_matches('%').trim() };
    if sin_num.is_empty() {
        if tipo.is_empty() {
            "?".into()
        } else {
            tipo.into()
        }
    } else {
        sin_num.to_string()
    }
}

/// Cómo se consigue un objeto según Wakfuli: `{ "how": [...], "mobs": {método: [nombres]}, "frag": [{name, qty}] }`.
pub fn obtencion(it: &Value) -> Value {
    let acq = it.get("acquisition_data").cloned().unwrap_or(Value::Null);
    let mut mobs = Map::new();
    if let Some(m) = acq.get("monsters").and_then(Value::as_object) {
        for (tipo, lista) in m {
            let mut nombres: Vec<String> = Vec::new();
            for n in lista.as_array().into_iter().flatten().filter_map(|x| x.get("name").and_then(Value::as_str)) {
                if !n.is_empty() && !nombres.iter().any(|x| x == n) {
                    nombres.push(n.to_string());
                }
            }
            if !nombres.is_empty() {
                mobs.insert(tipo.clone(), json!(nombres));
            }
        }
    }
    let frag: Vec<Value> = acq
        .get("fragments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|f| json!({"name": f.get("name").and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or("?"), "qty": f.get("quantity").cloned().unwrap_or(Value::Null)}))
        .collect();
    let how = it.get("acquisition_method").and_then(Value::as_array).cloned().unwrap_or_default();
    json!({"how": how, "mobs": mobs, "frag": frag})
}

/// Convierte la respuesta de la API de Wakfuli (con o sin el envoltorio `data`) en una build.
/// Acepta también el formato de la app antigua (`{"source": "wakfuli", "items": [...]}`).
pub fn normalizar(raw: &Value, enlace: Option<&str>) -> Result<Build, Error> {
    if raw.get("source").and_then(Value::as_str) == Some("wakfuli") && raw.get("items").is_some_and(Value::is_array) {
        let mut b: Build = serde_json::from_value(raw.clone()).map_err(|e| Error::Formato(e.to_string()))?;
        b.piezas.iter_mut().for_each(|p| p.rareza = rareza(&p.rareza));
        b.sublimaciones.iter_mut().for_each(|s| s.rareza = rareza(&s.rareza));
        return Ok(b);
    }
    let d = raw.get("data").unwrap_or(raw);
    let equipos = d.get("equipments").and_then(Value::as_array).ok_or_else(|| Error::Formato("no tiene equipo («equipments»)".into()))?;

    // orden de elementos de la build (para los «en N elementos»)
    let orden_elementos: Vec<String> = d
        .get("masteriesSlots")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|m| m.get("icon").and_then(Value::as_str))
        .filter_map(|i| ICONOS_ELEMENTO.iter().find(|(k, _)| *k == i).map(|(_, e)| e.to_string()))
        .collect();

    let mut piezas: Vec<Pieza> = Vec::new();
    let mut totales: Vec<(String, f64)> = Vec::new();
    let primera_arma = id_primera_arma(equipos);
    for eq in equipos {
        let Some(it) = eq.get("item").filter(|i| i.is_object()) else { continue };
        let ranura = texto(eq.get("data").and_then(|x| x.get("id")));
        let id = entero(it.get("id")).or_else(|| entero(eq.get("itemId")));
        // Wakfuli repite el arma de dos manos en la segunda mano: se guarda una vez
        if ranura == "SECOND_WEAPON" && id.is_some() && id == primera_arma {
            continue;
        }
        let mut efectos = Vec::new();
        let mut n_elementos = 0u32;
        for e in it.get("effects").and_then(Value::as_array).into_iter().flatten() {
            let t = texto(e.get("format")).trim().to_string();
            if t.is_empty() || t.contains('{') {
                continue;
            }
            if let Some(v) = e.get("value").and_then(Value::as_f64) {
                let lab = etiqueta(&t, &texto(e.get("type")));
                match totales.iter_mut().find(|(k, _)| *k == lab) {
                    Some((_, acc)) => *acc += v,
                    None => totales.push((lab, v)),
                }
            }
            if let Some(n) = entero(e.get("elementCount")) {
                n_elementos = n_elementos.max(n);
            }
            efectos.push(t);
        }
        let nombre_ranura =
            RANURAS_EXTRA.iter().find(|(k, _)| *k == ranura).map(|(_, n)| n.to_string()).unwrap_or_else(|| ranura_nombre(&ranura));
        piezas.push(Pieza {
            ranura: ranura.clone(),
            ranura_nombre: nombre_ranura,
            nombre: it.get("name").and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or("?").to_string(),
            nivel: entero(it.get("level")),
            rareza: rareza(&texto(it.get("rarity"))),
            tengo: false,
            efectos,
            enlace: texto(it.get("encyclopedia_link")),
            obtencion: Some(obtencion(it)),
            id,
            gfx: entero(it.get("image_id")),
            elementos: orden_elementos.iter().take(n_elementos as usize).cloned().collect(),
            engarces: Vec::new(),
        });
    }

    let sublimaciones = d
        .get("sublimations")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let sd = s.get("sublimationData").filter(|x| x.is_object())?;
            Some(Sublimacion {
                nombre: sd.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()).unwrap_or("?").to_string(),
                rareza: rareza(&texto(sd.get("rarity"))),
                tengo: false,
                id: entero(sd.get("id")).or_else(|| entero(s.get("sublimationDataID"))),
                obtencion: Some(obtencion(sd)),
            })
        })
        .collect();

    let mut aptitudes = BTreeMap::new();
    for a in d.get("subAptitudes").and_then(Value::as_array).into_iter().flatten() {
        let (Some(id), Some(rango)) = (entero(a.get("id")), entero(a.get("rank"))) else { continue };
        if rango == 0 {
            continue;
        }
        if let Some((_, clave)) = APTITUDES_WAKFULI.iter().find(|(i, _)| *i == id) {
            aptitudes.insert(clave.to_string(), rango);
        }
    }
    let editor = if aptitudes.is_empty() && orden_elementos.is_empty() {
        None
    } else {
        Some(EditorBuild { aptitudes, elemento: orden_elementos.first().cloned(), ..Default::default() })
    };

    totales.sort_by(|a, b| b.1.abs().partial_cmp(&a.1.abs()).unwrap_or(std::cmp::Ordering::Equal));
    let uuid = d.get("uuid").and_then(Value::as_str).map(String::from).or_else(|| enlace.and_then(|e| uuid_de(e).ok())).unwrap_or_default();
    let url = match enlace {
        Some(e) if !e.trim().is_empty() => e.trim().to_string(),
        _ if !uuid.is_empty() => format!("https://wakfuli.com/builder/{uuid}"),
        _ => String::new(),
    };
    let autor = texto(d.get("user").and_then(|u| u.get("username")));
    Ok(Build {
        nombre: d.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()).unwrap_or("Build de Wakfuli").to_string(),
        clase: clase(&texto(d.get("characterClass"))),
        nivel: entero(d.get("level")),
        estado: "Objetivo".into(),
        url,
        origen: Some("wakfuli".into()),
        uuid: (!uuid.is_empty()).then_some(uuid),
        autor: (!autor.is_empty()).then_some(autor),
        version: Some(texto(d.get("version"))).filter(|v| !v.is_empty()),
        piezas,
        sublimaciones,
        totales_wakfuli: totales.into_iter().map(|(nombre, valor)| TotalWakfuli { nombre, valor }).collect(),
        editor,
        ..Default::default()
    })
}

fn id_primera_arma(equipos: &[Value]) -> Option<u32> {
    equipos
        .iter()
        .find(|e| e.get("data").and_then(|d| d.get("id")).and_then(Value::as_str) == Some("FIRST_WEAPON"))
        .and_then(|e| e.get("item").and_then(|i| entero(i.get("id"))).or_else(|| entero(e.get("itemId"))))
}

/// Rellena `id`/`gfx` de las piezas (por nombre + nivel + rareza) y el `id` de las sublimaciones
/// (por nombre) que no los traigan. Sin catálogo no hace nada.
pub fn completar_con_catalogo(build: &mut Build, catalogo: Option<&Catalogo>) {
    let Some(c) = catalogo else { return };
    for p in &mut build.piezas {
        let encontrado = match p.id.and_then(|id| c.objeto(id)) {
            Some(o) => Some(o),
            None => c.buscar_pieza(&p.nombre, p.nivel, &p.rareza),
        };
        if let Some(o) = encontrado {
            if p.id.is_none() || c.objeto(p.id.unwrap_or(0)).is_none() {
                p.id = Some(o.id);
            }
            if p.gfx.is_none() {
                p.gfx = o.gfx;
            }
        }
    }
    for s in &mut build.sublimaciones {
        if s.id.is_none() {
            s.id = c.sublimacion_por_nombre(&s.nombre).map(|x| x.id);
        }
    }
}
