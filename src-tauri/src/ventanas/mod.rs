//! Las ventanas: la app compañera, el overlay transparente y la detección de «Wakfu activo».

pub mod app;
#[cfg(all(target_os = "linux", feature = "capa"))]
pub mod capa;
pub mod juego;
pub mod overlay;
