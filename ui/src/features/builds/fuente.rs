//! De dónde salen los datos del catálogo y los cálculos: los comandos del back o, en el modo
//! demostración (`?demo=1` en un navegador, sin back), los ejemplos de [`super::demo`].
//!
//! Las colecciones (builds, personajes, mazmorras…) y las escrituras van por `crate::app::datos`.

use wakfu_modelo::builds::Build;
use wakfu_modelo::calculo::{Danio, DefAptitud, Hechizo, RamaAptitudes, Totales};
use wakfu_modelo::catalogo::{EstadoCatalogo, Filtro, Objeto, ObjetoResumen, Runa, SublimacionCatalogo, Tipo};

use super::demo;
use crate::api;

fn es_demo() -> bool {
    crate::app::demo::activo()
}

pub async fn catalogo_estado() -> Result<EstadoCatalogo, String> {
    if es_demo() {
        return Ok(demo::estado());
    }
    api::catalogo::estado().await
}

pub async fn catalogo_recargar() -> Result<EstadoCatalogo, String> {
    if es_demo() {
        return Ok(demo::estado());
    }
    api::catalogo::recargar().await
}

pub async fn tipos() -> Result<Vec<Tipo>, String> {
    if es_demo() {
        return Ok(demo::cat().tipos.clone());
    }
    api::catalogo::tipos().await
}

pub async fn runas() -> Result<Vec<Runa>, String> {
    if es_demo() {
        return Ok(demo::cat().runas.clone());
    }
    api::catalogo::runas().await
}

pub async fn niveles_runa() -> Result<Vec<u32>, String> {
    if es_demo() {
        return Ok(demo::cat().niveles.clone());
    }
    api::catalogo::niveles_runa().await
}

pub async fn sublimaciones() -> Result<Vec<SublimacionCatalogo>, String> {
    if es_demo() {
        return Ok(demo::cat().sublimaciones.clone());
    }
    api::catalogo::sublimaciones().await
}

pub async fn objeto(id: u32) -> Result<Option<Objeto>, String> {
    if es_demo() {
        return Ok(demo::objeto(id));
    }
    api::catalogo::objeto(id).await
}

pub async fn buscar(filtro: &Filtro) -> Result<Vec<ObjetoResumen>, String> {
    if es_demo() {
        return Ok(demo::buscar(filtro));
    }
    api::catalogo::buscar(filtro).await
}

pub async fn calcular(build: &Build) -> Result<Totales, String> {
    if es_demo() {
        return Ok(demo::calcular(build));
    }
    api::builds::calcular(build).await
}

pub async fn danio(build: &Build, hechizo: &Hechizo) -> Result<Danio, String> {
    if es_demo() {
        return Ok(demo::danio(build, hechizo));
    }
    api::builds::danio(build, hechizo).await
}

pub async fn aptitudes() -> Result<Vec<DefAptitud>, String> {
    if es_demo() {
        return Ok(demo::aptitudes());
    }
    api::builds::aptitudes().await
}

pub async fn limites(nivel: Option<u32>) -> Result<Vec<RamaAptitudes>, String> {
    if es_demo() {
        return Ok(demo::limites(nivel));
    }
    api::builds::limites_aptitudes(nivel).await
}

pub async fn importar_wakfuli(enlace: &str) -> Result<Build, String> {
    if es_demo() {
        return demo::importar(enlace);
    }
    api::wakfuli::importar(enlace).await
}
