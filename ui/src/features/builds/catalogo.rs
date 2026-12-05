//! El catálogo de objetos tal como lo usa la pantalla de builds: estado, tipos, runas,
//! sublimaciones y los objetos ya pedidos (caché). Se carga una vez y vive toda la sesión.
//!
//! También los textos de las características y efectos (salen de `wakfu_modelo::catalogo`).

use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};

use leptos::prelude::*;
use wakfu_modelo::catalogo::{stat_conocido, Efecto, EstadoCatalogo, Objeto, Runa, SublimacionCatalogo, Tipo, RANURAS};

use super::fuente;
use crate::comun::avisar_error;

/// Orden que se manda a la persona para descargar el catálogo.
pub const ORDEN_DESCARGA: &str = "wakfu-tools descargar --solo catalogo";

/// Lo que se sabe del catálogo.
#[derive(Clone, Copy)]
pub struct Cat {
    /// `None` mientras se pregunta al back
    pub estado: RwSignal<Option<EstadoCatalogo>>,
    pub tipos: RwSignal<Vec<Tipo>>,
    pub runas: RwSignal<Vec<Runa>>,
    /// nivel mínimo de pieza para cada nivel de runa
    pub niveles: RwSignal<Vec<u32>>,
    pub sublimaciones: RwSignal<Vec<SublimacionCatalogo>>,
    /// objetos ya pedidos por id (`None` = no existe en el catálogo)
    objetos: RwSignal<HashMap<u32, Option<Objeto>>>,
    pedidos: StoredValue<HashSet<u32>>,
}

thread_local! {
    static CAT: OnceCell<Cat> = const { OnceCell::new() };
}

/// El catálogo de la pantalla de builds (se crea y empieza a cargar la primera vez).
pub fn cat() -> Cat {
    CAT.with(|c| {
        *c.get_or_init(|| {
            let cat = Cat {
                estado: RwSignal::new(None),
                tipos: RwSignal::new(Vec::new()),
                runas: RwSignal::new(Vec::new()),
                niveles: RwSignal::new(Vec::new()),
                sublimaciones: RwSignal::new(Vec::new()),
                objetos: RwSignal::new(HashMap::new()),
                pedidos: StoredValue::new(HashSet::new()),
            };
            cat.cargar();
            cat
        })
    })
}

impl Cat {
    /// Pregunta el estado y, si hay catálogo, carga tipos, runas y sublimaciones.
    pub fn cargar(self) {
        leptos::task::spawn_local(async move {
            let e = fuente::catalogo_estado().await.unwrap_or_default();
            let hay = e.hay;
            self.estado.set(Some(e));
            if !hay {
                return;
            }
            match fuente::tipos().await {
                Ok(t) => self.tipos.set(t),
                Err(e) => avisar_error(e),
            }
            if let Ok(r) = fuente::runas().await {
                self.runas.set(r);
            }
            if let Ok(n) = fuente::niveles_runa().await {
                self.niveles.set(n);
            }
            if let Ok(s) = fuente::sublimaciones().await {
                self.sublimaciones.set(s);
            }
        });
    }

    /// «Ya lo descargué»: vuelve a leer el catálogo en el back.
    pub fn recargar(self) {
        leptos::task::spawn_local(async move {
            match fuente::catalogo_recargar().await {
                Ok(e) if e.hay => {
                    self.objetos.set(HashMap::new());
                    self.pedidos.set_value(HashSet::new());
                    self.cargar();
                }
                Ok(_) => avisar_error(format!("Todavía no encuentro el catálogo. Ejecuta «{ORDEN_DESCARGA}» en la carpeta del proyecto.")),
                Err(e) => avisar_error(e),
            }
        });
    }

    /// ¿Hay catálogo descargado? (`false` mientras no se sabe)
    pub fn hay(self) -> bool {
        self.estado.with(|e| e.as_ref().is_some_and(|e| e.hay))
    }

    /// ¿Se sabe ya que NO hay catálogo?
    pub fn falta(self) -> bool {
        self.estado.with(|e| e.as_ref().is_some_and(|e| !e.hay))
    }

    /// Pide un objeto al back si aún no se pidió (el resultado llega a la caché).
    pub fn pedir(self, id: u32) {
        if !self.hay_untracked() || self.pedidos.with_value(|p| p.contains(&id)) {
            return;
        }
        self.pedidos.update_value(|p| {
            p.insert(id);
        });
        leptos::task::spawn_local(async move {
            let o = fuente::objeto(id).await.ok().flatten();
            self.objetos.update(|m| {
                m.insert(id, o);
            });
        });
    }

    fn hay_untracked(self) -> bool {
        self.estado.with_untracked(|e| e.as_ref().is_some_and(|e| e.hay))
    }

    /// Un objeto ya pedido (reactivo: se actualiza cuando llega).
    pub fn objeto(self, id: u32) -> Option<Objeto> {
        self.objetos.with(|m| m.get(&id).cloned().flatten())
    }

    /// Guarda un objeto que ya se tiene (p. ej. el elegido en el buscador, para no volver a pedirlo).
    pub fn poner(self, o: Objeto) {
        self.pedidos.update_value(|p| {
            p.insert(o.id);
        });
        self.objetos.update(|m| {
            m.insert(o.id, Some(o));
        });
    }

    /// ¿Ese tipo es un arma de dos manos?
    pub fn dos_manos(self, tipo: u32) -> bool {
        self.tipos.with(|l| l.iter().any(|t| t.id == tipo && t.dos_manos))
    }

    pub fn sublimacion(self, id: Option<u32>, nombre: &str) -> Option<SublimacionCatalogo> {
        self.sublimaciones.with(|l| l.iter().find(|s| Some(s.id) == id || (id.is_none() && s.nombre == nombre)).cloned())
    }

    /// Nivel de runa más alto que admite una pieza de ese nivel (11 si no se sabe).
    pub fn nivel_max_runa(self, nivel_pieza: Option<u32>) -> u32 {
        let n = nivel_pieza.unwrap_or(245);
        self.niveles.with(|l| if l.is_empty() { 11 } else { l.iter().filter(|m| **m <= n).count().max(1) as u32 })
    }
}

// ───────────────────────── textos ─────────────────────────

/// Nombre de una característica ("Dominio de melé").
pub fn nombre_stat(clave: &str) -> String {
    stat_conocido(clave).map(|s| s.0.to_string()).unwrap_or_else(|| clave.replace('_', " "))
}

/// ¿Se escribe con «%»?
pub fn es_pct(clave: &str) -> bool {
    stat_conocido(clave).is_some_and(|s| s.1)
}

/// Un número con su signo: «+350», «−3».
pub fn con_signo(v: i64) -> String {
    if v < 0 {
        format!("−{}", crate::comun::fmt(-v))
    } else {
        format!("+{}", crate::comun::fmt(v))
    }
}

/// Un efecto para la persona: «+350 Dominio en 2 elementos», «+20 % Golpe crítico».
pub fn texto_efecto(e: &Efecto) -> String {
    let v = con_signo(i64::from(e.valor));
    match (e.stat.as_str(), e.elementos) {
        ("dom_elem_aleatorio", n) => format!("{v} Dominio en {} elementos", n.unwrap_or(1)),
        ("res_elem_aleatorio", n) => format!("{v} Resistencia en {} elementos", n.unwrap_or(1)),
        (s, _) if es_pct(s) => format!("{v} % {}", nombre_stat(s)),
        (s, _) => format!("{v} {}", nombre_stat(s)),
    }
}

/// Un efecto en el formato de texto de `Pieza.efectos` (el que entiende el cálculo sin catálogo):
/// «350 Dominio en 2 elementos», «1 PA», «20% Golpe crítico».
pub fn texto_pieza(e: &Efecto) -> String {
    match (e.stat.as_str(), e.elementos) {
        ("dom_elem_aleatorio", n) => format!("{} Dominio en {} elementos", e.valor, n.unwrap_or(1)),
        ("res_elem_aleatorio", n) => format!("{} Resistencia en {} elementos", e.valor, n.unwrap_or(1)),
        (s, _) if es_pct(s) => format!("{}% {}", e.valor, nombre_stat(s)),
        (s, _) => format!("{} {}", e.valor, nombre_stat(s)),
    }
}

/// Nombre de una ranura ("Casco").
pub fn nombre_ranura(clave: &str) -> String {
    wakfu_modelo::catalogo::ranura_nombre(clave)
}

/// Posición de una ranura en el orden de dibujo (para ordenar las piezas).
pub fn orden_ranura(clave: &str) -> usize {
    RANURAS.iter().position(|r| r.0 == clave).unwrap_or(RANURAS.len())
}

/// Nombre de un color de engarce.
pub fn nombre_color(c: &str) -> &'static str {
    match c {
        "R" => "Rojo",
        "V" => "Verde",
        "A" => "Azul",
        "B" => "Blanco (vale por cualquiera)",
        _ => "Sin color",
    }
}

/// Color CSS de un engarce.
pub fn css_color(c: &str) -> &'static str {
    match c {
        "R" => "#E8584A",
        "V" => "#5FCF6B",
        "A" => "#4C9BE8",
        "B" => "#E8EEF3",
        _ => "#5E7890",
    }
}
