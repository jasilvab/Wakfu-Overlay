//! Piezas comunes de la app (las usan todas las pantallas, también la de builds).
//!
//! Todo se importa desde `crate::comun`:
//!
//! - **Iconos**: [`Icon`] (`<Icon d=ico::PLUS size=16 w=2.2/>`) y los trazos de [`ico`].
//! - **Clases**: [`Emblem`] (cara de la clase de `assets/img/clases/<breed>.png`, o el emblema dibujado si
//!   no carga), [`CLASES`], [`clase`], [`color_clase`], [`clase_por_breed`], [`NOMBRES_CLASES`].
//! - **Ventanas y controles**: [`Modal`], [`BotonBorrar`] (dos pulsaciones), [`Campo`], [`Cabecera`],
//!   [`Vacio`], [`Opciones`] (las `<option>` de un `<select>` con la elegida marcada).
//! - **Avisos**: [`ZonaAvisos`] (la pinta el marco), [`avisar`], [`avisar_error`], [`lanzar`] (lanza una
//!   tarea y enseña su error).
//! - **Formato**: [`fmt`] (números como en es-ES: `12.345`), [`num_js`], [`fijo1`].
//! - **Fechas**: [`hoy`], [`semana_iso`], [`fmt_dia`], [`nombre_mes`], [`dias_mes`], [`mover_mes`], [`sumar_dias`].
//! - **Juego**: [`RAREZAS`] / [`rareza`], [`ELEMENTOS`] / [`color_elemento`], [`ROLES`], [`ESTADOS_BUILD`],
//!   franjas de nivel ([`FRANJAS`], [`franja_de`], [`etiqueta_franja`]), Modulox ([`FRANJAS_MODULOX`],
//!   [`franja_modulox`]), estasis ([`estasis`], [`color_estasis`], [`InsigniaEstasis`]), tipos de mazmorra
//!   ([`TIPOS_MAZMORRA`], [`orden_mazmorra`]), [`norm`] (comparar sin tildes), [`Ordenable`] / [`por_orden`],
//!   [`IndiceMisiones`] (qué misión hizo cada personaje cada día, según las pasadas).
//! - **Recursos**: [`recurso`] (URL de un archivo de `assets/`; en el navegador de pruebas usa `&assets=`)
//!   y [`parametro`] (un parámetro de la URL).

// Algunas piezas solo las usan otras pantallas (builds) o se dejan listas para ellas.
#![allow(dead_code, unused_imports)]

mod avisos;
mod clases;
mod controles;
mod fechas;
mod formato;
mod iconos;
mod juego;
mod url;

pub use avisos::{avisar, avisar_error, lanzar, ZonaAvisos};
pub use clases::{clase, clase_por_breed, color_clase, Clase, Emblem, CLASES, NOMBRES_CLASES};
pub use controles::{BotonBorrar, Cabecera, Campo, Modal, Opciones, Vacio};
pub use fechas::{dia_semana, dias_mes, fecha_de_ts, fmt_dia, hoy, mover_mes, nombre_mes, semana_iso, sumar_dias};
pub use formato::{capitalizar, fijo1, fmt, num_js, Numero};
pub use iconos::{ico, Icon};
pub use juego::{
    color_elemento, color_estasis, comparar_texto, personajes_mision, personajes_pasada, estasis, etiqueta_franja, franja_de, norm, orden_mazmorra, por_orden, rareza,
    DiaPersonaje, Estasis, IndiceMisiones, InsigniaEstasis, Ordenable, COLOR_TRAMO, ELEMENTOS, ESTADOS_BUILD, FRANJAS, RAREZAS,
    TIPOS_MAZMORRA,
};
pub use url::{parametro, recurso};
pub use wakfu_modelo::almacen::{franja_modulox, FRANJAS_MODULOX, ROLES};
