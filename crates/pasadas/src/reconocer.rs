//! Reconocer la mazmorra y el jefe de un combate (port de la app anterior: `readFight`,
//! `dungeonOfMob`, `dungeonOfChest`).

use std::sync::OnceLock;

use regex::Regex;
use unicode_normalization::UnicodeNormalization;

use wakfu_modelo::almacen::Mazmorra;

use crate::hechos::CombateLeido;

/// Texto para comparar: minúsculas, sin tildes y sin espacios en los extremos.
pub fn norm(s: &str) -> String {
    s.to_lowercase().nfd().filter(|c| !('\u{0300}'..='\u{036f}').contains(c)).collect::<String>().trim().to_string()
}

/// Mazmorra de un monstruo: primero por los jefes anotados en la mazmorra; si no, por familia
/// (`coincidencias`, al inicio de una palabra). Si varias familias encajan, la de nivel más
/// cercano por debajo de `nivel` (sin nivel, ninguna).
pub fn mazmorra_de_monstruo<'a>(nombre: &str, nivel: Option<u32>, mazmorras: &'a [Mazmorra]) -> Option<&'a Mazmorra> {
    let n = norm(nombre);
    if let Some(d) = mazmorras.iter().find(|d| d.jefes.iter().any(|j| norm(j) == n)) {
        return Some(d);
    }
    let rodeado = format!(" {n} ");
    let candidatas: Vec<&Mazmorra> =
        mazmorras.iter().filter(|d| d.coincidencias.iter().any(|m| !m.is_empty() && rodeado.contains(&format!(" {}", norm(m))))).collect();
    if candidatas.len() <= 1 {
        return candidatas.first().copied();
    }
    let nivel = nivel.filter(|l| *l > 1)?;
    candidatas
        .iter()
        .filter(|d| d.nivel.is_some_and(|l| l <= nivel))
        .max_by_key(|d| d.nivel)
        .or_else(|| candidatas.iter().min_by_key(|d| d.nivel.unwrap_or(999)))
        .copied()
}

/// Mazmorra de un cofre de botín («Cofre de la Mazmorra Eskualo»).
pub fn mazmorra_de_cofre<'a>(objeto: &str, mazmorras: &'a [Mazmorra]) -> Option<&'a Mazmorra> {
    static PREFIJO: OnceLock<Regex> = OnceLock::new();
    let re = PREFIJO.get_or_init(|| {
        Regex::new(r"(?i)^(cofre|coffre|chest)\s+(de|d'|of)\s+(la\s+|el\s+|los\s+|las\s+|l')?").unwrap_or_else(|e| panic!("{e}"))
    });
    let n = norm(&re.replace(objeto, ""));
    if n.is_empty() {
        return None;
    }
    mazmorras.iter().find(|d| {
        let m = norm(&d.nombre);
        !m.is_empty() && (m == n || m.contains(&n) || n.contains(&m))
    })
}

/// Lo que se reconoce de un combate.
#[derive(Clone, Debug, Default)]
pub struct Lectura<'a> {
    pub mazmorra: Option<&'a Mazmorra>,
    pub jefe: Option<String>,
    pub lagrimas: u32,
    /// fichas Modulox (objeto, cantidad)
    pub fichas: Vec<(String, u32)>,
    /// por qué
    pub motivos: Vec<String>,
}

fn es_cofre(objeto: &str) -> bool {
    let n = objeto.to_lowercase();
    ["cofre", "coffre", "chest"].iter().any(|p| n.strip_prefix(p).is_some_and(|r| r.is_empty() || !r.starts_with(char::is_alphanumeric)))
}

fn es_ficha(objeto: &str) -> bool {
    let n = objeto.to_lowercase();
    ["ficha", "jeton", "token"].iter().any(|p| n.strip_prefix(p).is_some_and(|r| r.is_empty() || !r.starts_with(char::is_alphanumeric)))
}

fn es_lagrima(objeto: &str) -> bool {
    let n = objeto.to_lowercase();
    n.contains("lágrima de ogrest") || n.contains("lagrima de ogrest") || n.contains("larme d'ogrest") || n.contains("ogrest's tear")
}

/// Reconoce la mazmorra y el jefe de un combate, y dice por qué.
pub fn leer_combate<'a>(f: &CombateLeido, mazmorras: &'a [Mazmorra]) -> Lectura<'a> {
    let mut l = Lectura::default();
    for objeto in f.botin.keys().filter(|o| es_cofre(o)) {
        if let Some(d) = mazmorra_de_cofre(objeto, mazmorras) {
            l.mazmorra = Some(d);
            l.motivos.push(objeto.clone());
        }
    }
    let es_jefe = |m: &str| mazmorras.iter().any(|d| d.jefes.iter().any(|j| norm(j) == norm(m)));
    if let Some(conocido) = f.monstruos.iter().find(|m| es_jefe(m)) {
        l.jefe = Some(conocido.clone());
        if l.mazmorra.is_none() {
            l.mazmorra = mazmorras.iter().find(|d| d.jefes.iter().any(|j| norm(j) == norm(conocido)));
        }
        l.motivos.push(format!("Jefe {conocido}"));
    }
    if let Some(c) = f.caza.as_ref().filter(|c| c.en_combate) {
        if l.jefe.is_none() {
            l.jefe = c.jefe.clone();
        }
        l.motivos.push(format!("Jefe de la caza Modulox: {}", c.jefe.clone().unwrap_or_default()));
    }
    if l.mazmorra.is_none() {
        for m in &f.monstruos {
            if let Some(d) = mazmorra_de_monstruo(m, None, mazmorras) {
                l.mazmorra = Some(d);
                l.motivos.push(format!("Monstruos de {}", d.nombre));
                break;
            }
        }
    }
    l.lagrimas = f.botin.iter().filter(|(k, _)| es_lagrima(k)).map(|(_, v)| *v).sum();
    l.fichas = f.botin.iter().filter(|(k, _)| es_ficha(k)).map(|(k, v)| (k.clone(), *v)).collect();
    if l.lagrimas > 0 {
        l.motivos.push(format!("{} lágrimas de botín", l.lagrimas));
    }
    for (k, v) in &l.fichas {
        l.motivos.push(format!("{v}× {k}"));
    }
    l
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn maz(id: &str, nombre: &str, nivel: Option<u32>, jefes: &[&str], familia: &[&str]) -> Mazmorra {
        Mazmorra {
            id: id.into(),
            nombre: nombre.into(),
            nivel,
            jefes: jefes.iter().map(|s| s.to_string()).collect(),
            coincidencias: familia.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn normaliza() {
        assert_eq!(norm("  Jalató Real "), "jalato real");
        assert_eq!(norm("ZURCARÁK"), "zurcarak");
    }

    #[test]
    fn por_jefe_y_por_familia() {
        let m = vec![
            maz("a", "Mazmorra Eskualo", Some(51), &["Eskualo Real"], &["eskualo"]),
            maz("b", "Pastos de los Jalatós", Some(12), &[], &["jalató"]),
            maz("c", "Corral de los Jalatós", Some(36), &[], &["jalató"]),
        ];
        assert_eq!(mazmorra_de_monstruo("eskualo real", None, &m).map(|d| d.id.as_str()), Some("a"));
        assert_eq!(mazmorra_de_monstruo("Eskualo lancero", None, &m).map(|d| d.id.as_str()), Some("a"));
        // la familia tiene que estar al inicio de una palabra
        assert_eq!(mazmorra_de_monstruo("Mieskualo", None, &m), None);
        // varias familias: la de nivel más cercano por debajo
        assert_eq!(mazmorra_de_monstruo("Jalató blanco", None, &m), None);
        assert_eq!(mazmorra_de_monstruo("Jalató blanco", Some(40), &m).map(|d| d.id.as_str()), Some("c"));
        assert_eq!(mazmorra_de_monstruo("Jalató blanco", Some(20), &m).map(|d| d.id.as_str()), Some("b"));
        assert_eq!(mazmorra_de_monstruo("Jalató blanco", Some(5), &m).map(|d| d.id.as_str()), Some("b"));
    }

    #[test]
    fn por_cofre() {
        let m = vec![maz("a", "Mazmorra Eskualo", Some(51), &[], &[])];
        assert_eq!(mazmorra_de_cofre("Cofre de la Mazmorra Eskualo", &m).map(|d| d.id.as_str()), Some("a"));
        assert_eq!(mazmorra_de_cofre("Cofre de Eskualo", &m).map(|d| d.id.as_str()), Some("a"));
        assert!(mazmorra_de_cofre("Cofre de ", &m).is_none());
        assert!(es_cofre("Cofre de la Mazmorra Eskualo") && !es_cofre("Cofrecillo"));
        assert!(es_ficha("Ficha frágil") && !es_ficha("Fichero"));
    }
}
