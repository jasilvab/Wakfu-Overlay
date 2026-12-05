//! Herramientas de línea de órdenes de Wakfu Companion.
//!
//!   wakfu-tools resumen [--log RUTA] [--todos] [--vista]
//!                                                imprime los combates de los logs (solo lectura)
//!   wakfu-tools descargar [--solo clases,monstruos,objetos,catalogo]
//!                                                descarga imágenes y datos públicos del juego al proyecto
//!
//! Cada subcomando vive en su propio archivo.

use std::path::PathBuf;

mod resumen;
mod descargar;

/// Carpeta raíz del proyecto (la que tiene assets/ y data/).
pub fn raiz_proyecto() -> PathBuf {
    if let Some(p) = std::env::var_os("WAKFU_OVERLAY_ROOT") {
        return PathBuf::from(p);
    }
    if let Ok(exe) = std::env::current_exe() {
        for dir in exe.ancestors().skip(1) {
            if dir.join("assets/img").is_dir() && dir.join("data").is_dir() {
                return dir.to_path_buf();
            }
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("resumen") => resumen::run(&args[1..]),
        Some("descargar") => descargar::run(&args[1..]),
        _ => {
            eprintln!("Uso: wakfu-tools <resumen|descargar> [opciones]");
            eprintln!("  resumen [--log RUTA] [--todos] [--vista]   imprime los combates de los logs (solo lectura)");
            eprintln!("  descargar [--solo clases,monstruos,objetos,catalogo]   descarga imágenes y datos públicos del juego");
            std::process::exit(2);
        }
    }
}
