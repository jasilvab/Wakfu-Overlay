//! Catálogo de objetos del juego: objetos, características, ranuras, tipos, runas y sublimaciones.
//!
//! Lo genera `wakfu-tools descargar --solo catalogo` a partir de los datos públicos del juego
//! (`https://wakfu.cdn.ankama.com/gamedata/<versión>/items.json`, `actions.json`…) y lo lee
//! `wakfu-catalogo` desde `data/catalogo/catalogo.json`. El archivo usa claves cortas para pesar
//! poco (ver design/contratos-builds.md, sección 1); estos son los tipos ya cargados, con nombres
//! claros, que viajan entre el back y la interfaz.

use serde::{Deserialize, Serialize};

/// Rarezas del juego en el orden de su número (0…7): (clave, nombre en español).
pub const RAREZAS: [(&str, &str); 8] = [
    ("COMMON", "Común"),
    ("UNCOMMON", "Inusual"),
    ("RARE", "Raro"),
    ("MYTHIC", "Mítico"),
    ("LEGENDARY", "Legendario"),
    ("RELIC", "Reliquia"),
    ("SOUVENIR", "Recuerdo"),
    ("EPIC", "Épico"),
];

/// Clave de rareza a partir de su número en los datos del juego.
pub fn rareza_clave(n: u8) -> &'static str {
    RAREZAS.get(n as usize).map(|r| r.0).unwrap_or("COMMON")
}

/// Número de rareza a partir de su clave (acepta también las variantes de Wakfuli: MYTHICAL, MEMORY).
pub fn rareza_numero(clave: &str) -> Option<u8> {
    let c = match clave.trim().to_ascii_uppercase().as_str() {
        "MYTHICAL" => "MYTHIC".to_string(),
        "MEMORY" => "SOUVENIR".to_string(),
        otra => otra.to_string(),
    };
    RAREZAS.iter().position(|r| r.0 == c).map(|p| p as u8)
}

/// Elementos, en el orden del juego (el de los dominios «en N elementos»).
pub const ELEMENTOS: [&str; 4] = ["fuego", "agua", "tierra", "aire"];

/// Ranuras del personaje en el orden en que se dibujan: (clave, nombre, posición del juego).
///
/// La posición es el número interno de la ranura en el juego; lo usan las runas
/// (`doubleBonusPosition`) para decir en qué ranuras su efecto se duplica.
pub const RANURAS: [(&str, &str, Option<u32>); 15] = [
    ("HEAD", "Casco", Some(0)),
    ("NECK", "Amuleto", Some(4)),
    ("CHEST", "Coraza", Some(5)),
    ("LEFT_HAND", "Anillo izq.", Some(7)),
    ("RIGHT_HAND", "Anillo der.", Some(8)),
    ("LEGS", "Botas", Some(12)),
    ("BACK", "Capa", Some(13)),
    ("SHOULDERS", "Hombreras", Some(3)),
    ("BELT", "Cinturón", Some(10)),
    ("FIRST_WEAPON", "Arma", Some(15)),
    ("SECOND_WEAPON", "Segunda mano", Some(16)),
    ("ACCESSORY", "Emblema", None),
    ("PET", "Mascota", None),
    ("COSTUME", "Traje", None),
    ("MOUNT", "Montura", None),
];

/// Nombre en español de una ranura (o la clave si no se conoce).
pub fn ranura_nombre(clave: &str) -> String {
    RANURAS.iter().find(|r| r.0 == clave).map(|r| r.1.to_string()).unwrap_or_else(|| clave.to_string())
}

/// Características que conoce la app: (clave, nombre en español, es porcentaje).
///
/// Es la lista maestra (y su orden de dibujo). El catálogo trae los nombres sacados de
/// `actions.json` para las que salen en los objetos; las demás (las que dan las aptitudes, las
/// derivadas) solo están aquí.
pub const STATS_CONOCIDOS: &[(&str, &str, bool)] = &[
    ("pv", "PdV", false),
    ("pa", "PA", false),
    ("pm", "PM", false),
    ("pw", "PW", false),
    ("alcance", "Alcance", false),
    ("control", "Control", false),
    ("dom_elemental", "Dominio elemental", false),
    ("dom_fuego", "Dominio de fuego", false),
    ("dom_agua", "Dominio de agua", false),
    ("dom_tierra", "Dominio de tierra", false),
    ("dom_aire", "Dominio de aire", false),
    ("dom_elem_aleatorio", "Dominio en N elementos", false),
    ("dom_mele", "Dominio de melé", false),
    ("dom_distancia", "Dominio distancia", false),
    ("dom_berserker", "Dominio berserker", false),
    ("dom_critico", "Dominio crítico", false),
    ("dom_espalda", "Dominio espalda", false),
    ("dom_cura", "Dominio cura", false),
    ("dom_objetivo_unico", "Dominio objetivo único", false),
    ("dom_zona", "Dominio zona", false),
    ("golpe_critico", "Golpe crítico", true),
    ("anticipacion", "Anticipación", true),
    ("danios_infligidos", "Daños infligidos", true),
    ("curas_realizadas", "Curas realizadas", true),
    ("curas_recibidas", "Curas recibidas", true),
    ("res_elemental", "Resistencia elemental", false),
    ("res_fuego", "Resistencia al fuego", false),
    ("res_agua", "Resistencia al agua", false),
    ("res_tierra", "Resistencia a la tierra", false),
    ("res_aire", "Resistencia al aire", false),
    ("res_elem_aleatorio", "Resistencia en N elementos", false),
    ("res_critica", "Resistencia crítica", false),
    ("res_espalda", "Resistencia por la espalda", false),
    ("res_fuego_pct", "Resistencia al fuego (%)", true),
    ("res_agua_pct", "Resistencia al agua (%)", true),
    ("res_tierra_pct", "Resistencia a la tierra (%)", true),
    ("res_aire_pct", "Resistencia al aire (%)", true),
    ("iniciativa", "Iniciativa", false),
    ("placaje", "Placaje", false),
    ("esquiva", "Esquiva", false),
    ("voluntad", "Voluntad", false),
    ("armadura_dada", "Armadura dada", true),
    ("armadura_recibida", "Armadura recibida", true),
    ("pct_pv", "PdV (%)", true),
    ("pct_armadura", "PdV en armadura (%)", true),
    ("barrera", "Barrera", false),
    ("sabiduria", "Sabiduría", false),
    ("prospeccion", "Prospección", false),
];

/// Nombre y porcentaje de una característica conocida.
pub fn stat_conocido(clave: &str) -> Option<(&'static str, bool)> {
    STATS_CONOCIDOS.iter().find(|s| s.0 == clave).map(|s| (s.1, s.2))
}

/// Una ranura del personaje.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Ranura {
    /// HEAD, NECK, CHEST, LEFT_HAND, RIGHT_HAND, LEGS, BACK, SHOULDERS, BELT, FIRST_WEAPON,
    /// SECOND_WEAPON, ACCESSORY, PET, COSTUME, MOUNT
    pub clave: String,
    /// "Casco", "Anillo izq."…
    pub nombre: String,
}

/// Un tipo de objeto (Botas, Espada de dos manos…).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Tipo {
    pub id: u32,
    pub nombre: String,
    /// ranuras donde se puede poner (los anillos: LEFT_HAND y RIGHT_HAND)
    pub ranuras: Vec<String>,
    /// arma de dos manos: ocupa también SECOND_WEAPON
    pub dos_manos: bool,
}

/// Una característica (lo que sale en los efectos y en los totales).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Stat {
    /// "pv", "dom_fuego", "golpe_critico"…
    pub clave: String,
    pub nombre: String,
    /// se muestra con % ("Golpe crítico 20 %")
    pub pct: bool,
}

/// Un efecto de un objeto ya calculado a su nivel.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Efecto {
    /// clave de la característica ("pv", "dom_elem_aleatorio"…)
    pub stat: String,
    /// valor (negativo si resta)
    pub valor: i32,
    /// para "dom_elem_aleatorio" / "res_elem_aleatorio": en cuántos elementos (a elegir)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub elementos: Option<u32>,
}

/// Un objeto equipable del juego.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Objeto {
    /// id del objeto en el juego
    pub id: u32,
    /// nombre en español (el del juego)
    pub nombre: String,
    pub nivel: u32,
    /// COMMON…EPIC (ver [`RAREZAS`])
    pub rareza: String,
    /// id del tipo (ver [`Tipo`])
    pub tipo: u32,
    /// imagen: assets/img/objetos/<gfx>.png (wo://localhost/img/objetos/<gfx>.png)
    pub gfx: Option<u32>,
    /// id del conjunto, si pertenece a uno
    pub conjunto: Option<u32>,
    /// efectos que son una característica
    pub efectos: Vec<Efecto>,
    /// efectos que no son una característica, en texto (estados, oficios…)
    pub textos: Vec<String>,
    /// número máximo de engarces (0 si no admite runas)
    pub engarces_max: u32,
    /// los efectos crecen con el nivel del objeto (mascotas, monturas…): están calculados a nivel 50
    pub escala: bool,
    /// el juego lo oculta de su enciclopedia (objetos de evento, de prueba…)
    pub oculto: bool,
}

/// Lo que devuelve una búsqueda: lo justo para dibujar la lista.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct ObjetoResumen {
    pub id: u32,
    pub nombre: String,
    pub nivel: u32,
    /// COMMON…EPIC
    pub rareza: String,
    pub tipo: u32,
    pub tipo_nombre: String,
    /// ranuras donde se puede poner
    pub ranuras: Vec<String>,
    pub gfx: Option<u32>,
    pub efectos: Vec<Efecto>,
    /// si se ordenó por una característica: su valor en este objeto
    pub valor_orden: Option<i32>,
}

/// Una runa (se engarza en una pieza).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Runa {
    /// id del objeto runa en el juego
    pub id: u32,
    pub nombre: String,
    /// característica que da
    pub stat: String,
    /// "R" rojo, "V" verde, "A" azul
    pub color: String,
    /// valor por nivel de runa: `valores[n - 1]` es el del nivel n (1…11)
    pub valores: Vec<i32>,
    /// ranuras donde su efecto se duplica
    pub doble: Vec<String>,
    pub gfx: Option<u32>,
}

/// Una sublimación del catálogo (pergamino que se aplica a una pieza con ciertos engarces).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct SublimacionCatalogo {
    pub id: u32,
    /// "Congelación III"
    pub nombre: String,
    /// COMMON…EPIC
    pub rareza: String,
    pub gfx: Option<u32>,
    /// colores de engarce que pide, en orden y seguidos ("AAV"); vacío para épicas y reliquias
    pub engarces: String,
    /// sublimación épica (va en el hueco épico; una por build)
    pub epica: bool,
    /// sublimación reliquia (va en el hueco reliquia; una por build)
    pub reliquia: bool,
    /// estado que aplica (id del juego)
    pub estado: u32,
    /// nivel del estado (I, II, III…)
    pub nivel: u32,
    /// "Congelación (nivel 3)": los datos públicos solo dan el nombre del estado, no sus efectos
    pub texto: String,
}

/// Un conjunto de objetos.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Conjunto {
    pub id: u32,
    /// los datos públicos no traen el nombre: es el del primer objeto del conjunto
    pub nombre: String,
    pub objetos: Vec<u32>,
}

/// Cómo ordenar una búsqueda.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Orden {
    /// por nivel (y luego por nombre)
    #[default]
    Nivel,
    /// por nombre
    Nombre,
    /// por el valor de una característica (clave de [`Stat`]); para los dominios y resistencias de
    /// un elemento cuenta también el elemental y el «en N elementos»
    Stat(String),
}

/// Valor mínimo de una característica en un filtro.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct MinimoStat {
    /// clave de [`Stat`] ("dom_fuego")
    pub stat: String,
    pub min: i32,
}

/// Filtro de búsqueda en el catálogo. Todo es opcional: el filtro vacío lo devuelve todo (hasta `limite`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Filtro {
    /// texto en el nombre (sin distinguir tildes ni mayúsculas; todas las palabras deben estar)
    pub texto: String,
    /// solo los que van en esta ranura (HEAD, LEFT_HAND…)
    pub ranura: Option<String>,
    /// solo este tipo de objeto
    pub tipo: Option<u32>,
    /// solo estos tipos (cualquiera de ellos: «espada o daga»); vacío = todos. Se suma a `tipo`.
    pub tipos: Vec<u32>,
    pub nivel_min: Option<u32>,
    pub nivel_max: Option<u32>,
    /// solo estas rarezas (COMMON…EPIC); vacío = todas
    pub rarezas: Vec<String>,
    /// deben tener todas estas características (con valor > 0)
    pub con_stat: Vec<String>,
    /// valor mínimo de algunas características («dominio de fuego ≥ 300»)
    pub minimos: Vec<MinimoStat>,
    /// `con_stat` y `minimos` estrictos: para "dom_fuego" cuenta solo el dominio de fuego propio (sin
    /// el elemental ni el «en N elementos»)
    pub estricto: bool,
    pub orden: Orden,
    /// de mayor a menor
    pub descendente: bool,
    /// máximo de resultados (por defecto 200)
    pub limite: Option<usize>,
    /// incluir los objetos que el juego oculta de su enciclopedia
    pub incluir_ocultos: bool,
}

/// ¿Hay catálogo y de qué versión?
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct EstadoCatalogo {
    pub hay: bool,
    /// versión del juego de los datos ("1.93.1.62")
    pub version: Option<String>,
    /// fecha en que se generó ("2026-11-12")
    pub generado: Option<String>,
    pub objetos: usize,
    pub runas: usize,
    pub sublimaciones: usize,
}
