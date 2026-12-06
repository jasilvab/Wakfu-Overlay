//! Ventana «overlay»: transparente, sin bordes, siempre encima y del tamaño de un monitor.
//! Carga `index.html?vista=overlay`. Fuera de los módulos deja pasar los clics al juego
//! (hilo de paso de clics en hilos.rs) y solo se ve con Wakfu activo o editando.
//!
//! En Wayland, si se compiló con la función `capa`, va en la capa «overlay» del compositor (ver
//! [`super::capa`]): es lo mejor, porque tocarla no le quita la activación a Wakfu.
//!
//! Si no, en Linux (X11/XWayland) es una ventana **sin gestor** (override-redirect), como Overwolf: el
//! gestor de ventanas no la administra, así que nunca recibe el foco al hacer clic (Wakfu sigue
//! siendo la ventana activa), no sale en la barra de tareas ni en Alt+Tab y no la recoloca en otro
//! monitor. El overlay no usa el teclado, así que no lo necesita.
//!
//! Nunca toca la ventana del juego: solo la suya.

use tauri::{AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const OVERLAY: &str = "overlay";

/// ¿La interfaz va por X11? (en Wayland nativo no existe override-redirect)
#[cfg(target_os = "linux")]
fn es_x11() -> bool {
    std::env::var("GDK_BACKEND").map(|b| b == "x11").unwrap_or(false) || std::env::var_os("WAYLAND_DISPLAY").is_none()
}

/// Quita la ventana del gestor de ventanas (override-redirect). Hay que hacerlo con la ventana sin
/// mostrar: el cambio se aplica al mapearla. Solo en el hilo principal.
#[cfg(target_os = "linux")]
fn sin_gestor(win: &WebviewWindow) {
    use gtk::prelude::*;
    if !es_x11() {
        return;
    }
    let Ok(gw) = win.gtk_window() else { return };
    if gw.is_visible() {
        gw.hide();
    }
    gw.realize();
    match gw.window() {
        Some(w) => w.set_override_redirect(true),
        None => eprintln!("[overlay] no pude quitar el overlay del gestor de ventanas"),
    }
}

/// En la capa de Wayland: pone la zona de clics según las zonas guardadas y si se está en el
/// juego (fuera del juego no acepta nada). Solo en el hilo principal. En X11 no hace nada (allí lo
/// hace el hilo de paso de clics).
pub fn aplicar_zonas(app: &AppHandle) {
    #[cfg(all(target_os = "linux", feature = "capa"))]
    if en_capa() {
        use std::sync::atomic::Ordering;
        let Some(win) = app.get_webview_window(OVERLAY) else { return };
        let estado = app.state::<crate::estado::Estado>();
        let en_juego = estado.en_juego.load(Ordering::Relaxed);
        let (todo, paso, rects) = match estado.zonas.lock() {
            Ok(z) => (z.todo, z.paso, z.rects.clone()),
            Err(_) => return,
        };
        // editando (o con el menú abierto) se acepta todo; si no, solo los módulos estando en el juego
        super::capa::zonas(&win, todo, !todo && (paso || !en_juego), &rects);
    }
    #[cfg(not(all(target_os = "linux", feature = "capa")))]
    let _ = app;
}

/// Sube el overlay por encima de todo (solo su propia ventana). Solo en el hilo principal.
pub fn subir(win: &WebviewWindow) {
    #[cfg(target_os = "linux")]
    {
        use gtk::prelude::*;
        if let Some(w) = win.gtk_window().ok().and_then(|g| g.window()) {
            w.raise();
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = win.set_always_on_top(true);
}

/// ¿El overlay va en la capa del compositor de Wayland?
pub fn en_capa() -> bool {
    #[cfg(all(target_os = "linux", feature = "capa"))]
    {
        super::capa::activa()
    }
    #[cfg(not(all(target_os = "linux", feature = "capa")))]
    {
        false
    }
}

/// Nombre del monitor en el que está el overlay.
pub fn monitor_actual(win: &WebviewWindow) -> Option<String> {
    #[cfg(all(target_os = "linux", feature = "capa"))]
    if en_capa() {
        return super::capa::monitor_actual();
    }
    win.current_monitor().ok().flatten().and_then(|m| m.name().cloned())
}

/// Pone el overlay encima de un monitor entero.
pub fn cubrir(win: &WebviewWindow, m: &Monitor) {
    #[cfg(all(target_os = "linux", feature = "capa"))]
    if en_capa() {
        super::capa::cubrir(win, m);
        return;
    }
    let _ = win.set_position(PhysicalPosition::new(m.position().x, m.position().y));
    let _ = win.set_size(PhysicalSize::new(m.size().width, m.size().height));
}

/// Pasa el overlay al monitor siguiente y avisa con el evento `pantalla`.
pub fn siguiente_monitor(app: &AppHandle) {
    let Some(win) = app.get_webview_window(OVERLAY) else { return };
    let mons = win.available_monitors().unwrap_or_default();
    if mons.len() < 2 {
        return;
    }
    let cur = monitor_actual(&win);
    let i = mons.iter().position(|m| m.name().cloned() == cur).unwrap_or(0);
    let next = &mons[(i + 1) % mons.len()];
    cubrir(&win, next);
    let _ = app.emit("pantalla", next.name().cloned().unwrap_or_default());
}

/// Lleva el overlay al monitor donde está la ventana de Wakfu (si no está ya allí) y avisa con
/// el evento `pantalla`. Busca el monitor que contiene el centro de la ventana y, si ninguno lo
/// contiene, el de su nombre. Primero la posición: en Wayland nativo (capa) Tauri nombra los monitores
/// por su modelo, no como RandR («DP-2»), y dos monitores iguales tendrían el mismo nombre.
/// Solo en el hilo principal.
pub fn ir_al_juego(app: &AppHandle, lugar: &super::juego::Lugar) {
    let Some(win) = app.get_webview_window(OVERLAY) else { return };
    let mons = win.available_monitors().unwrap_or_default();
    if mons.len() < 2 {
        return;
    }
    let por_nombre = lugar.monitor.as_deref().and_then(|n| mons.iter().find(|m| m.name().is_some_and(|x| x == n)));
    let dentro = |m: &&Monitor| {
        let (p, t) = (m.position(), m.size());
        lugar.cx >= p.x && lugar.cy >= p.y && lugar.cx < p.x + t.width as i32 && lugar.cy < p.y + t.height as i32
    };
    let Some(m) = mons.iter().find(dentro).or(por_nombre) else { return };
    if m.name().cloned() == monitor_actual(&win) {
        return;
    }
    let nombre = m.name().cloned().unwrap_or_default();
    eprintln!("[overlay] Wakfu está en la pantalla «{nombre}»: el overlay se va allí");
    cubrir(&win, m);
    subir(&win);
    let _ = app.emit("pantalla", nombre);
}

/// En la capa de Wayland el overlay solo recibe el ratón encima de los módulos, así que cualquier
/// evento del ratón en el webview es «tocar el overlay». Se apunta la hora en `toque_overlay` para
/// que, si KWin le quita la activación a Wakfu justo entonces, no se oculte el overlay (hilos.rs), y
/// `raton_overlay` mientras el ratón siga encima.
/// En X11 lo apunta el hilo de paso de clics.
#[cfg(all(target_os = "linux", feature = "capa"))]
fn marcar_toques(app: &AppHandle, win: &WebviewWindow) {
    let app = app.clone();
    let r = win.with_webview(move |wv| {
        use gtk::prelude::*;
        use std::sync::atomic::Ordering;
        let v = wv.inner();
        // `dentro`: el ratón sigue encima del overlay (mientras, nunca se sale del juego por tocarlo)
        let marcar = move |dentro: bool| {
            let estado = app.state::<crate::estado::Estado>();
            estado.toque_overlay.store(crate::hilos::ahora_ms(), Ordering::Relaxed);
            estado.raton_overlay.store(dentro, Ordering::Relaxed);
        };
        let m = marcar.clone();
        v.connect_enter_notify_event(move |_, _| {
            m(true);
            gtk::glib::Propagation::Proceed
        });
        let m = marcar.clone();
        v.connect_motion_notify_event(move |_, _| {
            m(true);
            gtk::glib::Propagation::Proceed
        });
        let m = marcar.clone();
        v.connect_button_press_event(move |_, _| {
            m(true);
            gtk::glib::Propagation::Proceed
        });
        v.connect_leave_notify_event(move |_, _| {
            marcar(false);
            gtk::glib::Propagation::Proceed
        });
    });
    if let Err(e) = r {
        eprintln!("[overlay] no pude vigilar el ratón sobre el overlay: {e}");
    }
}

/// Crea la ventana del overlay en el monitor guardado (o el principal) y la deja pasando clics.
pub fn construir(app: &AppHandle, editar: bool, pantalla: Option<&str>) -> tauri::Result<()> {
    let url = if editar { "index.html?vista=overlay&editar=1" } else { "index.html?vista=overlay" };
    let win = WebviewWindowBuilder::new(app, OVERLAY, WebviewUrl::App(url.into()))
        .title("Wakfu Overlay")
        .transparent(true)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(false)
        .resizable(false)
        .focused(false)
        .focusable(false)
        .visible_on_all_workspaces(true)
        .visible(false)
        .build()?;
    #[cfg(all(target_os = "linux", feature = "capa"))]
    let capa = super::capa::disponible() && super::capa::preparar(&win);
    #[cfg(not(all(target_os = "linux", feature = "capa")))]
    let capa = false;
    if capa {
        eprintln!("[overlay] en la capa «overlay» de Wayland: tocarlo no le quita el foco a Wakfu");
    } else {
        #[cfg(target_os = "linux")]
        sin_gestor(&win);
    }
    let mons = win.available_monitors().unwrap_or_default();
    let mon = pantalla
        .and_then(|n| mons.iter().find(|m| m.name().is_some_and(|x| x == n)).cloned())
        .or_else(|| win.primary_monitor().ok().flatten())
        .or_else(|| mons.first().cloned());
    if let Some(m) = mon {
        cubrir(&win, &m);
    }
    win.show()?; // la ventana tiene que existir antes de dejar pasar los clics
    #[cfg(all(target_os = "linux", feature = "capa"))]
    if capa {
        super::capa::zonas(&win, false, true, &[]);
        marcar_toques(app, &win);
        return Ok(());
    }
    let _ = win.set_ignore_cursor_events(true);
    subir(&win);
    Ok(())
}
