//! Modo demostración de la pantalla de builds (`?demo=1` en un navegador, sin back): un catálogo
//! pequeño de ejemplo (`demo_catalogo.json`) y el mismo cálculo que hace el back (`wakfu-builds`),
//! así el editor funciona igual que en la app.

use std::cell::OnceCell;

use serde::Deserialize;
use wakfu_catalogo::Catalogo;
use wakfu_modelo::almacen::Mazmorra;
use wakfu_modelo::builds::Build;
use wakfu_modelo::calculo::{Danio, DefAptitud, Hechizo, RamaAptitudes, Totales};
use wakfu_modelo::catalogo::{EstadoCatalogo, Filtro, Objeto, ObjetoResumen, Runa, SublimacionCatalogo, Tipo};

/// El catálogo de ejemplo tal como está en el JSON.
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct CatDemo {
    pub estado: EstadoCatalogo,
    pub tipos: Vec<Tipo>,
    pub objetos: Vec<Objeto>,
    pub runas: Vec<Runa>,
    pub niveles: Vec<u32>,
    pub sublimaciones: Vec<SublimacionCatalogo>,
}

/// Builds y mazmorras de ejemplo que van con el catálogo.
#[derive(Deserialize, Default)]
#[serde(default)]
struct DatosDemo {
    builds: Vec<Build>,
    mazmorras: Vec<Mazmorra>,
}

thread_local! {
    static CAT: OnceCell<&'static CatDemo> = const { OnceCell::new() };
    static CATALOGO: OnceCell<&'static Catalogo> = const { OnceCell::new() };
}

pub fn cat() -> &'static CatDemo {
    CAT.with(|c| *c.get_or_init(|| Box::leak(Box::new(serde_json::from_str(include_str!("demo_catalogo.json")).unwrap_or_default()))))
}

fn catalogo() -> &'static Catalogo {
    CATALOGO.with(|c| {
        *c.get_or_init(|| {
            let d = cat();
            let version = d.estado.version.clone().unwrap_or_default();
            Box::leak(Box::new(Catalogo::desde_partes(
                &version,
                d.objetos.clone(),
                d.tipos.clone(),
                d.runas.clone(),
                d.sublimaciones.clone(),
                d.niveles.clone(),
            )))
        })
    })
}

/// Builds y mazmorras de ejemplo (las añade el modo demostración de la app).
pub fn datos() -> (Vec<Build>, Vec<Mazmorra>) {
    let d: DatosDemo = serde_json::from_str(include_str!("demo_datos.json")).unwrap_or_default();
    (d.builds, d.mazmorras)
}

pub fn estado() -> EstadoCatalogo {
    cat().estado.clone()
}

pub fn objeto(id: u32) -> Option<Objeto> {
    catalogo().objeto(id).cloned()
}

pub fn buscar(filtro: &Filtro) -> Vec<ObjetoResumen> {
    catalogo().buscar(filtro)
}

pub fn calcular(build: &Build) -> Totales {
    wakfu_builds::calcular(build, catalogo())
}

pub fn danio(build: &Build, hechizo: &Hechizo) -> Danio {
    let t = calcular(build);
    wakfu_builds::danio(build, &t, hechizo)
}

pub fn aptitudes() -> Vec<DefAptitud> {
    wakfu_builds::aptitudes::definiciones()
}

pub fn limites(nivel: Option<u32>) -> Vec<RamaAptitudes> {
    wakfu_builds::aptitudes::ramas(&Default::default(), nivel.unwrap_or(245))
}

pub fn importar(_enlace: &str) -> Result<Build, String> {
    Err("En el modo demostración no hay conexión: abre la app de escritorio para importar de Wakfuli.".into())
}
