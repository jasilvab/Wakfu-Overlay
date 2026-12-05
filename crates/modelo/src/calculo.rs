//! Totales calculados de una build (los calcula `wakfu-builds`), avisos de validación y daño estimado.

use serde::{Deserialize, Serialize};

/// De dónde sale cada parte de una característica.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(default)]
pub struct Desglose {
    /// lo que tiene el personaje por su nivel (PdV 50 + 10 × nivel, 6 PA, 3 PM, 6 PW, 3 % crítico)
    pub base: i64,
    /// puntos de aptitud (incluye lo que suma el % de PdV de Intelecto)
    pub aptitudes: i64,
    /// efectos de las piezas
    pub equipo: i64,
    /// runas engarzadas
    pub runas: i64,
    /// sublimaciones (solo lo que se introduzca a mano: los datos públicos no traen sus efectos)
    pub sublimaciones: i64,
    /// bonos de conjunto (los datos públicos actuales no traen ninguno)
    pub conjuntos: i64,
}

impl Desglose {
    pub fn suma(&self) -> i64 {
        self.base + self.aptitudes + self.equipo + self.runas + self.sublimaciones + self.conjuntos
    }
}

/// Una característica final de la build.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct TotalStat {
    /// clave (ver `catalogo::STATS_CONOCIDOS`)
    pub clave: String,
    pub nombre: String,
    pub pct: bool,
    /// valor final (con topes aplicados: crítico ≤ 100 %, resistencia ≤ 90 %…)
    pub total: i64,
    pub desglose: Desglose,
    /// se calcula a partir de otras (p. ej. "res_fuego_pct"); su desglose va vacío
    pub derivado: bool,
}

/// Puntos de aptitud usados en una rama.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct RamaAptitudes {
    /// "intelecto", "fuerza", "agilidad", "suerte", "mayor"
    pub rama: String,
    pub nombre: String,
    pub usados: u32,
    /// puntos disponibles al nivel de la build
    pub limite: u32,
}

/// Definición de una aptitud (para dibujar el editor de aptitudes).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct DefAptitud {
    /// clave que usa `EditorBuild.aptitudes`: "rama.caracteristica" (p. ej. "fuerza.dom_mele")
    pub clave: String,
    pub rama: String,
    pub nombre: String,
    /// qué da cada punto ("+8 Dominio de melé")
    pub efecto: String,
    /// máximo de puntos en esta aptitud (None = sin tope, solo el de la rama)
    pub max: Option<u32>,
}

/// Gravedad de un aviso de validación.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Gravedad {
    /// la build no se puede llevar así en el juego
    Error,
    /// probablemente es un descuido
    #[default]
    Aviso,
    /// información (p. ej. una pieza que no está en el catálogo)
    Info,
}

/// Un aviso sobre la build («dos reliquias», «pieza de nivel mayor que el personaje»…).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct AvisoValidacion {
    pub gravedad: Gravedad,
    /// identificador estable: "dos_reliquias", "dos_epicos", "nivel_pieza", "anillo_repetido",
    /// "dos_manos", "ranura_incorrecta", "sin_catalogo", "aptitudes_rama", "aptitudes_max",
    /// "aptitud_desconocida", "engarces_max", "runa_nivel", "runa_color", "runa_desconocida",
    /// "elementos_sin_elegir", "sublimacion_engarces", "sublimaciones_epicas", "sublimaciones_reliquia"
    pub codigo: String,
    /// texto para la persona
    pub texto: String,
    /// ranura de la pieza afectada, si es de una pieza
    pub ranura: Option<String>,
}

/// Totales calculados de una build.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Totales {
    /// nivel usado en el cálculo (el de la build; 245 si no tiene)
    pub nivel: u32,
    /// características en el orden de `catalogo::STATS_CONOCIDOS` (solo las que no son 0, salvo las principales)
    pub stats: Vec<TotalStat>,
    pub aptitudes: Vec<RamaAptitudes>,
    pub avisos: Vec<AvisoValidacion>,
    /// elementos usados para los «en N elementos», por ranura ("HEAD" → ["fuego", "agua"])
    pub elementos: Vec<(String, Vec<String>)>,
}

impl Totales {
    pub fn stat(&self, clave: &str) -> Option<&TotalStat> {
        self.stats.iter().find(|s| s.clave == clave)
    }

    /// Valor final de una característica (0 si no está).
    pub fn valor(&self, clave: &str) -> i64 {
        self.stat(clave).map(|s| s.total).unwrap_or(0)
    }
}

/// Alcance del hechizo para el daño: melé (1–2 casillas) o distancia (3 o más).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Alcance {
    #[default]
    Mele,
    Distancia,
}

/// Datos del hechizo para el daño estimado (los pone la persona: el catálogo no trae hechizos).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Hechizo {
    /// daño base del hechizo, sin crítico (el que pone su descripción al nivel actual)
    pub base: f64,
    /// daño base en crítico; si es None se usa base × 1,25
    pub base_critico: Option<f64>,
    /// "fuego", "agua", "tierra" o "aire"; vacío = el elemento de la build (`EditorBuild.elemento`)
    pub elemento: String,
    pub alcance: Alcance,
    /// golpe por la espalda (×1,25 y suma Dominio espalda)
    pub espalda: bool,
    /// golpe de lado (×1,10)
    pub lado: bool,
    /// estás a 50 % de PdV o menos (suma Dominio berserker)
    pub berserker: bool,
    /// hechizo de zona (suma Dominio zona) en vez de objetivo único (suma Dominio objetivo único)
    pub zona: bool,
    /// resistencia del objetivo en % (0…90)
    pub resistencia_objetivo: f64,
    /// % de daños infligidos que no salen en la build (estados, pasivas…)
    pub danios_extra: f64,
}

/// Resultado del daño estimado.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Danio {
    /// golpe normal
    pub normal: f64,
    /// golpe crítico
    pub critico: f64,
    /// media teniendo en cuenta la probabilidad de crítico
    pub medio: f64,
    /// probabilidad de crítico usada (0…1)
    pub prob_critico: f64,
    /// suma de dominios que cuentan en el golpe normal
    pub dominio: i64,
    /// suma de dominios en crítico (los de arriba + Dominio crítico)
    pub dominio_critico: i64,
    /// % de daños infligidos usado
    pub danios_infligidos: f64,
    /// la cuenta explicada paso a paso, en español
    pub pasos: Vec<String>,
}
