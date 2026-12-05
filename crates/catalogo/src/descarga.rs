//! Descarga de datos públicos del juego e imágenes (solo con `wakfu-tools descargar`).
//!
//! Fuentes (las mismas que usa la enciclopedia de Ankama; la persona dio permiso para guardarlas
//! en el proyecto para su uso personal):
//! - datos: `https://wakfu.cdn.ankama.com/gamedata/config.json` → versión →
//!   `<versión>/items.json`, `actions.json`, `equipmentItemTypes.json`, `itemTypes.json`,
//!   `states.json`, `recipeCategories.json`
//! - objetos: `https://static.ankama.com/wakfu/portal/game/item/64/<gfx>.png`
//! - monstruos: `https://static.ankama.com/wakfu/portal/game/monster/200/<gfx>.png`
//! - clases: un sprite de la enciclopedia, recortado en caras de 78×78
//!
//! Qué guarda (todo dentro del proyecto; nunca toca el juego):
//! - `data/catalogo/catalogo.json`  catálogo compacto (ver [`crate::archivo`])
//! - `assets/img/objetos.json`      `{ "version", "gfx": { id de objeto: gfx } }`
//! - `assets/img/objetos/<gfx>.png`, `assets/img/monstruos/<gfx>.png`, `assets/img/clases/<breed>.png`
//!
//! Lo que ya existe no se vuelve a bajar. Las imágenes se bajan con varios hilos.

use std::collections::BTreeMap;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde_json::Value;

use crate::compilar::{compilar, Crudos};
use crate::{ruta, Error};

pub const GAMEDATA: &str = "https://wakfu.cdn.ankama.com/gamedata/";
pub const URL_OBJETO: &str = "https://static.ankama.com/wakfu/portal/game/item/64/{}.png";
pub const URL_MONSTRUO: &str = "https://static.ankama.com/wakfu/portal/game/monster/200/{}.png";
pub const SPRITE_CLASES: &str = "https://static.ankama.com/wakfu/ng/modules/mmorpg/encyclopedia/breeds/assets/icons/big.png";
const USER_AGENT: &str = "wakfu-overlay/0.3 (herramienta personal)";

/// Posición de cada clase en el sprite (columna x, fila y), de la hoja de estilos de la enciclopedia.
pub const POS_CLASES: [(u32, u32, u32); 19] = [
    (1, 80, 0),
    (2, 80, 567),
    (3, 80, 648),
    (4, 80, 729),
    (5, 80, 810),
    (6, 80, 891),
    (7, 80, 972),
    (8, 80, 1053),
    (9, 80, 1134),
    (10, 80, 81),
    (11, 80, 162),
    (12, 80, 243),
    (13, 80, 324),
    (14, 80, 405),
    (15, 80, 1376),
    (16, 80, 486),
    (18, 80, 1214),
    (19, 80, 1294),
    (20, 0, 0),
];
pub const TAM_CLASE: u32 = 78;

/// Qué descargar.
#[derive(Debug, Clone)]
pub struct Opciones {
    pub clases: bool,
    pub monstruos: bool,
    pub objetos: bool,
    pub catalogo: bool,
    /// descargas a la vez (por defecto 8)
    pub hilos: usize,
}

impl Default for Opciones {
    fn default() -> Self {
        Opciones { clases: true, monstruos: true, objetos: true, catalogo: true, hilos: 8 }
    }
}

/// Lo que se hizo.
#[derive(Debug, Clone, Default)]
pub struct Resumen {
    pub version: Option<String>,
    /// objetos en el catálogo
    pub objetos_catalogo: usize,
    /// tamaño de catalogo.json en bytes
    pub bytes_catalogo: u64,
    pub imagenes_nuevas: usize,
    pub imagenes_ya: usize,
    pub imagenes_sin: usize,
}

fn agente(timeout: u64) -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(timeout)).user_agent(USER_AGENT).build()
}

/// Respuesta de una petición: los bytes, o `Ok(None)` si no existe (403/404).
fn get(agente: &ureq::Agent, url: &str) -> Result<Option<Vec<u8>>, Error> {
    match agente.get(url).call() {
        Ok(r) => {
            let mut v = Vec::new();
            r.into_reader().read_to_end(&mut v).map_err(|e| Error::Red(format!("{url}: {e}")))?;
            Ok(Some(v))
        }
        Err(ureq::Error::Status(403 | 404, _)) => Ok(None),
        Err(e) => Err(Error::Red(format!("{url}: {e}"))),
    }
}

fn get_json(agente: &ureq::Agent, url: &str) -> Result<Option<Value>, Error> {
    match get(agente, url)? {
        Some(b) => serde_json::from_slice(&b).map(Some).map_err(|e| Error::Json(format!("{url}: {e}"))),
        None => Ok(None),
    }
}

/// Escribe de forma atómica (archivo .part y renombrar).
pub fn guardar(ruta: &Path, datos: &[u8]) -> Result<(), Error> {
    if let Some(dir) = ruta.parent() {
        std::fs::create_dir_all(dir).map_err(|e| Error::Io(dir.to_path_buf(), e))?;
    }
    let tmp = ruta.with_extension("part");
    std::fs::write(&tmp, datos).map_err(|e| Error::Io(tmp.clone(), e))?;
    std::fs::rename(&tmp, ruta).map_err(|e| Error::Io(ruta.to_path_buf(), e))
}

/// Versión actual de los datos del juego.
pub fn version_actual() -> Result<String, Error> {
    let a = agente(30);
    let cfg = get_json(&a, &format!("{GAMEDATA}config.json"))?.ok_or_else(|| Error::Red("no encuentro config.json".into()))?;
    cfg.get("version").and_then(Value::as_str).map(String::from).ok_or_else(|| Error::Json("config.json sin versión".into()))
}

/// Descarga lo pedido. `aviso` recibe mensajes de progreso para la persona.
pub fn descargar(raiz: &Path, op: &Opciones, aviso: &(dyn Fn(&str) + Sync)) -> Result<Resumen, Error> {
    let mut r = Resumen::default();
    let hilos = op.hilos.clamp(1, 32);
    if op.clases {
        let n = descargar_clases(raiz, aviso)?;
        r.imagenes_nuevas += n;
    }
    if op.monstruos {
        let (nuevas, ya, sin) = descargar_monstruos(raiz, hilos, aviso)?;
        r.imagenes_nuevas += nuevas;
        r.imagenes_ya += ya;
        r.imagenes_sin += sin;
    }
    if op.catalogo || op.objetos {
        let version = version_actual()?;
        aviso(&format!("datos del juego: versión {version}"));
        r.version = Some(version.clone());
        let a = agente(180);
        let base = format!("{GAMEDATA}{version}/");
        aviso("bajando items.json (unos 15 MB)…");
        let items = get_json(&a, &format!("{base}items.json"))?.ok_or_else(|| Error::Red("no encuentro items.json".into()))?;
        if op.catalogo {
            let mut crudos = Crudos { version: version.clone(), items, ..Default::default() };
            for (nombre, destino, obligatorio) in [
                ("actions", &mut crudos.actions, true),
                ("equipmentItemTypes", &mut crudos.equipment_item_types, true),
                ("itemTypes", &mut crudos.item_types, false),
                ("states", &mut crudos.states, false),
                ("recipeCategories", &mut crudos.recipe_categories, false),
            ] {
                match get_json(&a, &format!("{base}{nombre}.json"))? {
                    Some(v) => *destino = v,
                    None if obligatorio => return Err(Error::Red(format!("no encuentro {nombre}.json"))),
                    None => aviso(&format!("{nombre}.json no existe en esta versión; sigo sin él")),
                }
            }
            let archivo = compilar(&crudos, &hoy());
            let texto = serde_json::to_vec(&archivo).map_err(|e| Error::Json(e.to_string()))?;
            let destino = ruta(&raiz.join("data"));
            guardar(&destino, &texto)?;
            r.objetos_catalogo = archivo.items.len();
            r.bytes_catalogo = texto.len() as u64;
            aviso(&format!(
                "catálogo: {} objetos, {} runas, {} sublimaciones → {} ({} KB)",
                archivo.items.len(),
                archivo.runas.len(),
                archivo.sublimaciones.len(),
                destino.display(),
                texto.len() / 1024
            ));
            if op.objetos {
                let (nuevas, ya, sin) = descargar_objetos(raiz, &crudos.items, &version, hilos, aviso)?;
                r.imagenes_nuevas += nuevas;
                r.imagenes_ya += ya;
                r.imagenes_sin += sin;
            }
        } else {
            let (nuevas, ya, sin) = descargar_objetos(raiz, &items, &version, hilos, aviso)?;
            r.imagenes_nuevas += nuevas;
            r.imagenes_ya += ya;
            r.imagenes_sin += sin;
        }
    }
    Ok(r)
}

/// Fecha de hoy "AAAA-MM-DD" (UTC) sin dependencias de fechas.
fn hoy() -> String {
    let dias = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 86_400).unwrap_or(0) as i64;
    // algoritmo de Howard Hinnant (civil_from_days)
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Imágenes de objetos e índice `assets/img/objetos.json`. Devuelve (nuevas, ya estaban, sin imagen).
pub fn descargar_objetos(
    raiz: &Path,
    items: &Value,
    version: &str,
    hilos: usize,
    aviso: &(dyn Fn(&str) + Sync),
) -> Result<(usize, usize, usize), Error> {
    let mut indice: BTreeMap<String, u64> = BTreeMap::new();
    for it in items.as_array().into_iter().flatten() {
        let item = it.get("definition").and_then(|d| d.get("item"));
        let id = item.and_then(|i| i.get("id")).and_then(Value::as_u64);
        let gfx = item.and_then(|i| i.get("graphicParameters")).and_then(|g| g.get("gfxId")).and_then(Value::as_u64);
        if let (Some(id), Some(g)) = (id, gfx) {
            if g > 0 {
                indice.insert(id.to_string(), g);
            }
        }
    }
    let img = raiz.join("assets").join("img");
    let json = serde_json::json!({ "version": version, "gfx": indice });
    guardar(&img.join("objetos.json"), &serde_json::to_vec(&json).map_err(|e| Error::Json(e.to_string()))?)?;
    let mut gfx: Vec<u64> = indice.values().copied().collect();
    gfx.sort_unstable();
    gfx.dedup();
    let trabajos = gfx.iter().map(|g| (URL_OBJETO.replace("{}", &g.to_string()), img.join("objetos").join(format!("{g}.png")))).collect();
    Ok(bajar_muchos(trabajos, hilos, &format!("objetos ({version})"), aviso))
}

/// Imágenes de monstruos (gfx de `data/monstruos.txt`). Devuelve (nuevas, ya estaban, sin imagen).
pub fn descargar_monstruos(raiz: &Path, hilos: usize, aviso: &(dyn Fn(&str) + Sync)) -> Result<(usize, usize, usize), Error> {
    let lista = raiz.join("data").join("monstruos.txt");
    let texto = std::fs::read_to_string(&lista).map_err(|e| Error::Io(lista.clone(), e))?;
    let mut gfx: Vec<u64> = texto
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split('|').nth(1)?.trim().parse::<u64>().ok())
        .filter(|g| *g > 1000)
        .collect();
    gfx.sort_unstable();
    gfx.dedup();
    let dir = raiz.join("assets").join("img").join("monstruos");
    let trabajos = gfx.iter().map(|g| (URL_MONSTRUO.replace("{}", &g.to_string()), dir.join(format!("{g}.png")))).collect();
    Ok(bajar_muchos(trabajos, hilos, "monstruos", aviso))
}

/// Caras de las clases, recortadas del sprite de la enciclopedia. Devuelve cuántas se guardaron.
pub fn descargar_clases(raiz: &Path, aviso: &(dyn Fn(&str) + Sync)) -> Result<usize, Error> {
    let dir = raiz.join("assets").join("img").join("clases");
    let faltan: Vec<_> = POS_CLASES.iter().filter(|(b, _, _)| !dir.join(format!("{b}.png")).exists()).collect();
    if faltan.is_empty() {
        aviso(&format!("clases: las {} ya estaban", POS_CLASES.len()));
        return Ok(0);
    }
    let a = agente(60);
    let bytes = get(&a, SPRITE_CLASES)?.ok_or_else(|| Error::Red("no encuentro el sprite de clases".into()))?;
    let (ancho, alto, rgba) = leer_png(&bytes)?;
    let mut n = 0;
    for (breed, x, y) in faltan {
        if x + TAM_CLASE > ancho || y + TAM_CLASE > alto {
            continue;
        }
        let mut cara = Vec::with_capacity((TAM_CLASE * TAM_CLASE * 4) as usize);
        for fila in *y..y + TAM_CLASE {
            let ini = ((fila * ancho + x) * 4) as usize;
            cara.extend_from_slice(&rgba[ini..ini + (TAM_CLASE * 4) as usize]);
        }
        guardar(&dir.join(format!("{breed}.png")), &escribir_png(TAM_CLASE, TAM_CLASE, &cara)?)?;
        n += 1;
    }
    aviso(&format!("clases: {n} iconos"));
    Ok(n)
}

/// PNG → (ancho, alto, píxeles RGBA de 8 bits).
pub fn leer_png(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), Error> {
    let mal = |e: png::DecodingError| Error::Json(format!("imagen PNG no válida: {e}"));
    let mut dec = png::Decoder::new(Cursor::new(bytes));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut lector = dec.read_info().map_err(mal)?;
    let mut buf = vec![0; lector.output_buffer_size().ok_or_else(|| Error::Json("imagen PNG demasiado grande".into()))?];
    let info = lector.next_frame(&mut buf).map_err(mal)?;
    buf.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => buf.chunks(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => buf.chunks(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        png::ColorType::Grayscale => buf.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return Err(Error::Json("PNG indexado sin expandir".into())),
    };
    Ok((info.width, info.height, rgba))
}

/// Píxeles RGBA → PNG.
pub fn escribir_png(ancho: u32, alto: u32, rgba: &[u8]) -> Result<Vec<u8>, Error> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, ancho, alto);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mal = |e: png::EncodingError| Error::Json(format!("no pude escribir el PNG: {e}"));
        let mut w = enc.write_header().map_err(mal)?;
        w.write_image_data(rgba).map_err(mal)?;
    }
    Ok(out)
}

/// Baja (url, ruta) con varios hilos, saltando las que ya existen. Devuelve (nuevas, ya estaban, sin imagen).
pub fn bajar_muchos(
    trabajos: Vec<(String, PathBuf)>,
    hilos: usize,
    etiqueta: &str,
    aviso: &(dyn Fn(&str) + Sync),
) -> (usize, usize, usize) {
    let total = trabajos.len();
    let pendientes: Vec<(String, PathBuf)> = trabajos.into_iter().filter(|(_, p)| !p.exists()).collect();
    let ya = total - pendientes.len();
    aviso(&format!("{etiqueta}: {ya} ya estaban, faltan {}", pendientes.len()));
    if pendientes.is_empty() {
        return (0, ya, 0);
    }
    let siguiente = AtomicUsize::new(0);
    let hechas = AtomicUsize::new(0);
    let nuevas = AtomicUsize::new(0);
    let fallos = Mutex::new(Vec::<String>::new());
    let a = agente(30);
    std::thread::scope(|s| {
        for _ in 0..hilos.min(pendientes.len()) {
            s.spawn(|| loop {
                let i = siguiente.fetch_add(1, Ordering::SeqCst);
                let Some((url, ruta)) = pendientes.get(i) else { break };
                let mut ok = false;
                for intento in 0..3u64 {
                    match get(&a, url) {
                        Ok(Some(b)) => {
                            ok = guardar(ruta, &b).is_ok();
                            break;
                        }
                        Ok(None) => break, // no existe esa imagen
                        Err(_) => std::thread::sleep(Duration::from_secs(1 + intento)),
                    }
                }
                if ok {
                    nuevas.fetch_add(1, Ordering::SeqCst);
                } else if let Ok(mut f) = fallos.lock() {
                    f.push(url.clone());
                }
                let n = hechas.fetch_add(1, Ordering::SeqCst) + 1;
                if n.is_multiple_of(200) {
                    aviso(&format!("  {n}/{}", pendientes.len()));
                }
            });
        }
    });
    let sin = fallos.lock().map(|f| f.len()).unwrap_or(0);
    if sin > 0 {
        aviso(&format!("  {sin} sin imagen (se mostrarán con iniciales)"));
    }
    (nuevas.into_inner(), ya, sin)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn png_ida_y_vuelta() {
        let px: Vec<u8> = (0..4 * 4 * 4).map(|i| i as u8).collect();
        let png = escribir_png(4, 4, &px).expect("escribir");
        let (w, h, rgba) = leer_png(&png).expect("leer");
        assert_eq!((w, h), (4, 4));
        assert_eq!(rgba, px);
    }

    #[test]
    fn fecha_con_formato() {
        let h = hoy();
        assert_eq!(h.len(), 10);
        assert!(h.starts_with("20"));
    }

    #[test]
    fn no_rebaja_lo_que_existe() {
        let dir = std::env::temp_dir().join(format!("wakfu-cat-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let ruta = dir.join("1.png");
        std::fs::write(&ruta, b"x").expect("escribir");
        // la URL no se llega a pedir porque el archivo ya existe
        let r = bajar_muchos(vec![("http://invalido.invalid/1.png".into(), ruta)], 2, "prueba", &|_| {});
        assert_eq!(r, (0, 1, 0));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
