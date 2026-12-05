//! Esquema `wo://` (en Windows `http://wo.localhost/`): archivos del propio proyecto.
//!
//! - `wo://localhost/img/...`, `wo://localhost/fonts/...` → `assets/img/...`, `assets/fonts/...`
//! - `wo://localhost/data/...` → `data/...` (solo archivos `.json`)
//! - `?trim` en una imagen PNG recorta su borde transparente (las de monstruos traen mucho aire);
//!   el resultado se guarda en memoria.
//!
//! Solo lee archivos del proyecto: nunca nada del juego ni rutas con `..`.

use std::fs;
use std::io::Cursor;
use std::path::{Component, Path};

use tauri::http::{Request, Response, StatusCode};

use crate::estado::Estado;

fn tipo_contenido(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "ttf" => "font/ttf",
        "woff2" => "font/woff2",
        "svg" => "image/svg+xml",
        "json" => "application/json",
        _ => "application/octet-stream",
    }
}

/// Recorta el borde transparente de un PNG.
fn recortar_png(bytes: &[u8]) -> Option<Vec<u8>> {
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

fn respuesta(status: StatusCode, tipo: Option<&str>, cache: &str, body: Vec<u8>) -> Response<Vec<u8>> {
    let mut b = Response::builder().status(status).header("Access-Control-Allow-Origin", "*").header("Cache-Control", cache);
    if let Some(t) = tipo {
        b = b.header("Content-Type", t);
    }
    b.body(body).unwrap_or_else(|_| Response::new(Vec::new()))
}

fn no_encontrado() -> Response<Vec<u8>> {
    respuesta(StatusCode::NOT_FOUND, None, "no-cache", Vec::new())
}

/// Atiende una petición `wo://`.
pub fn servir(estado: &Estado, req: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let rel = decodificar(req.uri().path().trim_start_matches('/'));
    let segura = Path::new(&rel).components().all(|c| matches!(c, Component::Normal(_)));
    if rel.is_empty() || !segura {
        return no_encontrado();
    }
    if std::env::var_os("WAKFU_DEBUG").is_some() {
        eprintln!("[debug] wo {}", req.uri());
    }
    // datos del proyecto: solo .json, sin caché (se pueden volver a descargar)
    if let Some(resto) = rel.strip_prefix("data/") {
        if !resto.ends_with(".json") {
            return no_encontrado();
        }
        return match fs::read(estado.data().join(resto)) {
            Ok(b) => respuesta(StatusCode::OK, Some("application/json"), "no-cache", b),
            Err(_) => no_encontrado(),
        };
    }
    if !(rel.starts_with("img/") || rel.starts_with("fonts/")) {
        return no_encontrado();
    }
    let ruta = estado.assets().join(&rel);
    let recorte = rel.ends_with(".png") && req.uri().query().is_some_and(|q| q.split('&').any(|p| p == "trim" || p.starts_with("trim=")));
    let body = if recorte {
        let guardada = estado.recortes.lock().ok().and_then(|c| c.get(&rel).cloned());
        match guardada {
            Some(b) => Some(b),
            None => {
                let b = fs::read(&ruta).ok().map(|raw| recortar_png(&raw).unwrap_or(raw));
                if let (Some(b), Ok(mut c)) = (&b, estado.recortes.lock()) {
                    c.insert(rel.clone(), b.clone());
                }
                b
            }
        }
    } else {
        fs::read(&ruta).ok()
    };
    match body {
        Some(b) => respuesta(StatusCode::OK, Some(tipo_contenido(&rel)), "max-age=86400", b),
        None => no_encontrado(),
    }
}

/// `%20` → espacio, etc.
fn decodificar(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 3 <= b.len() {
            if let Some(v) = s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) {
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
