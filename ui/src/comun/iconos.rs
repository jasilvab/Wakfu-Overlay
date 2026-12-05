//! Iconos de trazo (24×24), los mismos de la app anterior.

use leptos::prelude::*;

/// Un icono de trazo: `<Icon d=ico::PLUS/>`, `<Icon d=ico::CHECK size=12 w=3.0/>`.
///
/// - `d`: trazo SVG (uno de [`ico`] o cualquier otro de 24×24);
/// - `size`: lado en píxeles (16 por defecto);
/// - `w`: grosor del trazo (2,2 por defecto).
#[component]
pub fn Icon(d: &'static str, #[prop(default = 16)] size: u32, #[prop(default = 2.2)] w: f64) -> impl IntoView {
    view! {
        <svg
            viewBox="0 0 24 24"
            width=size
            height=size
            fill="none"
            stroke="currentColor"
            stroke-width=w.to_string()
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
        >
            <path d=d />
        </svg>
    }
}

/// Trazos de los iconos.
pub mod ico {
    pub const PLUS: &str = "M12 5v14M5 12h14";
    pub const EDIT: &str = "M12 20h9M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z";
    pub const X: &str = "M18 6L6 18M6 6l12 12";
    pub const CHECK: &str = "M5 12l5 5L20 7";
    pub const STAR: &str = "M12 3l2.6 5.6 6 .7-4.5 4 1.3 6L12 16.2 6.6 19.3l1.3-6-4.5-4 6-.7z";
    pub const CHEV: &str = "M9 18l6-6-6-6";
    pub const CHEV_IZQ: &str = "M15 18l-6-6 6-6";
    pub const UP: &str = "M18 15l-6-6-6 6";
    pub const DOWN: &str = "M6 9l6 6 6-6";
    pub const LINK: &str = "M10 14a5 5 0 0 0 7 0l3-3a5 5 0 0 0-7-7l-1 1M14 10a5 5 0 0 0-7 0l-3 3a5 5 0 0 0 7 7l1-1";
    pub const HEART: &str = "M12 20s-7-4.5-7-10a4 4 0 0 1 7-2.5A4 4 0 0 1 19 10c0 5.5-7 10-7 10z";
    pub const SHIELD: &str = "M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z";
    pub const TOWER: &str = "M4 21V8l8-5 8 5v13M9 21v-6h6v6";
    pub const SWORD: &str = "M14.5 17.5L3 6V3h3l11.5 11.5M13 19l6-6M16 16l4 4";
    pub const BELL: &str = "M18 8a6 6 0 0 0-12 0c0 7-3 9-3 9h18s-3-2-3-9M13.7 21a2 2 0 0 1-3.4 0";
    pub const REFRESH: &str = "M21 12a9 9 0 1 1-2.6-6.4M21 4v5h-5";

    // Secciones de la barra lateral
    pub const COMBATES: &str = "M14.5 17.5L3 6V3h3l11.5 11.5M13 19l6-6M16 16l4 4M9.5 17.5L21 6V3h-3L6.5 14.5M11 19l-6-6M8 16l-4 4";
    pub const PERSONAJES: &str =
        "M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M9 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM22 21v-2a4 4 0 0 0-3-3.9M16 3.1a4 4 0 0 1 0 7.8";
    pub const BUILDS: &str = "M12 2l9 5-9 5-9-5zM3 12l9 5 9-5M3 17l9 5 9-5";
    pub const EQUIPOS: &str = "M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2M9 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM20 8v6M23 11h-6";
    pub const MAZMORRAS: &str = "M4 21V9l3 2V6l5-3 5 3v5l3-2v12zM10 21v-5h4v5";
    pub const MISIONES: &str = "M8 3h11v15a3 3 0 0 1-3 3H6a3 3 0 0 1-3-3v-2h11v2a3 3 0 0 0 3 3M8 3a3 3 0 0 0-3 3v10M11 8h5M11 12h5";
    pub const LAGRIMAS: &str = "M12 3s6 7 6 11a6 6 0 0 1-12 0c0-4 6-11 6-11z";
    pub const AVISOS: &str = BELL;
}
