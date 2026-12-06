//! Catálogo de objetos del juego (`data/catalogo/catalogo.json`) y búsqueda.
//!
//! - [`Catalogo::cargar`] lee el catálogo ya descargado (solo lectura).
//! - [`Catalogo::buscar`] filtra por texto (sin tildes), ranura, tipo, nivel, rareza y características.
//! - [`compilar`] convierte los datos públicos del juego en el catálogo compacto.
//! - `descarga` (feature `descarga`): baja los datos públicos de Ankama y las imágenes. Solo se usa
//!   desde `wakfu-tools descargar`, cuando la persona lo pide. Nunca toca el juego.

pub mod archivo;
pub mod compilar;
#[cfg(feature = "descarga")]
pub mod descarga;
pub mod plantilla;

use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};

use unicode_normalization::UnicodeNormalization;
use wakfu_modelo::catalogo::{
    rareza_clave, rareza_numero, Conjunto, Efecto, EstadoCatalogo, Filtro, Objeto, ObjetoResumen, Orden, Ranura, Runa, Stat,
    SublimacionCatalogo, Tipo, ELEMENTOS, STATS_CONOCIDOS,
};

pub use archivo::ArchivoCatalogo;

/// Resultados máximos de una búsqueda si el filtro no dice otra cosa.
pub const LIMITE_POR_DEFECTO: usize = 200;

/// Errores al cargar o descargar el catálogo.
#[derive(Debug)]
pub enum Error {
    /// aún no se descargó (no existe `data/catalogo/catalogo.json`)
    NoDescargado(PathBuf),
    Io(PathBuf, std::io::Error),
    Json(String),
    /// fallo de red al descargar
    Red(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::NoDescargado(_) => {
                write!(f, "Aún no tienes el catálogo de objetos. Descárgalo con «wakfu-tools descargar --solo catalogo».")
            }
            Error::Io(ruta, e) => write!(f, "No pude leer o escribir {}: {e}", ruta.display()),
            Error::Json(e) => write!(f, "El catálogo de objetos está dañado: {e}"),
            Error::Red(e) => write!(f, "No pude descargar los datos del juego: {e}"),
        }
    }
}

impl std::error::Error for Error {}

/// Texto sin tildes, en minúsculas y con los espacios normalizados (para comparar nombres).
pub fn normalizar(s: &str) -> String {
    let sin_tildes: String = s.nfd().filter(|c| !('\u{300}'..='\u{36f}').contains(c)).collect();
    sin_tildes.to_lowercase().split(|c: char| c.is_whitespace() || c == '\u{a0}').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// Ruta del catálogo dentro de la carpeta `data/`.
pub fn ruta(dir_data: &Path) -> PathBuf {
    dir_data.join("catalogo").join("catalogo.json")
}

/// El catálogo cargado en memoria.
#[derive(Debug, Clone, Default)]
pub struct Catalogo {
    version: String,
    generado: String,
    objetos: Vec<Objeto>,
    /// nombre normalizado de cada objeto (mismo índice que `objetos`)
    nombres: Vec<String>,
    por_id: HashMap<u32, usize>,
    tipos: HashMap<u32, Tipo>,
    ranuras: Vec<Ranura>,
    stats: Vec<Stat>,
    runas: Vec<Runa>,
    sublimaciones: Vec<SublimacionCatalogo>,
    conjuntos: Vec<Conjunto>,
    niveles_runa: Vec<u32>,
}

impl Catalogo {
    /// Lee `<dir_data>/catalogo/catalogo.json`.
    pub fn cargar(dir_data: &Path) -> Result<Catalogo, Error> {
        let r = ruta(dir_data);
        if !r.exists() {
            return Err(Error::NoDescargado(r));
        }
        let texto = std::fs::read_to_string(&r).map_err(|e| Error::Io(r.clone(), e))?;
        Catalogo::desde_str(&texto)
    }

    /// Carga desde el texto del archivo.
    pub fn desde_str(texto: &str) -> Result<Catalogo, Error> {
        let a: ArchivoCatalogo = serde_json::from_str(texto).map_err(|e| Error::Json(e.to_string()))?;
        Ok(Catalogo::desde_archivo(a))
    }

    /// Construye el catálogo a partir del archivo ya leído.
    pub fn desde_archivo(a: ArchivoCatalogo) -> Catalogo {
        let tipos: HashMap<u32, Tipo> = a
            .tipos
            .iter()
            .filter_map(|(id, t)| {
                let id: u32 = id.parse().ok()?;
                Some((id, Tipo { id, nombre: t.es.clone(), ranuras: t.ranuras.clone(), dos_manos: t.dos_manos }))
            })
            .collect();
        let objetos: Vec<Objeto> = a
            .items
            .into_iter()
            .map(|i| Objeto {
                id: i.id,
                nombre: i.n,
                nivel: i.lvl,
                rareza: rareza_clave(i.r).to_string(),
                tipo: i.t,
                gfx: i.g,
                conjunto: i.set,
                efectos: i.fx.into_iter().map(|f| Efecto { stat: f.stat, valor: f.valor, elementos: f.elementos }).collect(),
                textos: i.txt,
                engarces_max: i.eng,
                escala: i.esc,
                oculto: i.x,
            })
            .collect();
        let nombres = objetos.iter().map(|o| normalizar(&o.nombre)).collect();
        let por_id = objetos.iter().enumerate().map(|(i, o)| (o.id, i)).collect();
        // características: primero las conocidas (en su orden), luego cualquier otra del archivo
        let mut stats: Vec<Stat> = STATS_CONOCIDOS
            .iter()
            .map(|(clave, nombre, pct)| {
                let del_archivo = a.stats.get(*clave);
                Stat {
                    clave: clave.to_string(),
                    nombre: del_archivo.map(|s| s.es.clone()).unwrap_or_else(|| nombre.to_string()),
                    pct: del_archivo.map(|s| s.pct).unwrap_or(*pct),
                }
            })
            .collect();
        for (clave, s) in &a.stats {
            if !stats.iter().any(|x| &x.clave == clave) {
                stats.push(Stat { clave: clave.clone(), nombre: s.es.clone(), pct: s.pct });
            }
        }
        let ranuras = if a.ranuras.is_empty() {
            wakfu_modelo::catalogo::RANURAS.iter().map(|r| Ranura { clave: r.0.into(), nombre: r.1.into() }).collect()
        } else {
            a.ranuras.iter().map(|r| Ranura { clave: r.k.clone(), nombre: r.es.clone() }).collect()
        };
        Catalogo {
            version: a.version,
            generado: a.generado,
            objetos,
            nombres,
            por_id,
            tipos,
            ranuras,
            stats,
            runas: a
                .runas
                .into_iter()
                .map(|r| Runa { id: r.id, nombre: r.n, stat: r.stat, color: r.color, valores: r.valores, doble: r.doble, gfx: r.g })
                .collect(),
            sublimaciones: a
                .sublimaciones
                .into_iter()
                .map(|s| SublimacionCatalogo {
                    id: s.id,
                    nombre: s.n,
                    rareza: rareza_clave(s.r).to_string(),
                    gfx: s.g,
                    engarces: s.engarces,
                    epica: s.epica,
                    reliquia: s.reliquia,
                    estado: s.estado,
                    nivel: s.nivel,
                    texto: s.txt,
                })
                .collect(),
            conjuntos: a
                .conjuntos
                .into_iter()
                .filter_map(|(id, c)| Some(Conjunto { id: id.parse().ok()?, nombre: c.n, objetos: c.items }))
                .collect(),
            niveles_runa: a.niveles_runa,
        }
    }

    /// Construye el catálogo con piezas ya en el formato del modelo (lo usa el modo demostración de
    /// la interfaz, que trae un catálogo pequeño de ejemplo).
    pub fn desde_partes(
        version: &str,
        objetos: Vec<Objeto>,
        tipos: Vec<Tipo>,
        runas: Vec<Runa>,
        sublimaciones: Vec<SublimacionCatalogo>,
        niveles_runa: Vec<u32>,
    ) -> Catalogo {
        let nombres = objetos.iter().map(|o| normalizar(&o.nombre)).collect();
        let por_id = objetos.iter().enumerate().map(|(i, o)| (o.id, i)).collect();
        Catalogo {
            version: version.to_string(),
            generado: String::new(),
            objetos,
            nombres,
            por_id,
            tipos: tipos.into_iter().map(|t| (t.id, t)).collect(),
            ranuras: wakfu_modelo::catalogo::RANURAS.iter().map(|r| Ranura { clave: r.0.into(), nombre: r.1.into() }).collect(),
            stats: STATS_CONOCIDOS.iter().map(|(clave, nombre, pct)| Stat { clave: clave.to_string(), nombre: nombre.to_string(), pct: *pct }).collect(),
            runas,
            sublimaciones,
            conjuntos: Vec::new(),
            niveles_runa,
        }
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    pub fn generado(&self) -> &str {
        &self.generado
    }

    /// Resumen para la interfaz.
    pub fn estado(&self) -> EstadoCatalogo {
        EstadoCatalogo {
            hay: true,
            version: Some(self.version.clone()),
            generado: Some(self.generado.clone()),
            objetos: self.objetos.len(),
            runas: self.runas.len(),
            sublimaciones: self.sublimaciones.len(),
        }
    }

    pub fn objetos(&self) -> &[Objeto] {
        &self.objetos
    }

    pub fn objeto(&self, id: u32) -> Option<&Objeto> {
        self.por_id.get(&id).map(|&i| &self.objetos[i])
    }

    /// Objetos con ese nombre exacto (sin distinguir tildes ni mayúsculas). Puede haber varios
    /// (el mismo objeto en varias rarezas o niveles).
    pub fn por_nombre(&self, nombre: &str) -> Vec<&Objeto> {
        let n = normalizar(nombre);
        self.nombres.iter().enumerate().filter(|(_, x)| **x == n).map(|(i, _)| &self.objetos[i]).collect()
    }

    /// El objeto que mejor encaja con nombre + nivel + rareza (para piezas importadas sin id).
    /// Prefiere la rareza exacta, luego el nivel exacto, luego el más cercano.
    pub fn buscar_pieza(&self, nombre: &str, nivel: Option<u32>, rareza: &str) -> Option<&Objeto> {
        let r = rareza_numero(rareza).map(rareza_clave);
        self.por_nombre(nombre).into_iter().min_by_key(|o| {
            let rareza_mal = r.is_some_and(|r| r != o.rareza);
            let distancia = nivel.map(|n| n.abs_diff(o.nivel)).unwrap_or(0);
            (rareza_mal, distancia, o.id)
        })
    }

    pub fn tipo(&self, id: u32) -> Option<&Tipo> {
        self.tipos.get(&id)
    }

    /// Todos los tipos, ordenados por nombre.
    pub fn tipos(&self) -> Vec<&Tipo> {
        let mut v: Vec<&Tipo> = self.tipos.values().collect();
        v.sort_by(|a, b| a.nombre.cmp(&b.nombre).then(a.id.cmp(&b.id)));
        v
    }

    /// Ranuras donde se puede poner un objeto (según su tipo).
    pub fn ranuras_de(&self, objeto: &Objeto) -> &[String] {
        self.tipos.get(&objeto.tipo).map(|t| t.ranuras.as_slice()).unwrap_or(&[])
    }

    /// ¿Es un arma de dos manos?
    pub fn dos_manos(&self, objeto: &Objeto) -> bool {
        self.tipos.get(&objeto.tipo).is_some_and(|t| t.dos_manos)
    }

    pub fn ranuras(&self) -> &[Ranura] {
        &self.ranuras
    }

    pub fn stats(&self) -> &[Stat] {
        &self.stats
    }

    pub fn stat(&self, clave: &str) -> Option<&Stat> {
        self.stats.iter().find(|s| s.clave == clave)
    }

    pub fn runas(&self) -> &[Runa] {
        &self.runas
    }

    pub fn runa(&self, id: u32) -> Option<&Runa> {
        self.runas.iter().find(|r| r.id == id)
    }

    pub fn sublimaciones(&self) -> &[SublimacionCatalogo] {
        &self.sublimaciones
    }

    pub fn sublimacion(&self, id: u32) -> Option<&SublimacionCatalogo> {
        self.sublimaciones.iter().find(|s| s.id == id)
    }

    /// Sublimación por nombre exacto (sin tildes ni mayúsculas): "Congelación III".
    pub fn sublimacion_por_nombre(&self, nombre: &str) -> Option<&SublimacionCatalogo> {
        let n = normalizar(nombre);
        self.sublimaciones.iter().find(|s| normalizar(&s.nombre) == n)
    }

    pub fn conjuntos(&self) -> &[Conjunto] {
        &self.conjuntos
    }

    pub fn conjunto(&self, id: u32) -> Option<&Conjunto> {
        self.conjuntos.iter().find(|c| c.id == id)
    }

    /// Nivel mínimo de pieza para cada nivel de runa (`[0, 36, 51, …]`).
    pub fn niveles_runa(&self) -> &[u32] {
        &self.niveles_runa
    }

    /// Nivel máximo de runa que admite una pieza de este nivel (1…11).
    pub fn nivel_max_runa(&self, nivel_pieza: u32) -> u32 {
        nivel_max_runa(&self.niveles_runa, nivel_pieza)
    }

    /// Resumen de un objeto para las listas.
    pub fn resumen(&self, o: &Objeto) -> ObjetoResumen {
        let tipo = self.tipos.get(&o.tipo);
        ObjetoResumen {
            id: o.id,
            nombre: o.nombre.clone(),
            nivel: o.nivel,
            rareza: o.rareza.clone(),
            tipo: o.tipo,
            tipo_nombre: tipo.map(|t| t.nombre.clone()).unwrap_or_default(),
            ranuras: tipo.map(|t| t.ranuras.clone()).unwrap_or_default(),
            gfx: o.gfx,
            efectos: o.efectos.clone(),
            valor_orden: None,
        }
    }

    /// Busca objetos. Ver [`Filtro`].
    pub fn buscar(&self, f: &Filtro) -> Vec<ObjetoResumen> {
        let palabras: Vec<String> = normalizar(&f.texto).split(' ').filter(|w| !w.is_empty()).map(String::from).collect();
        let rarezas: Vec<&str> = f.rarezas.iter().filter_map(|r| rareza_numero(r)).map(rareza_clave).collect();
        let mut hallados: Vec<(&Objeto, Option<i32>)> = self
            .objetos
            .iter()
            .enumerate()
            .filter(|(i, o)| {
                if o.oculto && !f.incluir_ocultos {
                    return false;
                }
                if !palabras.iter().all(|p| self.nombres[*i].contains(p.as_str())) {
                    return false;
                }
                if f.tipo.is_some_and(|t| t != o.tipo) || (!f.tipos.is_empty() && !f.tipos.contains(&o.tipo)) {
                    return false;
                }
                if let Some(r) = &f.ranura {
                    if !self.ranuras_de(o).iter().any(|x| x == r) {
                        return false;
                    }
                }
                if f.nivel_min.is_some_and(|n| o.nivel < n) || f.nivel_max.is_some_and(|n| o.nivel > n) {
                    return false;
                }
                if !rarezas.is_empty() && !rarezas.contains(&o.rareza.as_str()) {
                    return false;
                }
                let valor = |s: &str| if f.estricto { valor_directo(o, s) } else { valor_stat(o, s) };
                f.con_stat.iter().all(|s| valor(s) > 0) && f.minimos.iter().all(|m| valor(&m.stat) >= m.min)
            })
            .map(|(_, o)| {
                let v = match &f.orden {
                    Orden::Stat(s) => Some(valor_stat(o, s)),
                    _ => None,
                };
                (o, v)
            })
            .collect();
        hallados.sort_by(|(a, va), (b, vb)| {
            let base = match &f.orden {
                Orden::Nivel => a.nivel.cmp(&b.nivel),
                Orden::Nombre => normalizar(&a.nombre).cmp(&normalizar(&b.nombre)),
                Orden::Stat(_) => va.cmp(vb),
            };
            let base = if f.descendente { base.reverse() } else { base };
            base.then_with(|| a.nombre.cmp(&b.nombre)).then(a.id.cmp(&b.id))
        });
        hallados
            .into_iter()
            .take(f.limite.unwrap_or(LIMITE_POR_DEFECTO))
            .map(|(o, v)| {
                let mut r = self.resumen(o);
                r.valor_orden = v;
                r
            })
            .collect()
    }
}

/// Nivel máximo de runa para una pieza de `nivel_pieza` según la tabla de requisitos (1…11).
pub fn nivel_max_runa(niveles: &[u32], nivel_pieza: u32) -> u32 {
    if niveles.is_empty() {
        return 11;
    }
    (niveles.iter().filter(|n| **n <= nivel_pieza).count() as u32).clamp(1, niveles.len() as u32)
}

/// Suma de los efectos de un objeto con esa característica exacta.
pub fn valor_directo(o: &Objeto, clave: &str) -> i32 {
    o.efectos.iter().filter(|e| e.stat == clave).map(|e| e.valor).sum()
}

/// Valor de una característica en un objeto. Para el dominio o la resistencia de un elemento
/// ("dom_fuego", "res_agua"…) cuenta también el elemental y el «en N elementos» (que puede ir a
/// ese elemento); para el resto, la suma exacta.
pub fn valor_stat(o: &Objeto, clave: &str) -> i32 {
    let directo = valor_directo(o, clave);
    for (prefijo, general, aleatorio) in [("dom_", "dom_elemental", "dom_elem_aleatorio"), ("res_", "res_elemental", "res_elem_aleatorio")]
    {
        if let Some(elem) = clave.strip_prefix(prefijo) {
            if ELEMENTOS.contains(&elem) {
                return directo + valor_directo(o, general) + valor_directo(o, aleatorio);
            }
        }
    }
    directo
}
