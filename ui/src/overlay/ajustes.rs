//! Ajustes del overlay (`~/.config/wakfu-overlay/overlay.json`, comandos `overlay_ajustes` /
//! `overlay_guardar_ajustes`). Mismo JSON que el overlay anterior:
//!
//! ```json
//! { "modules": { "combate": { "x": 24, "y": 56, "scale": 1, "show": true }, … },
//!   "nombres": true, "paso": true, "opacidad": 1, "equipo": null, "pantalla": null, "v": 2 }
//! ```
//!
//! Las claves que no se conocen se conservan tal cual. `v` es la versión de los ajustes: al cargar
//! unos más viejos que [`VERSION`] se aplican los cambios de valores por defecto (ver [`cargar`]).

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{Estado, Id};

/// Versión de `overlay.json`. 2: el overlay es «solo para ver» (los clics van al juego) y el módulo
/// «Daño de monstruos» empieza oculto.
pub const VERSION: i64 = 2;

/// Posición, tamaño y visibilidad de un módulo. `x` es el borde izquierdo, el derecho o el centro
/// según [`super::Ancla`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Modulo {
    pub x: f64,
    pub y: f64,
    pub scale: f64,
    pub show: bool,
}

/// El resto de los ajustes.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Opciones {
    #[serde(default = "si")]
    pub nombres: bool,
    /// «solo para ver»: los clics (y el ratón) van al juego; solo se toca editando el diseño
    #[serde(default = "si")]
    pub paso: bool,
    #[serde(default = "uno")]
    pub opacidad: f64,
    #[serde(default)]
    pub equipo: Option<String>,
    #[serde(default)]
    pub pantalla: Option<String>,
    /// claves desconocidas (se guardan otra vez sin tocarlas)
    #[serde(flatten)]
    pub resto: Map<String, Value>,
}

fn si() -> bool {
    true
}

fn uno() -> f64 {
    1.0
}

impl Default for Opciones {
    fn default() -> Self {
        Opciones { nombres: true, paso: true, opacidad: 1.0, equipo: None, pantalla: None, resto: Map::new() }
    }
}

/// Disposición por defecto para una ventana de `ancho` px, agrupada por zonas:
/// - izquierda, **combate**: estado del combate y el medidor (que crece hacia abajo sin tope de filas);
/// - arriba al centro, **misiones**: caza Modulox;
/// - derecha, **enemigos**: contra quién luchas y, debajo, quién te pega (oculto: solo se ve tu equipo);
/// - centro, **avisos de botín** (por debajo de la zona de misiones).
pub fn por_defecto(ancho: f64) -> [Modulo; 6] {
    let y0 = 56.0;
    let m = |x: f64, y: f64| Modulo { x, y, scale: 1.0, show: true };
    Id::TODOS.map(|id| match id {
        Id::Combate => m(24.0, y0),
        Id::Medidor => m(24.0, y0 + 64.0),
        // bajo las fichas de enemigos; oculto de entrada (el daño de los monstruos no interesa)
        Id::Monstruos => Modulo { show: false, ..m((ancho - 324.0).max(24.0), y0 + 100.0) },
        Id::Caza => m((ancho / 2.0 - 150.0).max(24.0).round(), y0),
        Id::Enemigos => m(ancho - 24.0, y0),                // x = borde derecho
        Id::Avisos => m((ancho / 2.0).round(), y0 + 170.0), // x = centro
    })
}

/// Aplica el texto de `overlay.json` sobre la disposición por defecto.
pub fn cargar(e: &Estado, texto: &str) {
    let Ok(Value::Object(mut todo)) = serde_json::from_str::<Value>(texto) else {
        super::avisar_error("overlay.json no es un objeto JSON: uso la disposición por defecto".into());
        return;
    };
    let guardados = todo.remove("modules");
    let viejos = todo.remove("v").and_then(|v| v.as_i64()).unwrap_or(1) < VERSION;
    // ya no se usa: el overlay y la app enseñan siempre solo tu equipo
    todo.remove("solo_aliados");
    match serde_json::from_value::<Opciones>(Value::Object(todo)) {
        Ok(mut o) => {
            if viejos {
                o.paso = true;
            }
            e.opciones.set(o)
        }
        Err(err) => super::avisar_error(format!("overlay.json: {err}")),
    }
    let base = por_defecto(e.tam.get_untracked().0);
    for id in Id::TODOS {
        let mut m = base[id.i()];
        if let Some(Value::Object(g)) = guardados.as_ref().and_then(|g| g.get(id.clave())) {
            if let Some(v) = g.get("x").and_then(Value::as_f64) {
                m.x = v;
            }
            if let Some(v) = g.get("y").and_then(Value::as_f64) {
                m.y = v;
            }
            if let Some(v) = g.get("scale").and_then(Value::as_f64) {
                m.scale = v.clamp(0.7, 1.6);
            }
            if let Some(v) = g.get("show").and_then(Value::as_bool) {
                m.show = v;
            }
            if viejos && id == Id::Monstruos {
                m.show = false;
            }
        }
        e.modulo(id).set(m);
    }
    if viejos {
        e.guardar(); // que la migración quede escrita (con `v`) aunque no se toque nada
    }
}

/// Número JSON: entero si no tiene decimales (como lo escribía JavaScript).
fn numero(v: f64) -> Value {
    if v.fract() == 0.0 && v.abs() < 9e15 {
        Value::from(v as i64)
    } else {
        Value::from(v)
    }
}

/// Texto JSON de los ajustes actuales.
pub fn a_json(e: &Estado) -> String {
    let mut modulos = Map::new();
    for id in Id::TODOS {
        let m = e.modulo(id).get_untracked();
        let mut o = Map::new();
        o.insert("x".into(), numero(m.x));
        o.insert("y".into(), numero(m.y));
        o.insert("scale".into(), numero(m.scale));
        o.insert("show".into(), Value::Bool(m.show));
        modulos.insert(id.clave().into(), Value::Object(o));
    }
    let mut todo = match serde_json::to_value(e.opciones.get_untracked()) {
        Ok(Value::Object(o)) => o,
        _ => Map::new(),
    };
    if let Some(Value::Number(n)) = todo.get("opacidad").cloned() {
        if let Some(f) = n.as_f64() {
            todo.insert("opacidad".into(), numero(f));
        }
    }
    todo.insert("modules".into(), Value::Object(modulos));
    todo.insert("v".into(), Value::from(VERSION));
    serde_json::to_string_pretty(&Value::Object(todo)).unwrap_or_else(|_| "{}".into())
}
