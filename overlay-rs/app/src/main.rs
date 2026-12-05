//! Wakfu Companion: la app compañera y el overlay de combate en un solo programa (Tauri).
//!
//! - La ventana «app» es la app compañera (app/wakfu-companion.html). Al cerrarla se cierra todo.
//! - La ventana «overlay» es transparente, cubre la pantalla del juego y dibuja los módulos
//!   sueltos (HTML/CSS en ui/). Fuera de los módulos deja pasar los clics al juego: un hilo
//!   mira dónde está el ratón y solo acepta clics encima de un módulo. Solo se ve mientras
//!   Wakfu es la ventana activa (src/juego.rs).
//!
//! Solo lee los logs del juego. Lo único que escribe es lo suyo en ~/.config/wakfu-overlay/
//! (%APPDATA%\wakfu-overlay en Windows): la disposición del overlay, las cazas y los datos de la app.

#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

use std::collections::HashMap;
use std::fs;
use std::io::Cursor;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use serde::Serialize;
use tauri::http::{Request, Response, StatusCode};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalSize, State, Url, WebviewUrl, WebviewWindowBuilder, WindowEvent, Wry};
use wakfu_core::logs::{config_dir, default_log_dir};
use wakfu_core::view::{View, ViewReq};
use wakfu_core::Core;

mod juego;

const WINDOW: &str = "overlay";
const APP: &str = "app";
/// la app compañera, servida desde la carpeta app/ del proyecto
const APP_PAGE: &str = "app/wakfu-companion.html";

/// Zonas donde la ventana acepta el ratón (en px CSS, relativas a la ventana).
#[derive(Default)]
struct Zones {
    rects: Vec<[f64; 4]>,
    /// editando el diseño: toda la pantalla acepta el ratón
    all: bool,
    /// "dejar pasar los clics": nunca acepta el ratón (salvo editando)
    passthrough: bool,
}

struct AppState {
    core: Mutex<Core>,
    zones: Mutex<Zones>,
    root: PathBuf,
    assets: PathBuf,
    /// Wakfu es la ventana activa (o no se puede saber: entonces siempre true)
    in_game: AtomicBool,
    trimmed: Mutex<HashMap<String, Vec<u8>>>,
    passthrough_item: Mutex<Option<CheckMenuItem<Wry>>>,
}

fn settings_path() -> PathBuf {
    config_dir().join("overlay.json")
}

/// Datos de la app compañera: un archivo JSON por colección.
fn data_dir() -> PathBuf {
    config_dir().join("datos")
}

fn write_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension("json.part");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)
}

/// Carpeta raíz del proyecto (la que tiene assets/ y data/).
fn project_root() -> PathBuf {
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
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

// ── comandos que llama la interfaz ─────────────────────────────────────────────

#[tauri::command]
fn vista(state: State<AppState>, req: ViewReq) -> View {
    if std::env::var_os("WAKFU_DEBUG").is_some() {
        eprintln!("[debug] vista {:?}", req);
    }
    state.core.lock().unwrap().view(&req)
}

#[tauri::command]
fn zonas(state: State<AppState>, rects: Vec<[f64; 4]>, todo: bool, paso: bool) {
    let mut z = state.zones.lock().unwrap();
    z.rects = rects;
    z.all = todo;
    if z.passthrough != paso {
        z.passthrough = paso;
        if let Some(item) = state.passthrough_item.lock().unwrap().as_ref() {
            let _ = item.set_checked(paso);
        }
    }
}

#[tauri::command]
fn ajustes() -> Option<String> {
    fs::read_to_string(settings_path()).ok()
}

#[tauri::command]
fn guardar_ajustes(json: String) -> Result<(), String> {
    serde_json::from_str::<serde_json::Value>(&json).map_err(|e| e.to_string())?;
    write_atomic(&settings_path(), &json).map_err(|e| e.to_string())
}

/// Todas las colecciones de la app: { colección: { id: documento } }.
#[tauri::command]
fn datos_leer() -> serde_json::Map<String, serde_json::Value> {
    let mut out = serde_json::Map::new();
    let Ok(dir) = fs::read_dir(data_dir()) else { return out };
    for e in dir.flatten() {
        let path = e.path();
        if path.extension().is_some_and(|x| x == "json") {
            let (Some(col), Ok(text)) = (path.file_stem().and_then(|s| s.to_str()), fs::read_to_string(&path)) else { continue };
            match serde_json::from_str::<serde_json::Value>(&text) {
                Ok(v @ serde_json::Value::Object(_)) => {
                    out.insert(col.to_string(), v);
                }
                _ => eprintln!("[datos] no pude leer {} (lo dejo como está)", path.display()),
            }
        }
    }
    out
}

/// Guarda una colección entera. La versión anterior queda en <colección>.json.anterior.
#[tauri::command]
fn datos_guardar(col: String, docs: serde_json::Value) -> Result<(), String> {
    let ok = !col.is_empty() && col.len() < 64 && col.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if !ok || !docs.is_object() {
        return Err(format!("colección no válida: {col}"));
    }
    let path = data_dir().join(format!("{col}.json"));
    let text = serde_json::to_string_pretty(&docs).map_err(|e| e.to_string())?;
    if path.exists() {
        let _ = fs::copy(&path, path.with_extension("json.anterior"));
    }
    write_atomic(&path, &text).map_err(|e| e.to_string())
}

#[tauri::command]
fn en_juego(state: State<AppState>) -> bool {
    state.in_game.load(Ordering::Relaxed)
}

#[derive(Serialize)]
struct Screen {
    name: String,
    width: u32,
    height: u32,
    current: bool,
}

#[tauri::command]
fn pantallas(app: AppHandle) -> Vec<Screen> {
    let Some(win) = app.get_webview_window(WINDOW) else { return Vec::new() };
    let cur = win.current_monitor().ok().flatten().and_then(|m| m.name().cloned());
    win.available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| Screen {
            name: m.name().cloned().unwrap_or_default(),
            width: m.size().width,
            height: m.size().height,
            current: m.name().cloned() == cur,
        })
        .collect()
}

#[tauri::command]
fn usar_pantalla(app: AppHandle, name: String) {
    if let Some(win) = app.get_webview_window(WINDOW) {
        if let Some(m) = win.available_monitors().unwrap_or_default().into_iter().find(|m| m.name() == Some(&name)) {
            cover(&win, &m);
        }
    }
}

/// Mensajes de la interfaz (errores, comprobaciones) a la terminal.
#[tauri::command]
fn registro(msg: String) {
    eprintln!("[interfaz] {msg}");
}

#[tauri::command]
fn salir(app: AppHandle) {
    app.exit(0);
}

fn cover(win: &tauri::WebviewWindow, m: &Monitor) {
    let _ = win.set_position(PhysicalPosition::new(m.position().x, m.position().y));
    let _ = win.set_size(PhysicalSize::new(m.size().width, m.size().height));
}

fn next_monitor(app: &AppHandle) {
    let Some(win) = app.get_webview_window(WINDOW) else { return };
    let mons = win.available_monitors().unwrap_or_default();
    if mons.len() < 2 {
        return;
    }
    let cur = win.current_monitor().ok().flatten().and_then(|m| m.name().cloned());
    let i = mons.iter().position(|m| m.name().cloned() == cur).unwrap_or(0);
    let next = &mons[(i + 1) % mons.len()];
    cover(&win, next);
    let _ = win.emit("pantalla", next.name().cloned().unwrap_or_default());
}

// ── imágenes y letras del proyecto (wo://localhost/img/..., wo://localhost/fonts/...) ──

fn content_type(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "ttf" => "font/ttf",
        "woff2" => "font/woff2",
        "svg" => "image/svg+xml",
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        _ => "application/octet-stream",
    }
}

/// Recorta el borde transparente (las imágenes de monstruos traen mucho aire alrededor).
fn trim_png(bytes: &[u8]) -> Option<Vec<u8>> {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for (x, y, p) in img.enumerate_pixels() {
        if p[3] > 8 {
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
    }
    if x1 < x0 || y1 < y0 {
        return None;
    }
    let sub = image::imageops::crop_imm(&img, x0, y0, x1 - x0 + 1, y1 - y0 + 1).to_image();
    let mut out = Cursor::new(Vec::new());
    sub.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

fn serve(state: &AppState, req: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let not_found = || Response::builder().status(StatusCode::NOT_FOUND).body(Vec::new()).unwrap();
    let rel = req.uri().path().trim_start_matches('/');
    let rel = percent_decode(rel);
    let safe = Path::new(&rel).components().all(|c| matches!(c, Component::Normal(_)));
    if rel.is_empty() || !safe {
        return not_found();
    }
    if std::env::var_os("WAKFU_DEBUG").is_some() {
        eprintln!("[debug] wo {}", req.uri());
    }
    // la app compañera se lee del disco en cada carga: se puede cambiar sin recompilar
    if rel.starts_with("app/") {
        return match fs::read(state.root.join(&rel)) {
            Ok(b) => Response::builder().header("Content-Type", content_type(&rel)).header("Cache-Control", "no-cache").body(b).unwrap(),
            Err(_) => not_found(),
        };
    }
    let trim = req.uri().query().is_some_and(|q| q.contains("trim"));
    let body = if trim {
        let mut cache = state.trimmed.lock().unwrap();
        if let Some(b) = cache.get(&rel) {
            Some(b.clone())
        } else {
            let b = fs::read(state.assets.join(&rel)).ok().map(|raw| trim_png(&raw).unwrap_or(raw));
            if let Some(b) = &b {
                cache.insert(rel.clone(), b.clone());
            }
            b
        }
    } else {
        fs::read(state.assets.join(&rel)).ok()
    };
    match body {
        Some(b) => Response::builder()
            .header("Content-Type", content_type(&rel))
            .header("Access-Control-Allow-Origin", "*")
            .header("Cache-Control", "max-age=86400")
            .body(b)
            .unwrap(),
        None => not_found(),
    }
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

// ── hilos: lectura de logs y paso de clics ─────────────────────────────────────

fn spawn_reader(app: AppHandle, every: Duration) {
    thread::spawn(move || loop {
        let changed = {
            let state = app.state::<AppState>();
            let mut core = state.core.lock().unwrap();
            let before = core.version;
            core.poll();
            (core.version != before).then_some(core.version)
        };
        if let Some(v) = changed {
            let _ = app.emit("cambio", v);
        }
        thread::sleep(every);
    });
}

/// Solo acepta el ratón cuando está encima de un módulo; el resto de la pantalla es del juego.
fn spawn_hit_test(app: AppHandle) {
    thread::spawn(move || {
        let mut capturing: Option<bool> = None;
        loop {
            thread::sleep(Duration::from_millis(35));
            let Some(win) = app.get_webview_window(WINDOW) else { continue };
            // copiar las zonas y soltar el candado ANTES de hablar con la ventana: la ventana
            // atiende los comandos en el hilo principal, que también necesita este candado
            let (all, passthrough, rects) = {
                let state = app.state::<AppState>();
                let z = state.zones.lock().unwrap();
                (z.all, z.passthrough, z.rects.clone())
            };
            let in_game = app.state::<AppState>().in_game.load(Ordering::Relaxed);
            let want = if all {
                true
            } else if passthrough || rects.is_empty() || !in_game {
                false
            } else {
                match (win.cursor_position(), win.outer_position(), win.scale_factor()) {
                    (Ok(c), Ok(p), Ok(k)) => {
                        let (x, y) = ((c.x - p.x as f64) / k, (c.y - p.y as f64) / k);
                        rects.iter().any(|r| x >= r[0] && y >= r[1] && x <= r[0] + r[2] && y <= r[1] + r[3])
                    }
                    _ => capturing.unwrap_or(false),
                }
            };
            if capturing != Some(want) {
                if win.set_ignore_cursor_events(!want).is_ok() {
                    capturing = Some(want);
                }
            }
        }
    });
}

/// Mira cuál es la ventana activa y avisa al overlay cuando Wakfu entra o sale del primer plano.
fn spawn_game_watch(app: AppHandle) {
    let Some(det) = juego::Detector::new() else {
        eprintln!("[juego] no puedo saber qué ventana está activa: el overlay se verá siempre");
        return;
    };
    app.state::<AppState>().in_game.store(false, Ordering::Relaxed);
    thread::spawn(move || {
        let mut last: Option<juego::Activa> = None;
        let mut shown: Option<bool> = None;
        loop {
            if let Some(a) = det.activa() {
                if last.as_ref() != Some(&a) {
                    if std::env::var_os("WAKFU_DEBUG").is_some() {
                        eprintln!("[juego] activa: clase «{}», título «{}», pid {} → {}", a.clase, a.titulo, a.pid, if a.juego { "Wakfu" } else { "otra" });
                    }
                    last = Some(a.clone());
                }
                if shown != Some(a.juego) {
                    if a.juego {
                        eprintln!("[juego] Wakfu en primer plano (clase «{}»): se muestra el overlay", a.clase);
                    }
                    app.state::<AppState>().in_game.store(a.juego, Ordering::Relaxed);
                    let _ = app.emit("juego", a.juego);
                    shown = Some(a.juego);
                }
            }
            thread::sleep(Duration::from_millis(250));
        }
    });
}

/// Enlaces de la app (Wakfuli, etc.): se abren en el navegador, no dentro de la app.
fn open_outside(url: &Url) {
    if !matches!(url.scheme(), "http" | "https") {
        return;
    }
    #[cfg(target_os = "linux")]
    let r = std::process::Command::new("xdg-open").arg(url.as_str()).spawn();
    #[cfg(target_os = "windows")]
    let r = std::process::Command::new("explorer").arg(url.as_str()).spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(url.as_str()).spawn();
    if let Err(e) = r {
        eprintln!("no pude abrir {url}: {e}");
    }
}

fn app_url() -> Url {
    let base = if cfg!(windows) { "http://wo.localhost/" } else { "wo://localhost/" };
    Url::parse(base).unwrap().join(APP_PAGE).unwrap()
}

fn show_app(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(APP) {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn build_app_window(app: &AppHandle) -> tauri::Result<()> {
    let own = |u: &Url| u.scheme() == "wo" || u.host_str() == Some("wo.localhost") || u.scheme() == "about";
    WebviewWindowBuilder::new(app, APP, WebviewUrl::CustomProtocol(app_url()))
        .title("Wakfu Companion")
        .inner_size(1440.0, 920.0)
        .min_inner_size(900.0, 600.0)
        .center()
        .initialization_script(include_str!("datos.js"))
        .on_navigation(move |u| {
            if own(u) {
                return true;
            }
            open_outside(u);
            false
        })
        .on_new_window(|u, _| {
            open_outside(&u);
            NewWindowResponse::Deny
        })
        .build()?;
    Ok(())
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "app", "Abrir la app", true, None::<&str>)?;
    let edit = MenuItem::with_id(app, "editar", "Editar diseño del overlay", true, None::<&str>)?;
    let pass = CheckMenuItem::with_id(app, "paso", "Dejar pasar los clics al juego", true, false, None::<&str>)?;
    let screen = MenuItem::with_id(app, "pantalla", "Pasar a la otra pantalla", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "salir", "Salir", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let sep0 = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&open, &sep0, &edit, &pass, &screen, &sep, &quit])?;
    *app.state::<AppState>().passthrough_item.lock().unwrap() = Some(pass);
    let mut tray =
        TrayIconBuilder::with_id("wakfu-overlay").tooltip("Wakfu Companion").menu(&menu).on_menu_event(|app, ev| match ev.id().as_ref() {
            "salir" => app.exit(0),
            "app" => show_app(app),
            "pantalla" => next_monitor(app),
            id => {
                let _ = app.emit("menu", id.to_string());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

struct Args {
    log: PathBuf,
    from_start: bool,
    summary: bool,
    all: bool,
    wayland: bool,
    every: u64,
    edit: bool,
    overlay_only: bool,
}

fn parse_args() -> Args {
    let v: Vec<String> = std::env::args().skip(1).collect();
    let has = |f: &str| v.iter().any(|a| a == f);
    let val = |f: &str| v.iter().position(|a| a == f).and_then(|i| v.get(i + 1)).cloned();
    if has("--help") || has("-h") {
        println!(
            "Overlay de combate para Wakfu (solo lee los logs del juego).\n\n\
             Uso: wakfu-overlay [--log RUTA] [--solo-nuevos] [--editar] [--solo-overlay] [--intervalo MS] [--wayland]\n\
             \x20     wakfu-overlay --resumen [--todos]     sin ventana: imprime los combates\n"
        );
        std::process::exit(0);
    }
    Args {
        log: val("--log").map(PathBuf::from).unwrap_or_else(default_log_dir),
        from_start: !has("--solo-nuevos"),
        summary: has("--resumen"),
        all: has("--todos"),
        wayland: has("--wayland"),
        every: val("--intervalo").and_then(|s| s.parse().ok()).unwrap_or(300),
        edit: has("--editar"),
        overlay_only: has("--solo-overlay"),
    }
}

fn main() {
    let args = parse_args();
    if !args.log.exists() {
        eprintln!("No encuentro los logs en: {}\nUsa --log para indicar la carpeta.", args.log.display());
        std::process::exit(1);
    }
    let root = project_root();
    let assets = root.join("assets");
    let state_dir = (!args.summary).then(config_dir);
    let mut core = Core::new(&args.log, args.from_start, &assets, &root.join("data/monstruos.txt"), state_dir);
    if args.summary {
        core.poll();
        print!("{}", core.summary(!args.all));
        return;
    }

    #[cfg(target_os = "linux")]
    {
        // "siempre encima" y transparencia fiables sobre Wakfu (que va por XWayland)
        if std::env::var_os("WAYLAND_DISPLAY").is_some() && !args.wayland && std::env::var_os("GDK_BACKEND").is_none() {
            std::env::set_var("GDK_BACKEND", "x11");
        }
        // con gráficas NVIDIA, WebKitGTK puede quedarse en blanco sin esto
        if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
    }

    let saved_screen: Option<String> = fs::read_to_string(settings_path())
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("pantalla").and_then(|p| p.as_str()).map(str::to_string));
    let start_edit = args.edit;
    let overlay_only = args.overlay_only;
    let every = Duration::from_millis(args.every.max(100));

    tauri::Builder::default()
        // abrirlo otra vez desde el escritorio solo trae la app al frente (no un segundo overlay)
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_app(app)))
        .manage(AppState {
            core: Mutex::new(core),
            zones: Mutex::new(Zones::default()),
            root,
            assets,
            in_game: AtomicBool::new(true),
            trimmed: Mutex::new(HashMap::new()),
            passthrough_item: Mutex::new(None),
        })
        .register_uri_scheme_protocol("wo", |ctx, req| serve(&ctx.app_handle().state::<AppState>(), &req))
        .invoke_handler(tauri::generate_handler![
            vista,
            zonas,
            ajustes,
            guardar_ajustes,
            pantallas,
            usar_pantalla,
            registro,
            salir,
            datos_leer,
            datos_guardar,
            en_juego
        ])
        // el overlay vive mientras la app está abierta
        .on_window_event(|w, ev| {
            if w.label() == APP && matches!(ev, WindowEvent::Destroyed) {
                w.app_handle().exit(0);
            }
        })
        .setup(move |app| {
            let url = if start_edit { "index.html?editar=1" } else { "index.html" };
            let win = WebviewWindowBuilder::new(app, WINDOW, WebviewUrl::App(url.into()))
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
            let mons = win.available_monitors().unwrap_or_default();
            let mon = saved_screen
                .as_ref()
                .and_then(|n| mons.iter().find(|m| m.name() == Some(n)).cloned())
                .or_else(|| win.primary_monitor().ok().flatten())
                .or_else(|| mons.first().cloned());
            if let Some(m) = mon {
                cover(&win, &m);
            }
            win.show()?; // la ventana tiene que existir antes de dejar pasar los clics
            let _ = win.set_ignore_cursor_events(true);
            if let Err(e) = build_tray(app.handle()) {
                eprintln!("Sin icono en la bandeja ({e}): usa clic derecho en un módulo para editar o salir.");
            }
            if !overlay_only {
                build_app_window(app.handle())?;
            }
            spawn_reader(app.handle().clone(), every);
            spawn_hit_test(app.handle().clone());
            spawn_game_watch(app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("no se pudo abrir el overlay");
}
