//! Overlay nativo de Wayland con la capa «overlay» del compositor (protocolo wlr-layer-shell, el
//! mismo que usan los paneles de KDE). Es lo más parecido a Overwolf en Linux:
//!
//! - el compositor la dibuja encima de todo, también de Wakfu a pantalla completa;
//! - **nunca coge el teclado ni el foco**: hacer clic en un módulo no le quita la activación a Wakfu;
//! - no es una ventana: no sale en la barra de tareas, ni en Alt+Tab, ni la mueve el gestor;
//! - los clics fuera de los módulos van al juego porque la zona de entrada son solo los módulos
//!   (rectángulos que manda la interfaz con `overlay_zonas`).
//!
//! Solo con la función `capa` (librería del sistema gtk-layer-shell) y si el compositor la admite.
//! Todo aquí se llama en el hilo principal.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use gtk::prelude::*;
use gtk_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use tauri::{Monitor, WebviewWindow};

static ACTIVA: AtomicBool = AtomicBool::new(false);
/// nombre del monitor en el que está (los de Tauri)
static MONITOR: Mutex<Option<String>> = Mutex::new(None);
/// última zona de clics puesta (todo, nada, rectángulos): se vuelve a poner al cambiar de monitor
static ZONA: Mutex<Option<(bool, bool, Vec<[f64; 4]>)>> = Mutex::new(None);

/// ¿El overlay va en la capa del compositor?
pub fn activa() -> bool {
    ACTIVA.load(Ordering::Relaxed)
}

/// ¿Se puede usar? (compilado con `capa`, en Wayland y el compositor lo admite)
pub fn disponible() -> bool {
    gtk_layer_shell::is_supported()
}

/// Convierte la ventana (aún sin mostrar) en una superficie de la capa «overlay».
pub fn preparar(win: &WebviewWindow) -> bool {
    let Ok(gw) = win.gtk_window() else { return false };
    if gw.is_visible() {
        gw.hide();
    }
    if gw.is_realized() {
        gw.unrealize();
    }
    gw.init_layer_shell();
    gw.set_namespace("wakfu-overlay");
    gw.set_layer(Layer::Overlay);
    gw.set_keyboard_mode(KeyboardMode::None);
    // que no la aparten los paneles ni ella aparte nada
    gw.set_exclusive_zone(-1);
    for e in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
        gw.set_anchor(e, true);
    }
    let ok = gw.is_layer_window();
    ACTIVA.store(ok, Ordering::Relaxed);
    ok
}

/// El monitor de GDK que corresponde a uno de Tauri (por su posición).
fn monitor_gdk(win: &WebviewWindow, m: &Monitor) -> Option<gtk::gdk::Monitor> {
    let gw = win.gtk_window().ok()?;
    let display = gw.display();
    let escala = m.scale_factor();
    let (x, y) = (f64::from(m.position().x) / escala, f64::from(m.position().y) / escala);
    (0..display.n_monitors()).filter_map(|i| display.monitor(i)).find(|g| {
        let r = g.geometry();
        (f64::from(r.x()) - x).abs() < 2.0 && (f64::from(r.y()) - y).abs() < 2.0
    })
}

/// Pone el overlay en un monitor.
pub fn cubrir(win: &WebviewWindow, m: &Monitor) {
    let Ok(gw) = win.gtk_window() else { return };
    match monitor_gdk(win, m) {
        Some(g) => gw.set_monitor(&g),
        None => eprintln!("[overlay] no encuentro el monitor «{}» en GDK", m.name().cloned().unwrap_or_default()),
    }
    if let Ok(mut n) = MONITOR.lock() {
        *n = m.name().cloned();
    }
    // al cambiar de monitor gtk-layer-shell vuelve a crear la superficie: sin esto se quedaría
    // aceptando el ratón en toda la pantalla (o en ninguna parte)
    let zona = ZONA.lock().ok().and_then(|z| z.clone());
    if let Some((todo, nada, rects)) = zona {
        zonas(win, todo, nada, &rects);
    }
}

/// Nombre del monitor en el que está.
pub fn monitor_actual() -> Option<String> {
    MONITOR.lock().ok().and_then(|n| n.clone())
}

/// Zona que acepta el ratón: toda la ventana, nada, o solo esos rectángulos (px CSS = px de GTK).
///
/// En Wayland GTK solo manda la zona nueva al compositor cuando vuelve a pintar la ventana: si la
/// página no cambia, la zona vieja se quedaría puesta. Por eso se pide un repintado.
pub fn zonas(win: &WebviewWindow, todo: bool, nada: bool, rects: &[[f64; 4]]) {
    let Ok(gw) = win.gtk_window() else { return };
    if let Ok(mut z) = ZONA.lock() {
        *z = Some((todo, nada, rects.to_vec()));
    }
    if todo {
        gw.input_shape_combine_region(None);
        gw.queue_draw();
        return;
    }
    let rs: Vec<gtk::cairo::RectangleInt> = if nada {
        Vec::new()
    } else {
        rects
            .iter()
            .filter(|r| r[2] > 0.0 && r[3] > 0.0)
            .map(|r| gtk::cairo::RectangleInt::new(r[0].floor() as i32, r[1].floor() as i32, r[2].ceil() as i32, r[3].ceil() as i32))
            .collect()
    };
    let region = gtk::cairo::Region::create_rectangles(&rs);
    gw.input_shape_combine_region(Some(&region));
    gw.queue_draw();
}
