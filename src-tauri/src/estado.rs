//! Estado compartido de la app (`app.state::<Estado>()`).
//!
//! Regla: nunca se tiene un `Mutex` cogido mientras se llama a métodos de ventana de Tauri desde
//! un hilo (los comandos síncronos van por el hilo principal y se bloquearía todo). Se copia lo
//! que haga falta, se suelta el candado y luego se habla con la ventana.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, RwLock};

use tauri::menu::CheckMenuItem;
use tauri::Wry;

/// Zonas donde la ventana del overlay acepta el ratón (en px CSS, relativas a la ventana).
#[derive(Debug)]
pub struct Zonas {
    /// rectángulos [x, y, ancho, alto] de los módulos
    pub rects: Vec<[f64; 4]>,
    /// editando el diseño: toda la pantalla acepta el ratón
    pub todo: bool,
    /// «solo para ver» (lo normal): nunca acepta el ratón (salvo editando)
    pub paso: bool,
}

impl Default for Zonas {
    /// Hasta que el overlay mande las suyas: «solo para ver», como la casilla de la bandeja al arrancar.
    fn default() -> Self {
        Zonas { rects: Vec::new(), todo: false, paso: true }
    }
}

pub struct Estado {
    /// logs + combates + cazas
    pub combate: Mutex<wakfu_combate::Core>,
    /// base de datos SQLite (~/.config/wakfu-overlay/companion.db)
    pub almacen: Mutex<wakfu_almacen::Almacen>,
    /// carpeta de los logs del juego (la de `--log` o la de siempre); solo se lee
    pub logs: PathBuf,
    /// catálogo de objetos del juego (data/catalogo/); None si aún no se descargó
    pub catalogo: RwLock<Option<Arc<wakfu_catalogo::Catalogo>>>,
    pub botin: Mutex<wakfu_botin::Detector>,
    pub zonas: Mutex<Zonas>,
    /// Wakfu es la ventana activa (o no se puede saber: entonces siempre true)
    pub en_juego: AtomicBool,
    /// última vez (ms unix) que el ratón estaba sobre un módulo del overlay (aceptando clics)
    pub toque_overlay: std::sync::atomic::AtomicU64,
    /// el ratón está ahora mismo sobre el overlay (aceptando clics)
    pub raton_overlay: AtomicBool,
    /// carpeta del proyecto (assets/, data/)
    pub raiz: PathBuf,
    /// imágenes ya recortadas por `wo://…?trim` (ruta relativa → PNG)
    pub recortes: Mutex<HashMap<String, Vec<u8>>>,
    /// casilla «Overlay solo para ver» del menú de la bandeja (para marcarla desde el overlay)
    pub item_paso: Mutex<Option<CheckMenuItem<Wry>>>,
}

impl Estado {
    pub fn assets(&self) -> PathBuf {
        self.raiz.join("assets")
    }

    pub fn data(&self) -> PathBuf {
        self.raiz.join("data")
    }
}
