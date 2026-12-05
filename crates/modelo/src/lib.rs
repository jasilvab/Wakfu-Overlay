//! Tipos que comparten el back (crates/, src-tauri/) y la interfaz (ui/).
//!
//! Todo lo que cruza entre la interfaz y el back pasa por aquí, serializado con serde.
//! Este crate se compila también a WebAssembly, así que solo depende de serde.
//!
//! Cada módulo es de una función de la app:
//! - [`combate`]: lo que el overlay y la vista de combates necesitan para dibujar un combate.
//! - [`almacen`]: personajes, equipos, amigos, mazmorras, pasadas, misiones… (lo que guardas tú).
//! - [`builds`]: una build y sus piezas.
//! - [`catalogo`]: objetos del juego, características, ranuras.
//! - [`botin`]: avisos cuando cae un objeto que buscas.
//! - [`calculo`]: totales calculados de una build.

pub mod almacen;
pub mod botin;
pub mod builds;
pub mod calculo;
pub mod catalogo;
pub mod combate;
