//! Hilos de fondo:
//! - [`lector`]: lee los logs (solo lectura), emite `cambio` y pasa las líneas nuevas de
//!   `[Información (juego)]` al detector de botín (emite `aviso`).
//! - [`paso_de_clics`]: el overlay solo acepta el ratón encima de un módulo.
//! - [`vigilar_juego`]: avisa (`juego`) cuando Wakfu entra o sale del primer plano y lleva el
//!   overlay al monitor donde está la ventana de Wakfu activa.
//!
//! Nunca se tiene un candado cogido mientras se habla con una ventana.

use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager};
use wakfu_botin::Detector;
use wakfu_modelo::builds::Build;

use crate::estado::Estado;
use crate::ventanas::juego;
use crate::ventanas::overlay::OVERLAY;

pub fn ahora_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Margen tras tocar el overlay en el que una pérdida de foco de Wakfu se atribuye al overlay.
const MARGEN_TOQUE_MS: u64 = 1500;

fn depurando() -> bool {
    std::env::var_os("WAKFU_DEBUG").is_some()
}

/// Builds y personajes (id, nombre) del almacén, para el detector de botín.
pub fn builds_y_personajes(estado: &Estado) -> (Vec<Build>, Vec<(String, String)>) {
    let Ok(almacen) = estado.almacen.lock() else { return (Vec::new(), Vec::new()) };
    let builds = almacen.builds().unwrap_or_else(|e| {
        eprintln!("[botín] no pude leer las builds: {e}");
        Vec::new()
    });
    let personajes = almacen
        .personajes()
        .map(|v| v.into_iter().map(|p| (p.id, p.nombre)).collect())
        .unwrap_or_else(|e| {
            eprintln!("[botín] no pude leer los personajes: {e}");
            Vec::new()
        });
    (builds, personajes)
}

/// Lee los logs cada `cada`. La primera pasada lee lo que ya estaba escrito (para los combates),
/// pero al botín solo llegan las líneas escritas después de abrir el programa: wakfu-logs marca
/// como viejo todo lo que había en cada archivo al verlo por primera vez y `poll_lineas` solo
/// devuelve las nuevas en `info_nuevas`.
pub fn lector(app: AppHandle, cada: Duration) {
    thread::spawn(move || loop {
        let estado = app.state::<Estado>();
        let (cambio, info) = match estado.combate.lock() {
            Ok(mut core) => {
                let antes = core.version;
                let lectura = core.poll_lineas();
                ((core.version != antes).then_some(core.version), lectura.info_nuevas)
            }
            Err(_) => (None, Vec::new()),
        };
        if let Some(v) = cambio {
            let _ = app.emit("cambio", v);
        }
        let recogidas: Vec<_> = info.into_iter().filter(|l| Detector::parece_botin(&l.linea)).collect();
        if !recogidas.is_empty() {
            let (builds, personajes) = builds_y_personajes(&estado);
            for l in recogidas {
                let aviso = match estado.botin.lock() {
                    Ok(mut d) => d.linea(&l.linea, l.referencia, &builds, &personajes),
                    Err(_) => None,
                };
                let Some(aviso) = aviso else { continue };
                if depurando() {
                    eprintln!("[botín] {:?}: {} x{}", aviso.tipo, aviso.objeto, aviso.cantidad);
                }
                if let Ok(mut a) = estado.almacen.lock() {
                    if let Err(e) = a.guardar_aviso(&aviso) {
                        eprintln!("[botín] no pude guardar el aviso: {e}");
                    }
                }
                let _ = app.emit("aviso", &aviso);
                let _ = app.emit("datos", "avisos");
            }
        }
        thread::sleep(cada);
    });
}

/// Solo acepta el ratón cuando está encima de un módulo; el resto de la pantalla es del juego.
pub fn paso_de_clics(app: AppHandle) {
    thread::spawn(move || {
        let mut capturando: Option<bool> = None;
        loop {
            thread::sleep(Duration::from_millis(35));
            let Some(win) = app.get_webview_window(OVERLAY) else { continue };
            if crate::ventanas::overlay::en_capa() {
                return; // en la capa de Wayland la zona de clics la pone overlay_zonas
            }
            // copiar las zonas y soltar el candado ANTES de hablar con la ventana: la ventana
            // atiende los comandos en el hilo principal, que también necesita este candado
            let (todo, paso, rects) = {
                let estado = app.state::<Estado>();
                let Ok(z) = estado.zonas.lock() else { continue };
                (z.todo, z.paso, z.rects.clone())
            };
            let en_juego = app.state::<Estado>().en_juego.load(Ordering::Relaxed);
            let quiero = if todo {
                true
            } else if paso || rects.is_empty() || !en_juego {
                false
            } else {
                match (win.cursor_position(), win.outer_position(), win.scale_factor()) {
                    (Ok(c), Ok(p), Ok(k)) => {
                        let (x, y) = ((c.x - p.x as f64) / k, (c.y - p.y as f64) / k);
                        rects.iter().any(|r| x >= r[0] && y >= r[1] && x <= r[0] + r[2] && y <= r[1] + r[3])
                    }
                    _ => capturando.unwrap_or(false),
                }
            };
            if quiero {
                app.state::<Estado>().toque_overlay.store(ahora_ms(), Ordering::Relaxed);
            }
            if capturando != Some(quiero) && win.set_ignore_cursor_events(!quiero).is_ok() {
                capturando = Some(quiero);
            }
        }
    });
}

/// Mira cuál es la ventana activa y avisa cuando Wakfu entra o sale del primer plano.
/// Con `seguir`, el overlay se va al monitor de la ventana de Wakfu activa (con varios clientes en
/// varias pantallas, sale en la del que estés usando). Solo lee propiedades de las ventanas: no toca ninguna.
pub fn vigilar_juego(app: AppHandle, seguir: bool) {
    let Some(det) = juego::Detector::new() else {
        eprintln!("[juego] no puedo saber qué ventana está activa: el overlay se verá siempre");
        return;
    };
    app.state::<Estado>().en_juego.store(false, Ordering::Relaxed);
    thread::spawn(move || {
        let mut ultima: Option<juego::Activa> = None;
        let mut visto: Option<bool> = None;
        // ventana que se activó al tocar el overlay: mientras siga activa, se sigue «en el juego»
        let mut por_overlay: Option<u32> = None;
        // monitor (o posición) de Wakfu al que ya se llevó el overlay
        let mut llevado: Option<juego::Lugar> = None;
        loop {
            if let Some(mut a) = det.activa() {
                // En KWin (Wayland) tocar el overlay puede quitarle la activación a Wakfu aunque el
                // overlay no coja el foco: si pasa justo al tocarlo, no cuenta como salir del juego.
                if a.juego {
                    por_overlay = None;
                } else if por_overlay == Some(a.ventana) {
                    a.juego = true;
                } else {
                    let toque = app.state::<Estado>().toque_overlay.load(Ordering::Relaxed);
                    if visto == Some(true) && ahora_ms().saturating_sub(toque) <= MARGEN_TOQUE_MS {
                        if depurando() {
                            eprintln!("[juego] la ventana activa cambió al tocar el overlay: se sigue en el juego");
                        }
                        por_overlay = Some(a.ventana);
                        a.juego = true;
                    } else {
                        por_overlay = None;
                    }
                }
                if ultima.as_ref() != Some(&a) {
                    if depurando() {
                        eprintln!(
                            "[juego] activa: clase «{}», título «{}», pid {} → {}",
                            a.clase,
                            a.titulo,
                            a.pid,
                            if a.juego { "Wakfu" } else { "otra" }
                        );
                    }
                    ultima = Some(a.clone());
                }
                if visto != Some(a.juego) {
                    if a.juego {
                        eprintln!("[juego] Wakfu en primer plano (clase «{}»): se muestra el overlay", a.clase);
                    } else if visto.is_some() {
                        // para saber qué le quitó el primer plano si el overlay desaparece sin motivo
                        eprintln!(
                            "[juego] Wakfu deja el primer plano: ahora está activa la ventana {} (clase «{}», título «{}»): se oculta el overlay",
                            a.ventana, a.clase, a.titulo
                        );
                    }
                    app.state::<Estado>().en_juego.store(a.juego, Ordering::Relaxed);
                    let h = app.clone();
                    let _ = app.run_on_main_thread(move || crate::ventanas::overlay::aplicar_zonas(&h));
                    if a.juego {
                        // por si el juego se puso delante: el overlay vuelve arriba (solo su ventana)
                        let h = app.clone();
                        let _ = app.run_on_main_thread(move || {
                            if let Some(w) = h.get_webview_window(OVERLAY) {
                                crate::ventanas::overlay::subir(&w);
                            }
                        });
                    }
                    let _ = app.emit("juego", a.juego);
                    visto = Some(a.juego);
                }
                // el overlay va a la pantalla de la ventana de Wakfu activa (no si la activa es otra
                // ventana que se activó al tocar el overlay)
                if seguir && a.juego && por_overlay.is_none() {
                    if let Some(l) = det.lugar(a.ventana) {
                        let cambio = match (&llevado, &l.monitor) {
                            (Some(prev), Some(_)) => prev.monitor != l.monitor,
                            (Some(prev), None) => prev.cx != l.cx || prev.cy != l.cy,
                            (None, _) => true,
                        };
                        if cambio {
                            let h = app.clone();
                            let destino = l.clone();
                            let _ = app.run_on_main_thread(move || crate::ventanas::overlay::ir_al_juego(&h, &destino));
                            llevado = Some(l);
                        }
                    }
                } else if !a.juego {
                    // al volver al juego se comprueba otra vez (por si se movió el overlay a mano)
                    llevado = None;
                }
            }
            thread::sleep(Duration::from_millis(250));
        }
    });
}
