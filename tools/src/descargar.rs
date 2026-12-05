//! `wakfu-tools descargar`: baja al proyecto las imágenes y los datos públicos del juego.
//!
//!   wakfu-tools descargar                                   todo
//!   wakfu-tools descargar --solo catalogo                   solo data/catalogo/catalogo.json
//!   wakfu-tools descargar --solo clases,monstruos --hilos 4
//!
//! Qué guarda (dentro del proyecto; nunca toca el juego):
//!   data/catalogo/catalogo.json         catálogo de objetos, runas y sublimaciones
//!   assets/img/clases/<breed>.png       cara de cada clase (78×78)
//!   assets/img/monstruos/<gfx>.png      cada monstruo (200×200); nombre → gfx en data/monstruos.txt
//!   assets/img/objetos/<gfx>.png        cada objeto (64×64); assets/img/objetos.json da objeto → gfx
//!
//! Lo que ya está descargado se salta. Mientras juegas, la app no se conecta a nada.

use std::path::{Path, PathBuf};

use wakfu_catalogo::descarga::{descargar, Opciones};

const USO: &str = "Uso: wakfu-tools descargar [--solo clases,monstruos,objetos,catalogo] [--hilos N] [--raiz CARPETA]";

/// Carpeta del proyecto: la que tiene `data/` y `assets/` (busca desde la carpeta actual hacia arriba
/// y, si no, desde la del ejecutable).
fn raiz_proyecto() -> PathBuf {
    let candidatos = [std::env::current_dir().ok(), std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf))];
    for inicio in candidatos.into_iter().flatten() {
        let mut d: Option<&Path> = Some(inicio.as_path());
        while let Some(dir) = d {
            if dir.join("data").is_dir() && dir.join("assets").is_dir() {
                return dir.to_path_buf();
            }
            d = dir.parent();
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn run(args: &[String]) {
    let mut op = Opciones::default();
    let mut raiz: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--solo" => {
                let Some(lista) = args.get(i + 1) else {
                    eprintln!("{USO}");
                    std::process::exit(2);
                };
                let que: Vec<&str> = lista.split(',').map(str::trim).collect();
                for q in &que {
                    if !["clases", "monstruos", "objetos", "catalogo"].contains(q) {
                        eprintln!("No conozco «{q}». Puedes elegir: clases, monstruos, objetos, catalogo.");
                        std::process::exit(2);
                    }
                }
                op.clases = que.contains(&"clases");
                op.monstruos = que.contains(&"monstruos");
                op.objetos = que.contains(&"objetos");
                op.catalogo = que.contains(&"catalogo");
                i += 2;
            }
            "--hilos" => {
                match args.get(i + 1).and_then(|n| n.parse::<usize>().ok()).filter(|n| *n > 0) {
                    Some(n) => op.hilos = n,
                    None => {
                        eprintln!("--hilos necesita un número mayor que 0.");
                        std::process::exit(2);
                    }
                }
                i += 2;
            }
            "--raiz" => {
                match args.get(i + 1) {
                    Some(r) => raiz = Some(PathBuf::from(r)),
                    None => {
                        eprintln!("{USO}");
                        std::process::exit(2);
                    }
                }
                i += 2;
            }
            "-h" | "--help" => {
                println!("{USO}");
                return;
            }
            otro => {
                eprintln!("No entiendo «{otro}».\n{USO}");
                std::process::exit(2);
            }
        }
    }
    let raiz = raiz.unwrap_or_else(raiz_proyecto);
    eprintln!("Guardando en {}", raiz.display());
    match descargar(&raiz, &op, &|m: &str| eprintln!("{m}")) {
        Ok(r) => {
            if let Some(v) = r.version {
                eprintln!("Versión de los datos: {v}");
            }
            eprintln!("Listo: {} imágenes nuevas, {} ya estaban, {} sin imagen.", r.imagenes_nuevas, r.imagenes_ya, r.imagenes_sin);
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
