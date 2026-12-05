//! Cuántas piezas que te faltan (de las builds sin completar) caen en cada mazmorra.
//!
//! Igual que la app anterior: el origen de cada pieza viene de Wakfuli (`obtencion.mobs`: método →
//! monstruos); un monstruo se asigna a una mazmorra por sus jefes anotados o por la familia
//! (`coincidencias`), y los jefes sin reconocer se deducen de los otros monstruos del mismo objeto.

use std::collections::{HashMap, HashSet};

use wakfu_modelo::almacen::Mazmorra;
use wakfu_modelo::builds::Build;

use crate::comun::norm;

/// Monstruos de una pieza según Wakfuli.
fn monstruos(obtencion: Option<&serde_json::Value>) -> Vec<String> {
    let Some(mobs) = obtencion.and_then(|o| o.get("mobs")).and_then(|m| m.as_object()) else { return Vec::new() };
    mobs.values().filter_map(|l| l.as_array()).flatten().filter_map(|n| n.as_str()).map(str::to_string).collect()
}

/// Mazmorra de un monstruo: primero por los jefes anotados; si no, por familia (inicio de palabra),
/// eligiendo la de nivel más cercano por debajo del objeto.
pub fn mazmorra_de<'a>(nombre: &str, nivel: Option<u32>, mazmorras: &'a [Mazmorra]) -> Option<&'a Mazmorra> {
    let n = norm(nombre);
    if let Some(m) = mazmorras.iter().find(|m| m.jefes.iter().any(|j| norm(j) == n)) {
        return Some(m);
    }
    let con_espacios = format!(" {n} ");
    let candidatas: Vec<&Mazmorra> = mazmorras
        .iter()
        .filter(|m| m.coincidencias.iter().any(|c| !c.is_empty() && con_espacios.contains(&format!(" {}", norm(c)))))
        .collect();
    if candidatas.len() <= 1 {
        return candidatas.first().copied();
    }
    let nivel = nivel.filter(|n| *n > 1)?;
    let mut debajo: Vec<&Mazmorra> = candidatas.iter().copied().filter(|m| m.nivel.is_some_and(|l| l <= nivel)).collect();
    debajo.sort_by(|a, b| b.nivel.cmp(&a.nivel));
    debajo.first().copied().or_else(|| candidatas.iter().copied().min_by_key(|m| m.nivel.unwrap_or(999)))
}

/// Piezas que faltan por mazmorra (id → cuántas).
pub fn piezas_que_faltan(builds: &[Build], mazmorras: &[Mazmorra]) -> HashMap<String, usize> {
    let activas: Vec<&Build> = builds.iter().filter(|b| b.activa()).collect();
    // (nivel, monstruos, ¿la tengo?) de cada pieza y sublimación
    let piezas: Vec<(Option<u32>, Vec<String>, bool)> = activas
        .iter()
        .flat_map(|b| {
            b.piezas
                .iter()
                .map(|p| (p.nivel, monstruos(p.obtencion.as_ref()), p.tengo))
                .chain(b.sublimaciones.iter().map(|s| (None, monstruos(s.obtencion.as_ref()), s.tengo)))
        })
        .collect();

    // jefes desconocidos que salen junto a monstruos de una sola mazmorra
    let mut aprendidos: HashMap<String, &Mazmorra> = HashMap::new();
    for (nivel, mobs, _) in &piezas {
        let mut halladas: Vec<&Mazmorra> = Vec::new();
        let mut sueltos = Vec::new();
        for m in mobs {
            match mazmorra_de(m, *nivel, mazmorras) {
                Some(d) if !halladas.iter().any(|x| x.id == d.id) => halladas.push(d),
                Some(_) => {}
                None => sueltos.push(norm(m)),
            }
        }
        if let [d] = halladas[..] {
            for s in sueltos {
                aprendidos.entry(s).or_insert(d);
            }
        }
    }

    let mut cuenta: HashMap<String, usize> = HashMap::new();
    for (nivel, mobs, tengo) in &piezas {
        if *tengo {
            continue;
        }
        let mut sitios: HashSet<String> = HashSet::new();
        for m in mobs {
            if let Some(d) = mazmorra_de(m, *nivel, mazmorras).or_else(|| aprendidos.get(&norm(m)).copied()) {
                sitios.insert(d.id.clone());
            }
        }
        for id in sitios {
            *cuenta.entry(id).or_default() += 1;
        }
    }
    cuenta
}
