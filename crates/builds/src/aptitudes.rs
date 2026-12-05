//! Aptitudes (puntos de característica) del personaje.
//!
//! Claves de `EditorBuild.aptitudes`: `"rama.caracteristica"` → puntos. Ramas: `intelecto`,
//! `fuerza`, `agilidad`, `suerte` y `mayor`.
//!
//! | clave | cada punto da | máx. |
//! |---|---|---|
//! | `intelecto.pct_pv` | +4 % de PdV | — |
//! | `intelecto.res_elemental` | +10 Resistencia elemental | 10 |
//! | `intelecto.barrera` | +1 nivel de Barrera (su valor depende de tu nivel) | 10 |
//! | `intelecto.curas_recibidas` | +6 % de Curas recibidas | 5 |
//! | `intelecto.pct_armadura` | +4 % de los PdV como armadura | 10 |
//! | `fuerza.dom_elemental` | +5 Dominio elemental | — |
//! | `fuerza.dom_mele` | +8 Dominio de melé | 40 |
//! | `fuerza.dom_distancia` | +8 Dominio distancia | 40 |
//! | `fuerza.pv` | +20 PdV | — |
//! | `agilidad.placaje` | +6 Placaje | — |
//! | `agilidad.esquiva` | +6 Esquiva | — |
//! | `agilidad.iniciativa` | +4 Iniciativa | 20 |
//! | `agilidad.placaje_esquiva` | +4 Placaje y +4 Esquiva | — |
//! | `agilidad.voluntad` | +1 Voluntad | 20 |
//! | `suerte.golpe_critico` | +1 % Golpe crítico | 20 |
//! | `suerte.anticipacion` | +1 % Anticipación | 20 |
//! | `suerte.dom_critico` | +4 Dominio crítico | — |
//! | `suerte.dom_espalda` | +6 Dominio espalda | — |
//! | `suerte.dom_berserker` | +8 Dominio berserker | — |
//! | `suerte.dom_cura` | +6 Dominio cura | — |
//! | `suerte.res_espalda` | +4 Resistencia por la espalda | 20 |
//! | `suerte.res_critica` | +4 Resistencia crítica | 20 |
//! | `mayor.pa` | +1 PA | 1 |
//! | `mayor.pm_dominio` | +1 PM y +20 Dominio elemental | 1 |
//! | `mayor.alcance_dominio` | +1 Alcance y +40 Dominio elemental | 1 |
//! | `mayor.pw` | +2 PW | 1 |
//! | `mayor.control_dominio` | +2 Control y +40 Dominio elemental | 1 |
//! | `mayor.danios_infligidos` | +10 % Daños infligidos | 1 |
//! | `mayor.res_elemental` | +50 Resistencia elemental | 1 |
//!
//! Fuente de los valores y topes: WakForge (Tmktahu/WakForge, `src/models/useStats.js` y
//! `src/components/characterSheet/CharacteristicsTabContent.vue`), contrastado con la guía de
//! Gamosaurus «Comprendre les caractéristiques de Wakfu» (un punto por nivel en ciclo
//! Intelecto → Fuerza → Agilidad → Suerte, 50 en cada rama a nivel 200; puntos mayores en los
//! niveles 25, 75, 125, 175 y 225) y con una build pública real de Wakfuli de nivel 245
//! (62 puntos en cada rama y 5 mayores, con los mismos topes de 10/40/20/1).
//!
//! Puntos por rama: `ceil(nivel / 4)` (50 a nivel 200, 62 a nivel 245; cuadra con las dos
//! fuentes). Mayores: `floor((nivel + 25) / 50)` (4 a nivel 200, 5 a nivel 245). WakForge usa
//! `floor((nivel+2)/4)`, `floor((nivel+1)/4)`… y un tope de 4 mayores de cuando el máximo era 200;
//! aquí se usa lo que se ve en las builds actuales. Es aproximado en los niveles intermedios.

use wakfu_modelo::calculo::{DefAptitud, RamaAptitudes};

/// Una aptitud y lo que da cada punto.
#[derive(Debug, Clone, Copy)]
pub struct Aptitud {
    pub clave: &'static str,
    pub nombre: &'static str,
    pub efecto: &'static str,
    pub max: Option<u32>,
    /// (característica, cantidad por punto)
    pub aporta: &'static [(&'static str, i64)],
}

/// Ramas: (clave, nombre).
pub const RAMAS: [(&str, &str); 5] =
    [("intelecto", "Intelecto"), ("fuerza", "Fuerza"), ("agilidad", "Agilidad"), ("suerte", "Suerte"), ("mayor", "Mayor")];

pub const APTITUDES: &[Aptitud] = &[
    Aptitud { clave: "intelecto.pct_pv", nombre: "% de PdV", efecto: "+4 % de PdV", max: None, aporta: &[("pct_pv", 4)] },
    Aptitud {
        clave: "intelecto.res_elemental",
        nombre: "Resistencia elemental",
        efecto: "+10 Resistencia elemental",
        max: Some(10),
        aporta: &[("res_elemental", 10)],
    },
    Aptitud {
        clave: "intelecto.barrera",
        nombre: "Barrera",
        efecto: "+1 nivel de Barrera (reduce el primer golpe de cada turno; su valor depende de tu nivel)",
        max: Some(10),
        aporta: &[("barrera", 1)],
    },
    Aptitud {
        clave: "intelecto.curas_recibidas",
        nombre: "% de Curas recibidas",
        efecto: "+6 % de Curas recibidas",
        max: Some(5),
        aporta: &[("curas_recibidas", 6)],
    },
    Aptitud {
        clave: "intelecto.pct_armadura",
        nombre: "% de PdV en armadura",
        efecto: "+4 % de los PdV como armadura al empezar el combate",
        max: Some(10),
        aporta: &[("pct_armadura", 4)],
    },
    Aptitud {
        clave: "fuerza.dom_elemental",
        nombre: "Dominio elemental",
        efecto: "+5 Dominio elemental",
        max: None,
        aporta: &[("dom_elemental", 5)],
    },
    Aptitud {
        clave: "fuerza.dom_mele",
        nombre: "Dominio de melé",
        efecto: "+8 Dominio de melé",
        max: Some(40),
        aporta: &[("dom_mele", 8)],
    },
    Aptitud {
        clave: "fuerza.dom_distancia",
        nombre: "Dominio distancia",
        efecto: "+8 Dominio distancia",
        max: Some(40),
        aporta: &[("dom_distancia", 8)],
    },
    Aptitud { clave: "fuerza.pv", nombre: "PdV", efecto: "+20 PdV", max: None, aporta: &[("pv", 20)] },
    Aptitud { clave: "agilidad.placaje", nombre: "Placaje", efecto: "+6 Placaje", max: None, aporta: &[("placaje", 6)] },
    Aptitud { clave: "agilidad.esquiva", nombre: "Esquiva", efecto: "+6 Esquiva", max: None, aporta: &[("esquiva", 6)] },
    Aptitud { clave: "agilidad.iniciativa", nombre: "Iniciativa", efecto: "+4 Iniciativa", max: Some(20), aporta: &[("iniciativa", 4)] },
    Aptitud {
        clave: "agilidad.placaje_esquiva",
        nombre: "Placaje y Esquiva",
        efecto: "+4 Placaje y +4 Esquiva",
        max: None,
        aporta: &[("placaje", 4), ("esquiva", 4)],
    },
    Aptitud { clave: "agilidad.voluntad", nombre: "Voluntad", efecto: "+1 Voluntad", max: Some(20), aporta: &[("voluntad", 1)] },
    Aptitud {
        clave: "suerte.golpe_critico",
        nombre: "% de Golpe crítico",
        efecto: "+1 % de Golpe crítico",
        max: Some(20),
        aporta: &[("golpe_critico", 1)],
    },
    Aptitud {
        clave: "suerte.anticipacion",
        nombre: "% de Anticipación",
        efecto: "+1 % de Anticipación",
        max: Some(20),
        aporta: &[("anticipacion", 1)],
    },
    Aptitud {
        clave: "suerte.dom_critico",
        nombre: "Dominio crítico",
        efecto: "+4 Dominio crítico",
        max: None,
        aporta: &[("dom_critico", 4)],
    },
    Aptitud {
        clave: "suerte.dom_espalda",
        nombre: "Dominio espalda",
        efecto: "+6 Dominio espalda",
        max: None,
        aporta: &[("dom_espalda", 6)],
    },
    Aptitud {
        clave: "suerte.dom_berserker",
        nombre: "Dominio berserker",
        efecto: "+8 Dominio berserker",
        max: None,
        aporta: &[("dom_berserker", 8)],
    },
    Aptitud { clave: "suerte.dom_cura", nombre: "Dominio cura", efecto: "+6 Dominio cura", max: None, aporta: &[("dom_cura", 6)] },
    Aptitud {
        clave: "suerte.res_espalda",
        nombre: "Resistencia por la espalda",
        efecto: "+4 Resistencia por la espalda",
        max: Some(20),
        aporta: &[("res_espalda", 4)],
    },
    Aptitud {
        clave: "suerte.res_critica",
        nombre: "Resistencia crítica",
        efecto: "+4 Resistencia crítica",
        max: Some(20),
        aporta: &[("res_critica", 4)],
    },
    Aptitud { clave: "mayor.pa", nombre: "PA", efecto: "+1 PA", max: Some(1), aporta: &[("pa", 1)] },
    Aptitud {
        clave: "mayor.pm_dominio",
        nombre: "PM y Dominio",
        efecto: "+1 PM y +20 Dominio elemental",
        max: Some(1),
        aporta: &[("pm", 1), ("dom_elemental", 20)],
    },
    Aptitud {
        clave: "mayor.alcance_dominio",
        nombre: "Alcance y Dominio",
        efecto: "+1 Alcance y +40 Dominio elemental",
        max: Some(1),
        aporta: &[("alcance", 1), ("dom_elemental", 40)],
    },
    Aptitud { clave: "mayor.pw", nombre: "PW", efecto: "+2 PW", max: Some(1), aporta: &[("pw", 2)] },
    Aptitud {
        clave: "mayor.control_dominio",
        nombre: "Control y Dominio",
        efecto: "+2 Control y +40 Dominio elemental",
        max: Some(1),
        aporta: &[("control", 2), ("dom_elemental", 40)],
    },
    Aptitud {
        clave: "mayor.danios_infligidos",
        nombre: "% de Daños infligidos",
        efecto: "+10 % de Daños infligidos",
        max: Some(1),
        aporta: &[("danios_infligidos", 10)],
    },
    Aptitud {
        clave: "mayor.res_elemental",
        nombre: "Resistencia elemental",
        efecto: "+50 Resistencia elemental",
        max: Some(1),
        aporta: &[("res_elemental", 50)],
    },
];

pub fn aptitud(clave: &str) -> Option<&'static Aptitud> {
    APTITUDES.iter().find(|a| a.clave == clave)
}

/// Rama de una clave ("fuerza.dom_mele" → "fuerza").
pub fn rama_de(clave: &str) -> &str {
    clave.split('.').next().unwrap_or("")
}

/// Puntos disponibles en una rama a un nivel.
pub fn limite_rama(rama: &str, nivel: u32) -> u32 {
    match rama {
        "mayor" => (nivel + 25) / 50,
        "intelecto" | "fuerza" | "agilidad" | "suerte" => nivel.div_ceil(4),
        _ => 0,
    }
}

/// Definiciones para la interfaz.
pub fn definiciones() -> Vec<DefAptitud> {
    APTITUDES
        .iter()
        .map(|a| DefAptitud {
            clave: a.clave.to_string(),
            rama: rama_de(a.clave).to_string(),
            nombre: a.nombre.to_string(),
            efecto: a.efecto.to_string(),
            max: a.max,
        })
        .collect()
}

/// Puntos usados y disponibles por rama.
pub fn ramas(aptitudes: &std::collections::BTreeMap<String, u32>, nivel: u32) -> Vec<RamaAptitudes> {
    RAMAS
        .iter()
        .map(|(rama, nombre)| RamaAptitudes {
            rama: rama.to_string(),
            nombre: nombre.to_string(),
            usados: aptitudes.iter().filter(|(k, _)| rama_de(k) == *rama && aptitud(k).is_some()).map(|(_, v)| *v).sum(),
            limite: limite_rama(rama, nivel),
        })
        .collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn limites_por_nivel() {
        assert_eq!(limite_rama("fuerza", 200), 50);
        assert_eq!(limite_rama("suerte", 245), 62);
        assert_eq!(limite_rama("mayor", 24), 0);
        assert_eq!(limite_rama("mayor", 25), 1);
        assert_eq!(limite_rama("mayor", 200), 4);
        assert_eq!(limite_rama("mayor", 245), 5);
        assert_eq!(limite_rama("otra", 245), 0);
    }

    #[test]
    fn claves_unicas_y_con_rama_conocida() {
        for a in APTITUDES {
            assert_eq!(APTITUDES.iter().filter(|b| b.clave == a.clave).count(), 1, "{}", a.clave);
            assert!(RAMAS.iter().any(|r| r.0 == rama_de(a.clave)), "{}", a.clave);
        }
        assert_eq!(definiciones().len(), APTITUDES.len());
    }
}
