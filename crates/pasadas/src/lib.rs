//! Proponer pasadas de mazmorra a partir de los logs del juego.
//!
//! Regla número uno: los logs se abren SOLO PARA LEER y se cierran enseguida; nunca se escribe
//! nada en la carpeta del juego. Este crate tampoco escribe en la base de datos: las funciones
//! [`confirmar`], [`descartar`] y [`completar`] son puras y devuelven qué guardar.
//!
//! Pasos:
//! 1. [`leer_hechos`]: combates, misiones, entregas y subidas de nivel de `wakfu.log*` y
//!    `wakfu_chat.log*` (la fecha se deduce de la del archivo y del paso por medianoche).
//! 2. [`proponer`]: reconoce la mazmorra (cofre, jefe anotado o familia de monstruos), junta las
//!    salas seguidas del mismo equipo, propone misiones y marca las que ya estaban registradas.
//!
//! [`analizar`] hace los dos pasos; [`detectar`] devuelve solo las propuestas.

mod hechos;
mod lectura;
mod propuestas;
mod reconocer;

use std::path::Path;

use chrono::NaiveDate;

use wakfu_modelo::almacen::{Amigo, Confirmacion, Deteccion, Equipo, EstadoVisto, LogVisto, Mazmorra, Pasada, Personaje, PropuestaPasada};

pub use hechos::{hechos_de_lineas, leer_hechos, Caza, CombateLeido, Entrega, EventoMision, Hechos, Nivel};
pub use lectura::carpeta_logs_por_defecto;
pub use propuestas::{borrador, pasada_parecida, proponer};
pub use reconocer::{leer_combate, mazmorra_de_cofre, mazmorra_de_monstruo, norm, Lectura};

/// Lo guardado en la app que el detector necesita para reconocer y deduplicar.
#[derive(Clone, Copy, Debug, Default)]
pub struct Contexto<'a> {
    pub mazmorras: &'a [Mazmorra],
    pub pasadas: &'a [Pasada],
    pub personajes: &'a [Personaje],
    pub amigos: &'a [Amigo],
    pub equipos: &'a [Equipo],
    /// propuestas ya revisadas (colección `logs_vistos`)
    pub vistos: &'a [LogVisto],
}

/// Opciones de la detección.
#[derive(Clone, Debug, Default)]
pub struct Opciones {
    /// solo desde este día (incluido)
    pub desde: Option<NaiveDate>,
}

/// Lee los logs de `dir_logs` (solo lectura) y propone pasadas.
pub fn analizar(dir_logs: &Path, ctx: &Contexto<'_>, opciones: &Opciones) -> Deteccion {
    let h = leer_hechos(dir_logs, opciones.desde);
    proponer(&h, ctx)
}

/// Como [`analizar`], pero solo las propuestas (de la más reciente a la más antigua).
pub fn detectar(dir_logs: &Path, ctx: &Contexto<'_>, opciones: &Opciones) -> Vec<PropuestaPasada> {
    analizar(dir_logs, ctx, opciones).propuestas
}

/// Confirmar una propuesta con la pasada que revisó la persona (puede haber cambiado todo).
///
/// Devuelve qué guardar: la pasada, la marca en `logs_vistos` (para no volver a proponerla) y,
/// si la propuesta traía un jefe que la mazmorra elegida no tenía anotado, la mazmorra con el
/// jefe aprendido (así la próxima vez se reconoce sola). Si la pasada no tiene id todavía,
/// `visto.pasada_id` queda vacío: `wakfu_almacen::Almacen::guardar_confirmacion` lo rellena.
pub fn confirmar(propuesta: &PropuestaPasada, pasada: Pasada, mazmorras: &[Mazmorra]) -> Confirmacion {
    let visto = LogVisto {
        id: propuesta.clave.clone(),
        estado: EstadoVisto::Confirmada,
        pasada_id: Some(pasada.id.clone()).filter(|id| !id.is_empty()),
        fecha: propuesta.fecha.clone(),
    };
    let mazmorra = match (&propuesta.jefe, &pasada.mazmorra_id) {
        (Some(jefe), Some(mid)) => mazmorras.iter().find(|d| &d.id == mid).and_then(|d| {
            if d.jefes.iter().any(|j| norm(j) == norm(jefe)) {
                return None;
            }
            let mut d = d.clone();
            d.jefes.push(jefe.clone());
            Some(d)
        }),
        _ => None,
    };
    Confirmacion { pasada, visto, mazmorra }
}

/// Descartar una propuesta: la marca que hay que guardar en `logs_vistos`.
/// (Para volver a ponerla pendiente, se borra ese documento.)
pub fn descartar(clave: &str, fecha: &str) -> LogVisto {
    LogVisto { id: clave.to_string(), estado: EstadoVisto::Descartada, pasada_id: None, fecha: fecha.to_string() }
}

/// «Completar la que ya tengo»: la pasada ya registrada con las misiones propuestas que aún no
/// tenía (por tipo). No guarda nada: se revisa y se confirma como cualquier otra.
pub fn completar(existente: &Pasada, propuesta: &PropuestaPasada) -> Pasada {
    let mut p = existente.clone();
    for m in &propuesta.misiones {
        if !p.misiones.iter().any(|x| x.tipo == m.tipo) {
            p.misiones.push(m.clone());
        }
    }
    p
}
