//! Lo que el overlay y la vista de combates necesitan para dibujar un combate.
//!
//! Lo produce `wakfu_combate::Core::view` (comando `combate_vista`). Los nombres de los campos
//! (en inglés) son los del overlay anterior: el JSON es el mismo que antes.

use serde::{Deserialize, Serialize};

/// Pestañas de la tabla de un combate: clave interna y título. `FightView::tabs` va en este orden.
pub const TABS: [(&str, &str); 4] = [("dano", "Daño"), ("curas", "Curas"), ("armadura", "Armadura"), ("tanqueo", "Tanqueo")];

/// una caza Modulox es del día: se mira lo de las últimas 18 h
pub const HUNT_WINDOW_SECS: i64 = 18 * 3600;

/// Petición de la vista (argumento `req` de `combate_vista`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViewReq {
    /// equipo elegido (clave de `View::teams`); None = automático
    #[serde(default)]
    pub equipo: Option<String>,
    /// combate fijado (`FightView::id`); None = seguir el último
    #[serde(default)]
    pub combate: Option<u64>,
    /// combate que se está viendo ahora (para no saltar entre clientes)
    #[serde(default)]
    pub actual: Option<u64>,
    /// solo los aliados en las tablas (por defecto true)
    #[serde(default = "si")]
    pub solo_aliados: bool,
}

fn si() -> bool {
    true
}

impl Default for ViewReq {
    fn default() -> Self {
        ViewReq { equipo: None, combate: None, actual: None, solo_aliados: true }
    }
}

/// Un equipo para elegir a quién seguir (una cuenta o un grupo de personajes de un cliente).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TeamOpt {
    pub key: String,
    pub label: String,
    pub names: Vec<String>,
    /// tiene un combate en curso ahora
    pub live: bool,
}

/// Una fila de una pestaña: un personaje (o monstruo) y su total.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub actor: String,
    pub total: i64,
    /// número de clase del juego (breed), si es un personaje
    pub breed: Option<i32>,
    /// clase en español ("Ocra")
    pub class: Option<String>,
    /// color de la clase ("#5DAF6B")
    pub color: Option<String>,
    /// imagen relativa a assets/ ("img/clases/9.png"): wo://localhost/<img>
    pub img: Option<String>,
    pub turns: u32,
    /// las 5 fuentes (hechizos) con más valor: (nombre, valor)
    pub sources: Vec<(String, i64)>,
}

/// Un monstruo del combate.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Foe {
    pub name: String,
    pub img: Option<String>,
    pub boss: bool,
    pub received: i64,
    pub dealt: i64,
}

/// El combate que se ve.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FightView {
    /// identificador estable del combate (para fijarlo con `ViewReq::combate`)
    pub id: u64,
    /// posición (1…total) entre los combates de la lista
    pub n: usize,
    pub total: usize,
    pub ended: bool,
    /// segundos
    pub elapsed: i64,
    pub fight_id: Option<String>,
    pub clients: u32,
    pub allies: Vec<String>,
    /// filas de cada pestaña, en el orden de [`TABS`]
    pub tabs: Vec<Vec<Row>>,
    pub foes: Vec<Foe>,
}

/// Caza Modulox en curso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hunt {
    pub min: Option<u32>,
    pub max: Option<u32>,
    pub boss: Option<String>,
    pub tokens: u64,
    /// hora (epoch) del último mensaje de esta caza
    pub at: i64,
}

impl Hunt {
    /// ¿Sigue siendo de hoy? (`now` en segundos unix)
    pub fn fresh(&self, now: i64) -> bool {
        now - self.at <= HUNT_WINDOW_SECS
    }
}

/// Respuesta de `combate_vista`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct View {
    /// sube cada vez que hay algo nuevo (la misma del evento `cambio`)
    pub version: u64,
    pub teams: Vec<TeamOpt>,
    /// equipo elegido (si la clave pedida existe)
    pub team: Option<String>,
    /// ids de los combates de la lista (del equipo elegido), del más antiguo al más nuevo
    pub ids: Vec<u64>,
    /// true si sigue el último combate (no hay uno fijado)
    pub following: bool,
    pub fight: Option<FightView>,
    pub hunt: Option<Hunt>,
    /// "leyendo wakfu.log, wakfu.log.1" o "no encuentro wakfu.log"
    pub reading: String,
    /// clientes del juego con líneas en los últimos 2 minutos
    pub clients: usize,
}

/// Un monitor (respuesta de `overlay_pantallas`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Pantalla {
    pub nombre: String,
    pub ancho: u32,
    pub alto: u32,
    /// el overlay está ahora en este monitor
    pub actual: bool,
}
