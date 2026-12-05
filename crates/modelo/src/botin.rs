//! Avisos de botín: cae un objeto que una build busca (o uno repetido que ya tienes).
//!
//! Lo produce wakfu-botin al leer `Has recogido 1x <objeto> .` en el wakfu.log de cada cliente
//! (solo líneas nuevas). El log no dice la rareza: el aviso dice qué rareza busca cada build.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TipoAviso {
    /// alguna build lo busca (no lo tienes)
    Necesitas,
    /// ninguna lo busca, pero ya lo tienes en alguna build: sirve para destruirlo y sacar recursos para engarces
    Repetido,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Aviso {
    /// único ("a-<ms>-<n>")
    pub id: String,
    /// segundos unix (fecha deducida del log)
    pub ts: i64,
    /// "03:19:45"
    pub hora: String,
    pub objeto: String,
    pub cantidad: u32,
    pub tipo: TipoAviso,
    pub builds: Vec<AvisoBuild>,
    pub visto: bool,
}

/// Una build afectada por el aviso.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AvisoBuild {
    pub build_id: String,
    pub build: String,
    /// nombre del personaje de la build, si tiene
    pub personaje: Option<String>,
    pub ranura: String,
    /// rareza que busca la build (COMMON…EPIC)
    pub rareza: String,
    pub tengo: bool,
    /// posición en `piezas` o en `sublimaciones`
    pub indice: usize,
    pub sublimacion: bool,
}
