//! Reglas y constantes del juego que usa la interfaz: rarezas, elementos, estasis, franjas de nivel,
//! tipos de mazmorra, orden de las listas y el índice de misiones hechas por día.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};

use leptos::prelude::*;
use wakfu_modelo::almacen::{Amigo, Combo, Equipo, Mazmorra, Mision, MisionPasada, Pasada, Personaje, TipoMision};
use wakfu_modelo::builds::Build;

/// Estados de una build ("Objetivo", "En progreso", "Completa").
pub use wakfu_modelo::builds::ESTADOS as ESTADOS_BUILD;

/// Rarezas: (clave del juego, nombre, color).
pub const RAREZAS: [(&str, &str, &str); 8] = [
    ("COMMON", "Común", "#B9C3CC"),
    ("UNCOMMON", "Inusual", "#8FD18F"),
    ("RARE", "Raro", "#5FCF6B"),
    ("MYTHIC", "Mítico", "#F0974A"),
    ("LEGENDARY", "Legendario", "#F2D24C"),
    ("RELIC", "Reliquia", "#E36FD8"),
    ("SOUVENIR", "Recuerdo", "#6FC7F0"),
    ("EPIC", "Épico", "#B57CF2"),
];

/// (nombre, color) de una rareza por su clave; ("", gris) si no se conoce.
pub fn rareza(clave: &str) -> (&'static str, &'static str) {
    RAREZAS.iter().find(|r| r.0 == clave).map(|r| (r.1, r.2)).unwrap_or(("", "#5E7890"))
}

/// Elementos de los hechizos: (nombre, color).
pub const ELEMENTOS: [(&str, &str); 7] = [
    ("fuego", "#F06A3C"),
    ("agua", "#4AA8F0"),
    ("tierra", "#8BB94A"),
    ("aire", "#B28CF0"),
    ("luz", "#F2D24C"),
    ("estasis", "#7C5CBF"),
    ("neutral", "#A0A4AB"),
];

/// Color de un elemento (neutral si no se conoce).
pub fn color_elemento(el: &str) -> &'static str {
    ELEMENTOS.iter().find(|e| e.0 == el).map(|e| e.1).unwrap_or("#A0A4AB")
}

/// Categoría de una estasis y su bono de experiencia y botín (modulado / normal), según Method Wakfu.
#[derive(Clone, Copy, Debug)]
pub struct Estasis {
    pub tramo: &'static str,
    pub modulado: u32,
    pub normal: u32,
}

const ESTASIS: [Estasis; 10] = [
    Estasis { tramo: "Fácil", modulado: 60, normal: 60 },
    Estasis { tramo: "Normal", modulado: 100, normal: 100 },
    Estasis { tramo: "Difícil", modulado: 140, normal: 120 },
    Estasis { tramo: "Difícil", modulado: 250, normal: 160 },
    Estasis { tramo: "Muy difícil", modulado: 400, normal: 188 },
    Estasis { tramo: "Muy difícil", modulado: 550, normal: 200 },
    Estasis { tramo: "Muy difícil", modulado: 600, normal: 205 },
    Estasis { tramo: "Extremo", modulado: 650, normal: 210 },
    Estasis { tramo: "Extremo", modulado: 680, normal: 215 },
    Estasis { tramo: "Extremo", modulado: 710, normal: 220 },
];

/// La estasis 1–10.
pub fn estasis(s: u32) -> Option<&'static Estasis> {
    s.checked_sub(1).and_then(|i| ESTASIS.get(i as usize))
}

/// Color de cada tramo de estasis (para la leyenda).
pub const COLOR_TRAMO: [(&str, &str); 5] =
    [("Fácil", "#7FBF5A"), ("Normal", "#47B3D6"), ("Difícil", "#F2B544"), ("Muy difícil", "#F0974A"), ("Extremo", "#EE5A45")];

/// Color de una estasis (gris si no se anotó).
pub fn color_estasis(s: Option<u32>) -> &'static str {
    s.and_then(estasis).and_then(|e| COLOR_TRAMO.iter().find(|t| t.0 == e.tramo)).map(|t| t.1).unwrap_or("#5E7890")
}

/// Insignia de estasis: «S4», «N S2» (modo normal) o «S?».
#[component]
pub fn InsigniaEstasis(s: Option<u32>, #[prop(optional)] normal: bool) -> impl IntoView {
    view! {
        <span class="sbadge" style=format!("--s:{}", color_estasis(s))>
            {format!("{}S{}", if normal { "N " } else { "" }, s.map(|s| s.to_string()).unwrap_or("?".into()))}
        </span>
    }
}

/// Franjas de 15 niveles en que salen los objetos y las mazmorras (la primera empieza en 1).
pub const FRANJAS: [(u32, u32); 16] = [
    (1, 20),
    (21, 35),
    (36, 50),
    (51, 65),
    (66, 80),
    (81, 95),
    (96, 110),
    (111, 125),
    (126, 140),
    (141, 155),
    (156, 170),
    (171, 185),
    (186, 200),
    (201, 215),
    (216, 230),
    (231, 245),
];

/// Franja de un nivel (`None` sin nivel; por encima de 245, la última).
pub fn franja_de(nivel: Option<u32>) -> Option<usize> {
    let n = nivel.filter(|n| *n > 0)?;
    if n > 245 {
        return Some(FRANJAS.len() - 1);
    }
    FRANJAS.iter().position(|&(a, b)| n >= a && n <= b)
}

/// «Nv. 126–140» o «Sin nivel».
pub fn etiqueta_franja(f: Option<usize>) -> String {
    match f.and_then(|i| FRANJAS.get(i)) {
        Some((a, b)) => format!("Nv. {a}–{b}"),
        None => "Sin nivel".into(),
    }
}

/// Tipos de mazmorra: (clave, nombre).
pub const TIPOS_MAZMORRA: [(&str, &str); 4] =
    [("mazmorra", "Mazmorra"), ("torre", "Torre Mineral"), ("mision", "De misión"), ("evento", "De evento")];

fn rango_tipo(t: &str) -> u32 {
    match t {
        "mision" => 1,
        "evento" => 2,
        _ => 0,
    }
}

/// Quita tildes, pasa a minúsculas y recorta: para buscar y comparar nombres.
pub fn norm(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// Compara textos como `localeCompare` en español (sin distinguir tildes ni mayúsculas).
pub fn comparar_texto(a: &str, b: &str) -> Ordering {
    norm(a).cmp(&norm(b)).then_with(|| a.cmp(b))
}

/// Orden de las mazmorras: primero las normales y torres, luego las de misión y las de evento; dentro,
/// por nivel (sin nivel al final) y nombre.
pub fn orden_mazmorra(a: &Mazmorra, b: &Mazmorra) -> Ordering {
    rango_tipo(&a.tipo)
        .cmp(&rango_tipo(&b.tipo))
        .then(a.nivel.unwrap_or(999).cmp(&b.nivel.unwrap_or(999)))
        .then_with(|| comparar_texto(&a.nombre, &b.nombre))
}

/// Lo que se ordena por `orden` y luego por nombre.
pub trait Ordenable {
    fn orden(&self) -> f64;
    fn nombre(&self) -> &str;
}

macro_rules! ordenable {
    ($($t:ty),*) => { $(impl Ordenable for $t {
        fn orden(&self) -> f64 { self.orden }
        fn nombre(&self) -> &str { &self.nombre }
    })* };
}
ordenable!(Personaje, Equipo, Amigo, Mision, Combo, Build, Mazmorra);

/// Orden por `orden` y nombre (para `sort_by`).
pub fn por_orden<T: Ordenable>(a: &T, b: &T) -> Ordering {
    a.orden().partial_cmp(&b.orden()).unwrap_or(Ordering::Equal).then_with(|| comparar_texto(a.nombre(), b.nombre()))
}

/// Qué misiones hizo un personaje un día, según las pasadas.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiaPersonaje {
    /// cazas Modulox: franja → pasada
    pub modulox: BTreeMap<usize, Pasada>,
    /// lágrimas cobradas: (pasada, cuántas)
    pub lagrimas: Vec<(Pasada, u32)>,
    /// misiones propias: id de misión → pasada
    pub propias: BTreeMap<String, Pasada>,
}

impl DiaPersonaje {
    /// Lágrimas cobradas ese día.
    pub fn total_lagrimas(&self) -> u32 {
        self.lagrimas.iter().map(|(_, n)| n).sum()
    }
}

/// Personajes de una pasada; las muy antiguas guardaban un equipo en vez de personajes.
pub fn personajes_pasada(p: &Pasada, equipos: &[Equipo]) -> Vec<String> {
    if p.personajes.is_empty() {
        if let Some(e) = p.equipo_id.as_ref().and_then(|id| equipos.iter().find(|e| &e.id == id)) {
            return e.personajes();
        }
    }
    p.personajes.clone()
}

/// Personajes para los que cuenta una misión de una pasada (los suyos o todos los de la pasada).
pub fn personajes_mision(m: &MisionPasada, p: &Pasada, equipos: &[Equipo]) -> Vec<String> {
    let todos = personajes_pasada(p, equipos);
    match &m.personajes {
        Some(l) => l.iter().filter(|c| todos.contains(c)).cloned().collect(),
        None => todos,
    }
}

/// Índice de las misiones hechas por cada personaje cada día (sale de las pasadas).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IndiceMisiones {
    dias: HashMap<String, HashMap<String, DiaPersonaje>>,
    vacio: DiaPersonaje,
}

impl IndiceMisiones {
    pub fn nuevo(pasadas: &[Pasada], equipos: &[Equipo]) -> Self {
        let mut dias: HashMap<String, HashMap<String, DiaPersonaje>> = HashMap::new();
        for p in pasadas {
            for m in &p.misiones {
                for cid in personajes_mision(m, p, equipos) {
                    let dia = dias.entry(p.fecha.clone()).or_default().entry(cid).or_default();
                    match m.tipo {
                        TipoMision::Modulox => {
                            if let Some(f) = m.franja.map(|f| f as usize).filter(|f| *f < FRANJAS.len()) {
                                dia.modulox.insert(f, p.clone());
                            }
                        }
                        TipoMision::Lagrimas => dia.lagrimas.push((p.clone(), m.lagrimas.unwrap_or(0))),
                        TipoMision::Propia => {
                            if let Some(q) = &m.mision_id {
                                dia.propias.insert(q.clone(), p.clone());
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        IndiceMisiones { dias, vacio: DiaPersonaje::default() }
    }

    /// Lo de un personaje un día (vacío si no hizo nada).
    pub fn de(&self, fecha: &str, personaje: &str) -> &DiaPersonaje {
        self.dias.get(fecha).and_then(|d| d.get(personaje)).unwrap_or(&self.vacio)
    }

    /// Todos los días con algo: fecha → personaje → lo hecho.
    pub fn dias(&self) -> impl Iterator<Item = (&String, &HashMap<String, DiaPersonaje>)> {
        self.dias.iter()
    }
}
