//! Formato del archivo `data/catalogo/catalogo.json` (design/contratos-builds.md, sección 1).
//!
//! JSON compacto con claves cortas para que pese poco. Lo escribe la descarga
//! (`wakfu-tools descargar --solo catalogo`) y lo lee [`crate::Catalogo::cargar`].

use std::collections::BTreeMap;

use serde::de::{self, SeqAccess, Visitor};
use serde::ser::SerializeSeq;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

fn es_falso(b: &bool) -> bool {
    !*b
}

fn es_cero(n: &u32) -> bool {
    *n == 0
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct ArchivoCatalogo {
    /// versión del juego ("1.93.1.62")
    pub version: String,
    /// fecha de generación ("2026-11-12")
    pub generado: String,
    /// número de rareza → clave (COMMON…EPIC)
    pub rarezas: BTreeMap<String, String>,
    /// ranuras del personaje, en el orden en que se dibujan
    pub ranuras: Vec<RanuraArchivo>,
    /// id de tipo → tipo
    pub tipos: BTreeMap<String, TipoArchivo>,
    /// clave de característica → nombre y si es porcentaje
    pub stats: BTreeMap<String, StatArchivo>,
    pub items: Vec<ItemArchivo>,
    pub sublimaciones: Vec<SublimacionArchivo>,
    pub runas: Vec<RunaArchivo>,
    /// id de conjunto → conjunto
    pub conjuntos: BTreeMap<String, ConjuntoArchivo>,
    /// nivel mínimo de pieza para cada nivel de runa: `[0, 36, 51, …]` (nivel 1 = índice 0)
    #[serde(rename = "nivelesRuna")]
    pub niveles_runa: Vec<u32>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct RanuraArchivo {
    pub k: String,
    pub es: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct TipoArchivo {
    pub es: String,
    pub ranuras: Vec<String>,
    #[serde(rename = "dosManos", skip_serializing_if = "es_falso")]
    pub dos_manos: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct StatArchivo {
    pub es: String,
    pub pct: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct ItemArchivo {
    pub id: u32,
    /// nombre en español
    pub n: String,
    pub lvl: u32,
    /// rareza (número)
    pub r: u8,
    /// tipo
    pub t: u32,
    /// gfxId
    #[serde(skip_serializing_if = "Option::is_none")]
    pub g: Option<u32>,
    /// conjunto
    #[serde(skip_serializing_if = "Option::is_none")]
    pub set: Option<u32>,
    /// efectos: [stat, valor] o [stat, valor, nº de elementos]
    pub fx: Vec<Fx>,
    /// efectos que no son una característica
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub txt: Vec<String>,
    /// engarces máximos
    #[serde(skip_serializing_if = "es_cero")]
    pub eng: u32,
    /// los efectos crecen con el nivel del objeto (calculados a nivel 50)
    #[serde(skip_serializing_if = "es_falso")]
    pub esc: bool,
    /// oculto en la enciclopedia del juego
    #[serde(skip_serializing_if = "es_falso")]
    pub x: bool,
}

/// Un efecto: `[stat, valor]` o `[stat, valor, nº de elementos]`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Fx {
    pub stat: String,
    pub valor: i32,
    pub elementos: Option<u32>,
}

impl Serialize for Fx {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut seq = s.serialize_seq(Some(if self.elementos.is_some() { 3 } else { 2 }))?;
        seq.serialize_element(&self.stat)?;
        seq.serialize_element(&self.valor)?;
        if let Some(n) = self.elementos {
            seq.serialize_element(&n)?;
        }
        seq.end()
    }
}

impl<'de> Deserialize<'de> for Fx {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Fx;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("[stat, valor] o [stat, valor, elementos]")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Fx, A::Error> {
                let stat: String = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(0, &self))?;
                let valor: f64 = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(1, &self))?;
                let elementos: Option<f64> = seq.next_element()?;
                while seq.next_element::<de::IgnoredAny>()?.is_some() {}
                Ok(Fx { stat, valor: valor.round() as i32, elementos: elementos.map(|e| e.max(0.0) as u32) })
            }
        }
        d.deserialize_seq(V)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct SublimacionArchivo {
    pub id: u32,
    pub n: String,
    pub r: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub g: Option<u32>,
    /// colores en orden: "AAV" (R rojo, V verde, A azul, B blanco)
    pub engarces: String,
    #[serde(skip_serializing_if = "es_falso")]
    pub epica: bool,
    #[serde(skip_serializing_if = "es_falso")]
    pub reliquia: bool,
    pub estado: u32,
    pub nivel: u32,
    pub txt: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct RunaArchivo {
    pub id: u32,
    pub n: String,
    pub stat: String,
    /// "R", "V" o "A"
    pub color: String,
    /// valor por nivel de runa (índice 0 = nivel 1)
    pub valores: Vec<i32>,
    /// ranuras donde se duplica
    pub doble: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub g: Option<u32>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct ConjuntoArchivo {
    pub n: String,
    pub items: Vec<u32>,
}
