//! Una build: equipo objetivo de un personaje (hecha en el editor o importada de Wakfuli).
//!
//! Los nombres de los campos en inglés de los `alias` son los de la versión anterior de la app
//! (la página HTML), para poder importar lo que ya tenías.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Estados posibles de una build.
pub const ESTADOS: [&str; 3] = ["Objetivo", "En progreso", "Completa"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Build {
    pub id: String,
    #[serde(alias = "name")]
    pub nombre: String,
    /// clase en español ("Ocra", "Zurcarák"…)
    #[serde(alias = "cls")]
    pub clase: String,
    #[serde(alias = "level")]
    pub nivel: Option<u32>,
    /// personaje al que está asignada (None = solo en la biblioteca)
    #[serde(alias = "charId")]
    pub personaje_id: Option<String>,
    /// "Objetivo" | "En progreso" | "Completa"
    #[serde(alias = "status")]
    pub estado: String,
    pub url: String,
    #[serde(alias = "notes")]
    pub notas: String,
    #[serde(alias = "order")]
    pub orden: f64,
    /// características objetivo además de las del equipo
    #[serde(alias = "stats")]
    pub objetivos: Vec<StatObjetivo>,
    /// "wakfuli" si se importó de Wakfuli; "editor" si se hizo en el editor
    #[serde(alias = "source")]
    pub origen: Option<String>,
    pub uuid: Option<String>,
    #[serde(alias = "author")]
    pub autor: Option<String>,
    /// versión del juego de la build (la de Wakfuli o la del catálogo)
    #[serde(alias = "version")]
    pub version: Option<String>,
    #[serde(alias = "items")]
    pub piezas: Vec<Pieza>,
    #[serde(alias = "sublimations")]
    pub sublimaciones: Vec<Sublimacion>,
    /// totales que traía Wakfuli (el editor calcula los suyos con wakfu-builds)
    #[serde(alias = "totals")]
    pub totales_wakfuli: Vec<TotalWakfuli>,
    /// datos propios del editor de builds
    pub editor: Option<EditorBuild>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct StatObjetivo {
    #[serde(alias = "k")]
    pub nombre: String,
    #[serde(alias = "v")]
    pub valor: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct TotalWakfuli {
    #[serde(alias = "label")]
    pub nombre: String,
    #[serde(alias = "value")]
    pub valor: f64,
}

/// Una pieza del equipo de la build.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Pieza {
    /// clave de la ranura: HEAD, NECK, CHEST, LEFT_HAND, RIGHT_HAND, LEGS, BACK, SHOULDERS, BELT,
    /// FIRST_WEAPON, SECOND_WEAPON, ACCESSORY, PET, COSTUME, MOUNT
    #[serde(alias = "slot")]
    pub ranura: String,
    #[serde(alias = "slotName")]
    pub ranura_nombre: String,
    /// nombre en español, tal como sale en el juego (con él se reconoce en el botín)
    #[serde(alias = "name")]
    pub nombre: String,
    #[serde(alias = "level")]
    pub nivel: Option<u32>,
    /// COMMON, UNCOMMON, RARE, MYTHIC, LEGENDARY, RELIC, SOUVENIR, EPIC
    #[serde(alias = "rarity")]
    pub rareza: String,
    /// ¿ya la tienes?
    #[serde(alias = "have")]
    pub tengo: bool,
    /// efectos en texto (de Wakfuli); el editor usa los del catálogo
    #[serde(alias = "effects")]
    pub efectos: Vec<String>,
    #[serde(alias = "link")]
    pub enlace: String,
    /// cómo se consigue según Wakfuli (métodos, monstruos, fragmentos), tal cual
    #[serde(alias = "src")]
    pub obtencion: Option<serde_json::Value>,
    /// id del objeto en el juego (catálogo)
    pub id: Option<u32>,
    /// imagen: assets/img/objetos/<gfx>.png
    #[serde(alias = "g")]
    pub gfx: Option<u32>,
    /// elementos elegidos para los dominios/resistencias "en N elementos"
    #[serde(alias = "elems")]
    pub elementos: Vec<String>,
    pub engarces: Vec<Engarce>,
}

/// Un engarce de una pieza y la runa que lleva.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Engarce {
    /// "R" rojo, "V" verde, "A" azul, "B" blanco (comodín)
    pub color: String,
    /// id de la runa en el catálogo (None = vacío)
    pub runa: Option<u32>,
    /// nivel de la runa
    pub nivel: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Sublimacion {
    #[serde(alias = "name")]
    pub nombre: String,
    #[serde(alias = "rarity")]
    pub rareza: String,
    #[serde(alias = "have")]
    pub tengo: bool,
    pub id: Option<u32>,
    #[serde(alias = "src")]
    pub obtencion: Option<serde_json::Value>,
}

/// Lo que solo usa el editor de builds.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct EditorBuild {
    /// puntos de aptitud: "rama.característica" → puntos (las claves las define wakfu-builds)
    pub aptitudes: BTreeMap<String, u32>,
    /// para el cálculo de daño: elemento principal y opciones
    pub elemento: Option<String>,
    pub opciones: BTreeMap<String, serde_json::Value>,
}

impl Build {
    /// ¿La build sigue buscando piezas? (no está completa)
    pub fn activa(&self) -> bool {
        self.estado != "Completa"
    }
}
