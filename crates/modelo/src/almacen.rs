//! Lo que guardas tú en la app: personajes, combos, equipos, amigos, mazmorras, pasadas, misiones,
//! lágrimas, combates guardados… y lo que propone el detector de pasadas.
//!
//! Los nombres en inglés de los `alias` son los de la versión anterior de la app (la página HTML,
//! que guardaba cada colección en `~/.config/wakfu-overlay/datos/<colección>.json`), para poder
//! importar lo que ya tenías. Al guardar siempre se escriben los nombres en español.
//!
//! Las builds son [`crate::builds::Build`] y los avisos de botín [`crate::botin::Aviso`].

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

// ───────────────────────── colecciones ─────────────────────────

/// Cada colección de la base de datos (una tabla por colección).
///
/// En JSON va en snake_case: `"personajes"`, `"logs_vistos"`…
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Coleccion {
    /// [`Personaje`]
    Personajes,
    /// [`crate::builds::Build`]
    Builds,
    /// [`Combo`]
    Combos,
    /// [`Equipo`]
    Equipos,
    /// [`Amigo`]
    Amigos,
    /// [`Mazmorra`]
    Mazmorras,
    /// [`Pasada`]
    Pasadas,
    /// [`Mision`] (misiones propias)
    Misiones,
    /// [`Diario`]
    Diario,
    /// [`Semanal`]
    Semanal,
    /// [`OgrestMes`]
    Ogrest,
    /// [`CombateGuardado`]
    Combates,
    /// [`LogVisto`]
    LogsVistos,
    /// [`crate::botin::Aviso`]
    Avisos,
}

impl Coleccion {
    pub const TODAS: [Coleccion; 14] = [
        Coleccion::Personajes,
        Coleccion::Builds,
        Coleccion::Combos,
        Coleccion::Equipos,
        Coleccion::Amigos,
        Coleccion::Mazmorras,
        Coleccion::Pasadas,
        Coleccion::Misiones,
        Coleccion::Diario,
        Coleccion::Semanal,
        Coleccion::Ogrest,
        Coleccion::Combates,
        Coleccion::LogsVistos,
        Coleccion::Avisos,
    ];

    /// Nombre de la colección (y de su tabla): `"personajes"`, `"logs_vistos"`…
    pub fn nombre(self) -> &'static str {
        match self {
            Coleccion::Personajes => "personajes",
            Coleccion::Builds => "builds",
            Coleccion::Combos => "combos",
            Coleccion::Equipos => "equipos",
            Coleccion::Amigos => "amigos",
            Coleccion::Mazmorras => "mazmorras",
            Coleccion::Pasadas => "pasadas",
            Coleccion::Misiones => "misiones",
            Coleccion::Diario => "diario",
            Coleccion::Semanal => "semanal",
            Coleccion::Ogrest => "ogrest",
            Coleccion::Combates => "combates",
            Coleccion::LogsVistos => "logs_vistos",
            Coleccion::Avisos => "avisos",
        }
    }

    /// Nombre de la colección en la app anterior (archivo `datos/<nombre>.json`), si existía.
    pub fn nombre_antiguo(self) -> Option<&'static str> {
        Some(match self {
            Coleccion::Personajes => "chars",
            Coleccion::Builds => "builds",
            Coleccion::Combos => "combos",
            Coleccion::Equipos => "groups",
            Coleccion::Amigos => "friends",
            Coleccion::Mazmorras => "dungeons",
            Coleccion::Pasadas => "runs",
            Coleccion::Misiones => "quests",
            Coleccion::Diario => "daily",
            Coleccion::Semanal => "weekly",
            Coleccion::Ogrest => "ogrest",
            Coleccion::Combates => "fights",
            Coleccion::LogsVistos => "logseen",
            Coleccion::Avisos => return None,
        })
    }

    /// Acepta el nombre nuevo o el antiguo (`"personajes"` o `"chars"`).
    pub fn desde_nombre(nombre: &str) -> Option<Coleccion> {
        let n = nombre.trim();
        Coleccion::TODAS.into_iter().find(|c| c.nombre() == n || c.nombre_antiguo() == Some(n))
    }
}

// ───────────────────────── constantes del juego ─────────────────────────

/// Roles de un personaje.
pub const ROLES: [&str; 7] = ["Tanque", "Curas", "DPS distancia", "DPS melé", "Apoyo", "Colocador", "Otro"];

/// Tipos de mazmorra (campo [`Mazmorra::tipo`]).
pub const TIPOS_MAZMORRA: [&str; 4] = ["mazmorra", "torre", "mision", "evento"];

/// Franjas de la caza Modulox de Mod'Ule, de 15 en 15 niveles («Caza de los jefes, 96 a 110»).
/// [`MisionPasada::franja`] es la posición en esta lista (0 = 6–20).
pub const FRANJAS_MODULOX: [(u32, u32); 16] = [
    (6, 20),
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

/// Franja Modulox (posición en [`FRANJAS_MODULOX`]) de un nivel; por encima de 245, la última.
pub fn franja_modulox(nivel: u32) -> Option<usize> {
    if nivel > 245 {
        return Some(FRANJAS_MODULOX.len() - 1);
    }
    FRANJAS_MODULOX.iter().position(|&(a, b)| nivel >= a && nivel <= b)
}

// ───────────────────────── entidades ─────────────────────────

/// Un personaje de una de tus cuentas.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Personaje {
    pub id: String,
    #[serde(alias = "name", deserialize_with = "flexible::texto")]
    pub nombre: String,
    /// clase en español ("Ocra", "Zurcarák"…)
    #[serde(alias = "cls", deserialize_with = "flexible::texto")]
    pub clase: String,
    #[serde(alias = "level", deserialize_with = "flexible::entero")]
    pub nivel: u32,
    /// uno de [`ROLES`]
    #[serde(alias = "role", deserialize_with = "flexible::texto")]
    pub rol: String,
    /// 1 o 2
    #[serde(alias = "account", deserialize_with = "flexible::entero")]
    pub cuenta: u32,
    #[serde(alias = "notes", deserialize_with = "flexible::texto")]
    pub notas: String,
    #[serde(alias = "order", deserialize_with = "flexible::real")]
    pub orden: f64,
}

/// Una secuencia de hechizos guardada para un personaje.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Combo {
    pub id: String,
    #[serde(alias = "charId", deserialize_with = "flexible::opcion_texto")]
    pub personaje_id: Option<String>,
    #[serde(alias = "name", deserialize_with = "flexible::texto")]
    pub nombre: String,
    /// hechizos en orden
    #[serde(alias = "steps")]
    pub pasos: Vec<String>,
    #[serde(alias = "notes", deserialize_with = "flexible::texto")]
    pub notas: String,
    /// "manual" o "log" (sacado de un combate)
    #[serde(alias = "source", deserialize_with = "flexible::texto")]
    pub origen: String,
    #[serde(alias = "order", deserialize_with = "flexible::real")]
    pub orden: f64,
}

/// Prefijo de los amigos en [`Equipo::miembros`].
pub const PREFIJO_AMIGO: &str = "f:";

/// Un equipo: combinación guardada de personajes (de cualquier cuenta) y amigos.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Equipo {
    pub id: String,
    #[serde(alias = "name", deserialize_with = "flexible::texto")]
    pub nombre: String,
    /// ids de personaje; los amigos van como `"f:<id del amigo>"`
    #[serde(alias = "members")]
    pub miembros: Vec<String>,
    #[serde(alias = "notes", deserialize_with = "flexible::texto")]
    pub notas: String,
    #[serde(alias = "order", deserialize_with = "flexible::real")]
    pub orden: f64,
}

/// Nombre que usaba la app anterior para los equipos.
pub type Grupo = Equipo;

impl Equipo {
    /// Ids de los personajes (sin los amigos).
    pub fn personajes(&self) -> Vec<String> {
        self.miembros.iter().filter(|m| !m.starts_with(PREFIJO_AMIGO)).cloned().collect()
    }
    /// Ids de los amigos (sin el prefijo `f:`).
    pub fn amigos(&self) -> Vec<String> {
        self.miembros.iter().filter_map(|m| m.strip_prefix(PREFIJO_AMIGO)).map(str::to_string).collect()
    }
}

/// Un amigo (personaje de otra persona) con quien juegas.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Amigo {
    pub id: String,
    #[serde(alias = "name", deserialize_with = "flexible::texto")]
    pub nombre: String,
    #[serde(alias = "cls", deserialize_with = "flexible::opcion_texto")]
    pub clase: Option<String>,
    #[serde(alias = "level", deserialize_with = "flexible::opcion_entero")]
    pub nivel: Option<u32>,
    #[serde(alias = "notes", deserialize_with = "flexible::texto")]
    pub notas: String,
    #[serde(alias = "order", deserialize_with = "flexible::real")]
    pub orden: f64,
}

/// Una mazmorra del catálogo (o añadida por ti).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Mazmorra {
    pub id: String,
    /// nombre en español
    #[serde(alias = "name", deserialize_with = "flexible::texto")]
    pub nombre: String,
    #[serde(alias = "nameFr", deserialize_with = "flexible::opcion_texto")]
    pub nombre_fr: Option<String>,
    /// de dónde sale el nombre en español: "llave", "familia" o "aprox"
    #[serde(alias = "src", deserialize_with = "flexible::opcion_texto")]
    pub origen_nombre: Option<String>,
    #[serde(alias = "level", deserialize_with = "flexible::opcion_entero")]
    pub nivel: Option<u32>,
    /// uno de [`TIPOS_MAZMORRA`]
    #[serde(alias = "kind", deserialize_with = "flexible::texto")]
    pub tipo: String,
    #[serde(alias = "zone", deserialize_with = "flexible::texto")]
    pub zona: String,
    /// ¿tiene estelas?
    #[serde(alias = "steles")]
    pub estelas: bool,
    /// jefes anotados (como salen en el combate o en Wakfuli); con ellos se reconoce la mazmorra
    #[serde(alias = "bosses")]
    pub jefes: Vec<String>,
    /// trozos del nombre de sus monstruos ("eskualo"): reconocen la mazmorra por la familia
    #[serde(alias = "match")]
    pub coincidencias: Vec<String>,
    /// viene del catálogo `data/mazmorras.json`
    #[serde(alias = "catalog")]
    pub catalogo: bool,
    #[serde(alias = "notes", deserialize_with = "flexible::texto")]
    pub notas: String,
    #[serde(alias = "order", deserialize_with = "flexible::real")]
    pub orden: f64,
    /// solo para leer datos antiguos (un único jefe); al guardar pasa a `jefes` y queda vacío
    #[serde(alias = "boss", deserialize_with = "flexible::opcion_texto", skip_serializing_if = "Option::is_none")]
    pub jefe_antiguo: Option<String>,
}

impl Mazmorra {
    /// Pasa el jefe antiguo a `jefes`, quita jefes repetidos y pone el tipo por defecto.
    pub fn normalizar(&mut self) {
        if let Some(j) = self.jefe_antiguo.take() {
            let j = j.trim().to_string();
            if !j.is_empty() && !self.jefes.iter().any(|x| x == &j) {
                self.jefes.push(j);
            }
        }
        let mut vistos = Vec::new();
        self.jefes.retain(|j| {
            let t = j.trim().to_string();
            if t.is_empty() || vistos.contains(&t) {
                return false;
            }
            vistos.push(t);
            true
        });
        if self.tipo.is_empty() {
            self.tipo = "mazmorra".into();
        }
    }
}

/// Tipo de una misión para la que contó una pasada.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TipoMision {
    /// caza Modulox (con `franja`)
    Modulox,
    /// recuperación de lágrimas de Ogrest (con `lagrimas` por personaje)
    Lagrimas,
    /// una misión propia (con `mision_id`)
    #[serde(alias = "quest")]
    Propia,
    Farmeo,
    /// estelas o ranking
    Estelas,
    /// cualquier otro valor desconocido
    #[default]
    #[serde(other)]
    Otra,
}

/// Una misión para la que contó una pasada.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct MisionPasada {
    #[serde(alias = "type")]
    pub tipo: TipoMision,
    /// caza Modulox: posición en [`FRANJAS_MODULOX`]; None = según el nivel de la mazmorra
    #[serde(alias = "bracket", deserialize_with = "flexible::opcion_entero")]
    pub franja: Option<u32>,
    /// lágrimas: cuántas por personaje
    #[serde(alias = "tears", deserialize_with = "flexible::opcion_entero")]
    pub lagrimas: Option<u32>,
    /// misión propia: id en `misiones`
    #[serde(alias = "questId", deserialize_with = "flexible::opcion_texto")]
    pub mision_id: Option<String>,
    /// para qué personajes cuenta (modulox, lágrimas, propia); None = todos los de la pasada
    #[serde(alias = "chars")]
    pub personajes: Option<Vec<String>>,
}

/// Una pasada de mazmorra (o solo una misión): quién fue, qué día y para qué contó.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Pasada {
    pub id: String,
    /// "AAAA-MM-DD"
    #[serde(alias = "date", deserialize_with = "flexible::texto")]
    pub fecha: String,
    /// None = sin mazmorra (solo la misión)
    #[serde(alias = "dungeonId", deserialize_with = "flexible::opcion_texto")]
    pub mazmorra_id: Option<String>,
    /// ids de tus personajes
    #[serde(alias = "chars")]
    pub personajes: Vec<String>,
    /// ids de amigos
    #[serde(alias = "friends")]
    pub amigos: Vec<String>,
    /// solo en pasadas muy antiguas: guardaban el equipo en vez de los personajes
    #[serde(alias = "groupId", deserialize_with = "flexible::opcion_texto")]
    pub equipo_id: Option<String>,
    #[serde(alias = "missions")]
    pub misiones: Vec<MisionPasada>,
    /// "modulado" o "normal"
    #[serde(alias = "mode", deserialize_with = "flexible::texto")]
    pub modo: String,
    /// 1–10; None = sin anotar
    #[serde(alias = "stasis", deserialize_with = "flexible::opcion_entero")]
    pub estasis: Option<u32>,
    /// estelas activadas (0–4)
    #[serde(alias = "steles", deserialize_with = "flexible::entero")]
    pub estelas: u32,
    /// "victoria" o "derrota"
    #[serde(alias = "result", deserialize_with = "flexible::texto")]
    pub resultado: String,
    #[serde(alias = "notes", deserialize_with = "flexible::texto")]
    pub notas: String,
}

impl Pasada {
    /// Personajes de la misión: los suyos (filtrados a los de la pasada) o todos los de la pasada.
    pub fn personajes_de(&self, m: &MisionPasada) -> Vec<String> {
        match &m.personajes {
            Some(l) => l.iter().filter(|c| self.personajes.contains(c)).cloned().collect(),
            None => self.personajes.clone(),
        }
    }
}

/// Frecuencias de una misión propia (campo [`Mision::frecuencia`]).
pub const FRECUENCIAS: [&str; 3] = ["diaria", "semanal", "unica"];

/// Una misión propia (diaria, semanal o de una sola vez).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Mision {
    pub id: String,
    #[serde(alias = "name", deserialize_with = "flexible::texto")]
    pub nombre: String,
    /// "diaria", "semanal" o "unica"
    #[serde(alias = "freq", deserialize_with = "flexible::texto")]
    pub frecuencia: String,
    #[serde(alias = "notes", deserialize_with = "flexible::texto")]
    pub notas: String,
    /// solo las de una vez: id de personaje → hecha
    #[serde(alias = "done")]
    pub hecha: BTreeMap<String, bool>,
    #[serde(alias = "order", deserialize_with = "flexible::real")]
    pub orden: f64,
}

/// Lo marcado un día. El id es la fecha ("2026-11-11").
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Diario {
    pub id: String,
    #[serde(alias = "date", deserialize_with = "flexible::texto")]
    pub fecha: String,
    /// semana ISO ("2026-W45")
    #[serde(alias = "week", deserialize_with = "flexible::texto")]
    pub semana: String,
    /// jefe de hoy de cada franja Modulox: "b<franja>" → id de mazmorra
    #[serde(alias = "modTarget")]
    pub jefe_modulox: BTreeMap<String, String>,
    /// misiones propias diarias marcadas a mano: id de misión → id de personaje → hecha
    #[serde(alias = "custom")]
    pub propias: BTreeMap<String, BTreeMap<String, bool>>,
    /// marcas de una versión antigua de la app (id de personaje → "b<franja>" → hecha); solo se conservan
    #[serde(alias = "modulox")]
    pub modulox_antiguo: BTreeMap<String, BTreeMap<String, bool>>,
}

/// Lo marcado una semana. El id es la semana ISO ("2026-W45").
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Semanal {
    pub id: String,
    #[serde(alias = "week", deserialize_with = "flexible::texto")]
    pub semana: String,
    /// misiones propias semanales marcadas a mano: id de misión → id de personaje → hecha
    #[serde(alias = "custom")]
    pub propias: BTreeMap<String, BTreeMap<String, bool>>,
}

/// Lágrimas de Ogrest de un mes. El id es el mes ("2026-11").
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct OgrestMes {
    pub id: String,
    #[serde(alias = "month", deserialize_with = "flexible::texto")]
    pub mes: String,
    /// ¿el servidor calmó a Ogrest este mes?
    #[serde(alias = "calm")]
    pub calmado: bool,
    /// desde qué día ("AAAA-MM-DD")
    #[serde(alias = "since", deserialize_with = "flexible::opcion_texto")]
    pub desde: Option<String>,
    /// objetivo de lágrimas del mes
    #[serde(alias = "goal", deserialize_with = "flexible::entero")]
    pub objetivo: u32,
}

/// Un combate guardado en la app (formato de la colección antigua `fights`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct CombateGuardado {
    pub id: String,
    /// fightId del juego
    #[serde(alias = "fightId", deserialize_with = "flexible::texto")]
    pub combate_id: String,
    /// número de combate en el historial
    #[serde(alias = "n", deserialize_with = "flexible::entero")]
    pub numero: u32,
    /// tal como se guardó ("11 nov")
    #[serde(alias = "date", deserialize_with = "flexible::texto")]
    pub fecha: String,
    /// "03:14"
    #[serde(alias = "time", deserialize_with = "flexible::texto")]
    pub hora: String,
    /// "1:07"
    #[serde(alias = "dur", deserialize_with = "flexible::texto")]
    pub duracion: String,
    /// resumen de los enemigos ("Eskualos")
    #[serde(alias = "enemies", deserialize_with = "flexible::texto")]
    pub enemigos: String,
    /// equipo o cuenta ("Cuenta 1")
    #[serde(alias = "group", deserialize_with = "flexible::texto")]
    pub grupo: String,
    #[serde(alias = "tabs")]
    pub pestanas: PestanasCombate,
}

/// Las cuatro pestañas del medidor de un combate guardado.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct PestanasCombate {
    pub dano: Vec<FilaMedidor>,
    pub curas: Vec<FilaMedidor>,
    pub armadura: Vec<FilaMedidor>,
    pub tanqueo: Vec<FilaMedidor>,
}

/// Una fila del medidor: un personaje (o monstruo) y su total.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct FilaMedidor {
    #[serde(alias = "name", deserialize_with = "flexible::texto")]
    pub nombre: String,
    #[serde(alias = "cls", deserialize_with = "flexible::texto")]
    pub clase: String,
    #[serde(alias = "v", deserialize_with = "flexible::entero_i64")]
    pub valor: i64,
    #[serde(alias = "turns", deserialize_with = "flexible::entero")]
    pub turnos: u32,
    #[serde(alias = "spells")]
    pub hechizos: Vec<HechizoMedidor>,
}

/// Un hechizo de una fila del medidor. En JSON es una lista:
/// `[nombre, valor, elemento, golpes, críticos]`, p. ej. `["Flecha Explosiva", 5957, "fuego", 4, 2]`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct HechizoMedidor(pub String, pub i64, pub String, pub u32, pub u32);

/// Estado de una propuesta del detector que ya revisaste.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum EstadoVisto {
    /// la guardaste como pasada
    #[default]
    Confirmada,
    Descartada,
}

/// Una propuesta del detector que ya revisaste (para no volver a proponerla).
/// El id es la clave de la propuesta ([`PropuestaPasada::clave`]).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct LogVisto {
    pub id: String,
    #[serde(alias = "status")]
    pub estado: EstadoVisto,
    /// pasada que se guardó al confirmarla
    #[serde(alias = "runId", deserialize_with = "flexible::opcion_texto")]
    pub pasada_id: Option<String>,
    /// día de la propuesta ("AAAA-MM-DD")
    #[serde(alias = "date", deserialize_with = "flexible::texto")]
    pub fecha: String,
}

// ───────────────────────── detector de pasadas ─────────────────────────

/// Qué propone el detector.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TipoPropuesta {
    /// una pasada de mazmorra (uno o varios combates seguidos del mismo equipo)
    #[default]
    Pasada,
    /// la misión «Recolección de lágrimas» entregada (sin combate)
    Mision,
}

/// Un aliado de un combate leído del log.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct AliadoDetectado {
    pub nombre: String,
    /// número de clase del juego (breed)
    pub raza: i32,
}

/// Caza Modulox activa durante un combate (según las misiones empezadas ese día).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct CazaDetectada {
    pub min: Option<u32>,
    pub max: Option<u32>,
    pub jefe: Option<String>,
    /// ¿el jefe de la caza estaba en este combate?
    pub en_combate: bool,
}

/// Un combate leído del log por el detector de pasadas.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct CombateDetectado {
    /// fightId del juego
    pub combate_id: String,
    /// "AAAA-MM-DD" (deducida de la fecha del archivo)
    pub fecha: String,
    /// "HH:MM"
    pub inicio: String,
    pub fin: String,
    pub aliados: Vec<AliadoDetectado>,
    pub monstruos: Vec<String>,
    /// botín que importa (lágrimas, fichas, cofres): objeto → cantidad
    pub botin: BTreeMap<String, u32>,
    pub caza: Option<CazaDetectada>,
}

/// Una cantidad de un objeto.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct BotinDetectado {
    pub objeto: String,
    pub cantidad: u32,
}

/// Una pasada propuesta a partir de los logs. Tú la confirmas (con cambios) o la descartas.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct PropuestaPasada {
    /// clave estable: "f:<fightId del último combate>" o "q:<fecha>T<hora>:<misión>"
    pub clave: String,
    pub tipo: TipoPropuesta,
    /// "AAAA-MM-DD"
    pub fecha: String,
    /// "HH:MM"
    pub inicio: String,
    pub fin: String,
    /// ids de tus personajes que estaban
    pub personajes: Vec<String>,
    /// ids de tus amigos que estaban
    pub amigos: Vec<String>,
    /// nombres de quienes estaban y no son ni tus personajes ni tus amigos
    pub otros: Vec<String>,
    /// los combates (salas) que forman la pasada
    pub combates: Vec<CombateDetectado>,
    /// mazmorra reconocida
    pub mazmorra_id: Option<String>,
    pub mazmorra: Option<String>,
    pub nivel_mazmorra: Option<u32>,
    /// jefe reconocido (por la mazmorra o por la caza Modulox)
    pub jefe: Option<String>,
    /// lágrimas de Ogrest que cayeron en total
    pub lagrimas: u32,
    /// fichas Modulox que cayeron
    pub fichas: Vec<BotinDetectado>,
    pub caza: Option<CazaDetectada>,
    /// por qué se reconoció así (para enseñarlo)
    pub motivos: Vec<String>,
    /// misiones que encajan
    pub misiones: Vec<MisionPasada>,
    /// avisos para la persona
    pub notas: Vec<String>,
    /// id de una pasada ya registrada que parece esta
    pub ya_registrada: Option<String>,
    /// si ya la revisaste: confirmada o descartada (None = pendiente)
    pub visto: Option<EstadoVisto>,
    /// la pasada lista para revisar y guardar
    pub borrador: Pasada,
}

/// Un personaje que subió de nivel según los logs.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct SubidaNivel {
    pub personaje_id: String,
    pub nombre: String,
    pub nivel_actual: u32,
    pub nivel_nuevo: u32,
}

/// Todo lo que saca el detector de una lectura de los logs.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Deteccion {
    /// cuándo se leyó ("AAAA-MM-DD HH:MM")
    pub leido: String,
    /// combates con aliados encontrados en los logs
    pub combates_leidos: usize,
    /// de más reciente a más antigua; incluye las ya revisadas (mira `visto`)
    pub propuestas: Vec<PropuestaPasada>,
    /// combates sin jefe, mazmorra ni botín de misión, que no se proponen
    pub sin_proponer: usize,
    pub subidas_nivel: Vec<SubidaNivel>,
}

/// Lo que hay que guardar al confirmar una propuesta.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Confirmacion {
    pub pasada: Pasada,
    pub visto: LogVisto,
    /// la mazmorra con el jefe aprendido, si había que añadirlo
    pub mazmorra: Option<Mazmorra>,
}

/// Resultado de importar los datos de la app anterior.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct ResumenImportacion {
    /// colección → documentos importados
    pub colecciones: BTreeMap<String, usize>,
    /// documentos que no se pudieron leer, con el motivo
    pub omitidos: Vec<String>,
}

// ───────────────────────── lectura flexible ─────────────────────────

/// Lectores tolerantes para los datos antiguos: aceptan `null`, números como texto y al revés.
mod flexible {
    use serde::{Deserialize, Deserializer};
    use serde_json::Value;

    fn numero(v: &Value) -> Option<f64> {
        match v {
            Value::Number(n) => n.as_f64(),
            Value::String(s) => s.trim().replace(',', ".").parse::<f64>().ok(),
            Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            _ => None,
        }
    }

    pub fn texto<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
        Ok(match Value::deserialize(d)? {
            Value::String(s) => s,
            Value::Number(n) => n.to_string(),
            Value::Bool(b) => b.to_string(),
            _ => String::new(),
        })
    }

    pub fn opcion_texto<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
        let s = texto(d)?;
        Ok(if s.trim().is_empty() { None } else { Some(s) })
    }

    pub fn opcion_entero<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u32>, D::Error> {
        let v = Value::deserialize(d)?;
        Ok(numero(&v).filter(|f| f.is_finite() && *f >= 0.0).map(|f| f.round().min(u32::MAX as f64) as u32))
    }

    pub fn entero<'de, D: Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
        Ok(opcion_entero(d)?.unwrap_or(0))
    }

    pub fn entero_i64<'de, D: Deserializer<'de>>(d: D) -> Result<i64, D::Error> {
        let v = Value::deserialize(d)?;
        Ok(numero(&v).filter(|f| f.is_finite()).map(|f| f.round() as i64).unwrap_or(0))
    }

    pub fn real<'de, D: Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
        let v = Value::deserialize(d)?;
        Ok(numero(&v).filter(|f| f.is_finite()).unwrap_or(0.0))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    #[test]
    fn personaje_antiguo() {
        let p: Personaje = serde_json::from_value(json!({
            "account": 1, "cls": "Ocra", "level": 131, "name": "Logolidas", "notes": "", "order": 1, "role": "DPS distancia"
        }))
        .unwrap();
        assert_eq!(p.nombre, "Logolidas");
        assert_eq!(p.nivel, 131);
        assert_eq!(p.cuenta, 1);
        let v = serde_json::to_value(&p).unwrap();
        assert_eq!(v["clase"], "Ocra");
        assert!(v.get("cls").is_none());
    }

    #[test]
    fn pasada_y_misiones() {
        let p: Pasada = serde_json::from_value(json!({
            "chars": ["c-a"], "date": "2026-11-11", "dungeonId": "", "friends": [], "mode": "modulado",
            "missions": [{"type": "quest", "questId": "q1"}, {"type": "lagrimas", "tears": "12", "chars": ["c-a"]}, {"type": "raro"}],
            "stasis": null, "steles": "2", "result": "victoria", "notes": null
        }))
        .unwrap();
        assert_eq!(p.mazmorra_id, None);
        assert_eq!(p.misiones[0].tipo, TipoMision::Propia);
        assert_eq!(p.misiones[1].lagrimas, Some(12));
        assert_eq!(p.misiones[2].tipo, TipoMision::Otra);
        assert_eq!(p.estelas, 2);
        assert_eq!(p.estasis, None);
    }

    #[test]
    fn mazmorra_jefe_antiguo() {
        let mut m: Mazmorra = serde_json::from_value(json!({"name": "X", "boss": "Bilby Queen", "bosses": [], "match": ["bil"]})).unwrap();
        m.normalizar();
        assert_eq!(m.jefes, vec!["Bilby Queen"]);
        assert_eq!(m.tipo, "mazmorra");
        assert!(serde_json::to_value(&m).unwrap().get("jefe_antiguo").is_none());
    }

    #[test]
    fn combate_guardado() {
        let c: CombateGuardado = serde_json::from_value(json!({
            "date": "11 nov", "dur": "1:07", "enemies": "Eskualos", "fightId": "1568073277", "group": "Cuenta 1", "n": 6, "time": "03:14",
            "tabs": {"dano": [{"cls": "Ocra", "name": "Logolidas", "spells": [["Flecha Explosiva", 5957, "fuego", 4, 2]], "turns": 2, "v": 8615}],
                     "curas": [], "armadura": [], "tanqueo": []}
        }))
        .unwrap();
        assert_eq!(c.pestanas.dano[0].hechizos[0], HechizoMedidor("Flecha Explosiva".into(), 5957, "fuego".into(), 4, 2));
        assert_eq!(serde_json::to_value(&c).unwrap()["pestanas"]["dano"][0]["hechizos"][0][1], 5957);
    }

    #[test]
    fn colecciones() {
        assert_eq!(Coleccion::desde_nombre("chars"), Some(Coleccion::Personajes));
        assert_eq!(Coleccion::desde_nombre("logs_vistos"), Some(Coleccion::LogsVistos));
        assert_eq!(serde_json::to_value(Coleccion::LogsVistos).unwrap(), "logs_vistos");
        assert_eq!(franja_modulox(51), Some(3));
    }
}
