//! Qué imagen de assets/img le toca a cada clase y monstruo.
//!
//! Solo lee archivos del propio proyecto. Si una imagen no está, devuelve None y la
//! interfaz dibuja un círculo con iniciales. Las imágenes se bajan con
//! `wakfu-tools descargar`.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use unicode_normalization::UnicodeNormalization;

pub fn norm(name: &str) -> String {
    name.trim().to_lowercase().nfkd().filter(|c| !unicode_normalization::char::is_combining_mark(*c)).collect::<String>().replace('’', "'")
}

#[derive(Debug, Clone)]
pub struct Monster {
    pub name: String,
    pub gfx: u64,
    pub level: u32,
    pub boss: bool,
}

/// nombre normalizado -> monstruo; si un nombre se repite, gana el de nivel más alto.
pub fn load_monsters(path: &Path) -> HashMap<String, Monster> {
    let mut out: HashMap<String, Monster> = HashMap::new();
    let Ok(text) = fs::read_to_string(path) else { return out };
    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() < 2 || parts[0].is_empty() {
            continue;
        }
        let Ok(gfx) = parts[1].parse::<u64>() else { continue };
        let level = parts.get(2).and_then(|p| p.parse().ok()).unwrap_or(0);
        let m = Monster { name: parts[0].to_string(), gfx, level, boss: parts.get(3) == Some(&"J") };
        let k = norm(parts[0]);
        if out.get(&k).is_none_or(|o| level > o.level) {
            out.insert(k, m);
        }
    }
    out
}

#[derive(Debug)]
pub struct Images {
    /// carpeta assets/ del proyecto
    pub root: PathBuf,
    pub monsters: HashMap<String, Monster>,
}

impl Images {
    pub fn new(root: &Path, monsters_txt: &Path) -> Self {
        Images { root: root.to_path_buf(), monsters: load_monsters(monsters_txt) }
    }

    fn existing(&self, rel: String) -> Option<String> {
        self.root.join(&rel).is_file().then_some(rel)
    }

    /// Ruta relativa a assets/ ("img/clases/9.png") si la imagen existe.
    pub fn class_icon(&self, breed: i32) -> Option<String> {
        self.existing(format!("img/clases/{breed}.png"))
    }

    pub fn monster(&self, name: &str) -> Option<String> {
        let m = self.monsters.get(&norm(name))?;
        self.existing(format!("img/monstruos/{}.png", m.gfx))
    }

    /// ¿Es el nombre de un monstruo del juego? (aunque no tenga imagen)
    pub fn is_monster(&self, name: &str) -> bool {
        self.monsters.contains_key(&norm(name))
    }

    pub fn is_boss(&self, name: &str) -> bool {
        self.monsters.get(&norm(name)).is_some_and(|m| m.boss)
    }
}
