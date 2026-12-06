//! Cálculo de una build pública real de Wakfuli con el catálogo real (si está descargado).

use std::path::PathBuf;

use wakfu_builds::{calcular, danio};
use wakfu_catalogo::Catalogo;
use wakfu_modelo::calculo::{Alcance, Hechizo};

#[test]
fn build_real_de_wakfuli() {
    let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let Ok(cat) = Catalogo::cargar(&raiz.join("data")) else {
        eprintln!("sin catálogo real descargado: me salto esta prueba");
        return;
    };
    let texto = std::fs::read_to_string(raiz.join("crates/wakfuli/tests/fixtures/build_real.json")).expect("fixture");
    let raw: serde_json::Value = serde_json::from_str(&texto).expect("json");
    let b = wakfu_wakfuli::normalizar(&raw, None).expect("build");
    let t = calcular(&b, &cat);
    for s in &t.stats {
        let d = &s.desglose;
        eprintln!(
            "{:<28} {:>6}  base {:>5} apt {:>5} equipo {:>5} runas {:>4} subl {:>3}",
            s.nombre, s.total, d.base, d.aptitudes, d.equipo, d.runas, d.sublimaciones
        );
    }
    for a in &t.avisos {
        eprintln!("aviso {:?} {}: {}", a.gravedad, a.codigo, a.texto);
    }
    // todas las piezas están en el catálogo (Wakfuli trae el id)
    assert!(!t.avisos.iter().any(|a| a.codigo == "sin_catalogo"), "{:?}", t.avisos);
    // una reliquia (Hoja de Toross) y un épico (Anteojos de Richard): sin avisos de rareza
    assert!(!t.avisos.iter().any(|a| a.codigo == "dos_reliquias" || a.codigo == "dos_epicos"));
    // aptitudes dentro de los límites de nivel 245 (62 por rama, 5 mayores)
    assert!(!t.avisos.iter().any(|a| a.codigo.starts_with("aptitud")), "{:?}", t.avisos);
    // PA: 6 base + 1 mayor + equipo; con números razonables para un nivel 245
    assert!((10..=14).contains(&t.valor("pa")), "PA {}", t.valor("pa"));
    assert!(t.valor("pv") > 5000, "PdV {}", t.valor("pv"));
    let d = danio(&b, &t, &Hechizo { base: 50.0, alcance: Alcance::Mele, ..Default::default() });
    eprintln!("daño de un hechizo de 50 de base en melé: {d:#?}");
    assert!(d.normal > 50.0);
}
