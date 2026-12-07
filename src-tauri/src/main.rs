//! Wakfu Companion: la app compañera y el overlay de combate en un solo programa (Tauri).
//!
//! - La ventana «app» es la app compañera (`index.html`, interfaz Leptos de ui/dist). Al cerrarla
//!   se cierra todo.
//! - La ventana «overlay» (`index.html?vista=overlay`) es transparente, cubre un monitor y dibuja
//!   los módulos. Fuera de los módulos deja pasar los clics al juego (hilos.rs) y solo se ve
//!   mientras Wakfu es la ventana activa (ventanas/juego.rs).
//!
//! Regla número uno: solo lee los logs del juego (los abre en solo lectura y los cierra enseguida).
//! Jamás escribe nada en la carpeta del juego ni toca su proceso o sus ventanas. Lo propio va a
//! ~/.config/wakfu-overlay/ (%APPDATA%\wakfu-overlay en Windows).

#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, RwLock};
use std::time::Duration;

use tauri::{Manager, WindowEvent};
use wakfu_combate::Core;
use wakfu_logs::{config_dir, default_log_dir};

mod bandeja;
mod comandos;
mod estado;
mod hilos;
mod primer_plano;
mod protocolo;
mod ventanas;

use estado::{Estado, Zonas};
use ventanas::app::APP;

/// Carpeta raíz del proyecto (la que tiene assets/ y data/).
fn raiz_proyecto() -> PathBuf {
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

struct Args {
    log: PathBuf,
    desde_el_principio: bool,
    wayland: bool,
    x11: bool,
    intervalo: u64,
    editar: bool,
    solo_overlay: bool,
    pantalla_fija: bool,
}

fn leer_args() -> Args {
    let v: Vec<String> = std::env::args().skip(1).collect();
    let has = |f: &str| v.iter().any(|a| a == f);
    let val = |f: &str| v.iter().position(|a| a == f).and_then(|i| v.get(i + 1)).cloned();
    if has("--help") || has("-h") {
        println!(
            "Wakfu Companion: app compañera + overlay de combate (solo lee los logs del juego).\n\n\
             Uso: wakfu-companion [--log RUTA] [--solo-nuevos] [--editar] [--solo-overlay] [--intervalo MS] [--pantalla-fija] [--wayland] [--x11]\n\n\
             \x20 --log RUTA       carpeta de los logs o un wakfu.log concreto\n\
             \x20 --solo-nuevos    no leer los combates que ya estaban en los logs\n\
             \x20 --editar         abrir el overlay en modo edición\n\
             \x20 --solo-overlay   no abrir la ventana de la app\n\
             \x20 --intervalo MS   cada cuánto se leen los logs (300 por defecto, mínimo 100)\n\
             \x20 --pantalla-fija  el overlay no sigue a la ventana de Wakfu: se queda en su pantalla\n\
             \x20 --wayland        no forzar X11 en Wayland\n\
             \x20 --x11            usar X11 aunque haya overlay nativo de Wayland\n\n\
             El resumen sin ventana ahora es: wakfu-tools resumen [--log RUTA] [--todos]\n"
        );
        std::process::exit(0);
    }
    if has("--resumen") {
        eprintln!("--resumen ahora vive en las herramientas: wakfu-tools resumen [--log RUTA] [--todos]");
        std::process::exit(2);
    }
    Args {
        log: val("--log").map(PathBuf::from).unwrap_or_else(default_log_dir),
        desde_el_principio: !has("--solo-nuevos"),
        wayland: has("--wayland"),
        x11: has("--x11"),
        intervalo: val("--intervalo").and_then(|s| s.parse().ok()).unwrap_or(300),
        editar: has("--editar"),
        solo_overlay: has("--solo-overlay"),
        pantalla_fija: has("--pantalla-fija"),
    }
}

/// Abre la base de datos. La primera vez copia en ella los datos de la versión anterior de la app
/// (`~/.config/wakfu-overlay/datos/*.json`), que se quedan donde estaban.
fn abrir_almacen(dir_propio: &std::path::Path) -> Result<wakfu_almacen::Almacen, String> {
    let mut almacen = wakfu_almacen::Almacen::abrir(&dir_propio.join("companion.db")).map_err(|e| e.to_string())?;
    let antiguos = dir_propio.join("datos");
    if almacen.esta_vacia().map_err(|e| e.to_string())? && antiguos.is_dir() {
        match almacen.importar_json_antiguo(&antiguos) {
            Ok(r) => eprintln!("[datos] copiados los datos anteriores a companion.db: {r:?}"),
            Err(e) => eprintln!("[datos] no pude copiar los datos anteriores: {e}"),
        }
    }
    Ok(almacen)
}

fn main() {
    let args = leer_args();
    if !args.log.exists() {
        // la app sigue sirviendo sin el juego (builds, mazmorras, misiones…); los combates salen
        // en cuanto aparezca la carpeta
        eprintln!(
            "[logs] no encuentro los logs de Wakfu en {} (usa --log para indicar la carpeta): la app abre igual, sin combates",
            args.log.display()
        );
    }
    let raiz = raiz_proyecto();
    let dir_propio = config_dir();
    let core = Core::new(&args.log, args.desde_el_principio, &raiz.join("assets"), &raiz.join("data/monstruos.txt"), Some(dir_propio.clone()));

    let almacen = match abrir_almacen(&dir_propio) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("No pude abrir la base de datos: {e}");
            std::process::exit(1);
        }
    };
    // catálogo de objetos (data/catalogo/); si aún no se descargó, la app lo dice y sigue
    let catalogo = match wakfu_catalogo::Catalogo::cargar(&raiz.join("data")) {
        Ok(c) => Some(std::sync::Arc::new(c)),
        Err(e) => {
            eprintln!("[catálogo] sin catálogo de objetos ({e}): ejecuta `wakfu-tools descargar --solo catalogo`");
            None
        }
    };

    #[cfg(target_os = "linux")]
    {
        // "siempre encima" y transparencia fiables sobre Wakfu (que va por XWayland)
        // con la función `capa` se usa Wayland de verdad: el overlay va en la capa del compositor
        let forzar_x11 = args.x11 || (!args.wayland && !cfg!(feature = "capa"));
        if std::env::var_os("WAYLAND_DISPLAY").is_some() && forzar_x11 && std::env::var_os("GDK_BACKEND").is_none() {
            std::env::set_var("GDK_BACKEND", "x11");
        }
        // con gráficas NVIDIA, WebKitGTK puede quedarse en blanco sin esto
        if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
        // en una ventana transparente, la composición acelerada de WebKitGTK repinta mal lo que
        // cambia al pasar el ratón (trozos del overlay que se borran); `=0` en el entorno la deja puesta
        if std::env::var_os("WEBKIT_DISABLE_COMPOSITING_MODE").is_none() {
            std::env::set_var("WEBKIT_DISABLE_COMPOSITING_MODE", "1");
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = (args.wayland, args.x11);

    let pantalla = comandos::overlay::pantalla_guardada();
    let editar = args.editar;
    let solo_overlay = args.solo_overlay;
    let seguir_juego = !args.pantalla_fija;
    let cada = Duration::from_millis(args.intervalo.max(100));

    let resultado = tauri::Builder::default()
        // abrirlo otra vez desde el escritorio solo trae la app al frente (no un segundo overlay)
        .plugin(tauri_plugin_single_instance::init(|app, _, _| ventanas::app::mostrar(app)))
        .manage(Estado {
            combate: Mutex::new(core),
            almacen: Mutex::new(almacen),
            logs: args.log.clone(),
            catalogo: RwLock::new(catalogo),
            botin: Mutex::new(wakfu_botin::Detector::new()),
            zonas: Mutex::new(Zonas::default()),
            en_juego: AtomicBool::new(true),
            toque_overlay: std::sync::atomic::AtomicU64::new(0),
            raton_overlay: std::sync::atomic::AtomicBool::new(false),
            raiz,
            recortes: Mutex::new(HashMap::new()),
            item_paso: Mutex::new(None),
        })
        .register_uri_scheme_protocol("wo", |ctx, req| protocolo::servir(&ctx.app_handle().state::<Estado>(), &req))
        .invoke_handler(tauri::generate_handler![
            comandos::combate::combate_vista,
            comandos::overlay::overlay_zonas,
            comandos::overlay::overlay_ajustes,
            comandos::overlay::overlay_guardar_ajustes,
            comandos::overlay::overlay_pantallas,
            comandos::overlay::overlay_usar_pantalla,
            comandos::overlay::overlay_en_juego,
            comandos::overlay::overlay_menu,
            comandos::overlay::overlay_paso,
            comandos::overlay::app_registro,
            comandos::overlay::app_salir,
            comandos::overlay::app_mostrar,
            comandos::botin::botin_avisos,
            comandos::botin::botin_visto,
            comandos::botin::botin_vistos,
            comandos::almacen::almacen_listar,
            comandos::almacen::almacen_obtener,
            comandos::almacen::almacen_guardar,
            comandos::almacen::almacen_actualizar,
            comandos::almacen::almacen_borrar,
            comandos::almacen::almacen_pieza_tengo,
            comandos::almacen::almacen_importar_antiguo,
            comandos::pasadas::pasadas_detectar,
            comandos::pasadas::pasadas_confirmar,
            comandos::pasadas::pasadas_descartar,
            comandos::pasadas::pasadas_reabrir,
            comandos::pasadas::pasadas_completar,
            comandos::pasadas::pasadas_subir_niveles,
            comandos::catalogo::catalogo_estado,
            comandos::catalogo::catalogo_recargar,
            comandos::catalogo::catalogo_buscar,
            comandos::catalogo::catalogo_objeto,
            comandos::catalogo::catalogo_por_nombre,
            comandos::catalogo::catalogo_ranuras,
            comandos::catalogo::catalogo_tipos,
            comandos::catalogo::catalogo_stats,
            comandos::catalogo::catalogo_runas,
            comandos::catalogo::catalogo_niveles_runa,
            comandos::catalogo::catalogo_sublimaciones,
            comandos::builds::builds_calcular,
            comandos::builds::builds_validar,
            comandos::builds::builds_danio,
            comandos::builds::builds_aptitudes,
            comandos::builds::builds_limites_aptitudes,
            comandos::wakfuli::wakfuli_importar,
        ])
        // el overlay vive mientras la app está abierta
        .on_window_event(|w, ev| {
            if w.label() == APP && matches!(ev, WindowEvent::Destroyed) {
                w.app_handle().exit(0);
            }
        })
        .setup(move |app| {
            ventanas::overlay::construir(app.handle(), editar, pantalla.as_deref())?;
            if let Err(e) = bandeja::construir(app.handle()) {
                eprintln!("Sin icono en la bandeja ({e}): usa clic derecho en un módulo para editar o salir.");
            }
            if !solo_overlay {
                ventanas::app::construir(app.handle())?;
            }
            hilos::lector(app.handle().clone(), cada);
            hilos::paso_de_clics(app.handle().clone());
            hilos::vigilar_juego(app.handle().clone(), seguir_juego);
            Ok(())
        })
        .run(tauri::generate_context!());
    if let Err(e) = resultado {
        eprintln!("No se pudo abrir Wakfu Companion: {e}");
        std::process::exit(1);
    }
}
