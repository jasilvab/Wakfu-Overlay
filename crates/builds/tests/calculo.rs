//! Pruebas del cálculo con un catálogo pequeño y cuentas hechas a mano.

use std::collections::BTreeMap;

use wakfu_builds::{calcular, calcular_con, danio, efecto_desde_texto, engarces_cumplen, resistencia_pct, validar};
use wakfu_catalogo::Catalogo;
use wakfu_modelo::builds::{Build, EditorBuild, Engarce, Pieza, Sublimacion};
use wakfu_modelo::calculo::{Alcance, Desglose, Gravedad, Hechizo, TotalStat, Totales};

const CATALOGO: &str = r#"{
  "version": "prueba", "generado": "2026-11-12",
  "tipos": {
    "134": {"es": "Casco", "ranuras": ["HEAD"]},
    "103": {"es": "Anillo", "ranuras": ["LEFT_HAND", "RIGHT_HAND"]},
    "101": {"es": "Hacha (Dos manos)", "ranuras": ["FIRST_WEAPON"], "dosManos": true},
    "189": {"es": "Escudo (Segunda mano)", "ranuras": ["SECOND_WEAPON"]},
    "119": {"es": "Botas", "ranuras": ["LEGS"]}
  },
  "items": [
    {"id": 1, "n": "Casco de prueba", "lvl": 100, "r": 4, "t": 134, "fx": [["pv", 200], ["pa", 1], ["dom_elem_aleatorio", 100, 2], ["golpe_critico", 5], ["res_elem_aleatorio", 30, 3]], "eng": 4},
    {"id": 2, "n": "Anillo A", "lvl": 100, "r": 3, "t": 103, "fx": [["dom_fuego", 50], ["res_elemental", 20]], "eng": 4},
    {"id": 3, "n": "Anillo B", "lvl": 100, "r": 3, "t": 103, "fx": [["dom_mele", 40]], "eng": 4},
    {"id": 4, "n": "Hacha", "lvl": 120, "r": 5, "t": 101, "fx": [["pv", 100], ["dom_elemental", 80]], "eng": 4},
    {"id": 5, "n": "Escudo", "lvl": 100, "r": 3, "t": 189, "fx": [["res_elemental", 10]]},
    {"id": 6, "n": "Botas reliquia", "lvl": 50, "r": 5, "t": 119, "fx": [["pm", 1]], "eng": 2},
    {"id": 7, "n": "Botas de nivel 200", "lvl": 200, "r": 4, "t": 119, "fx": [["pv", 300]], "eng": 4}
  ],
  "runas": [
    {"id": 27097, "n": "Dominio de melé", "stat": "dom_mele", "color": "R", "valores": [1,3,4,6,7,10,15,19,24,30,33], "doble": ["HEAD", "BACK"]},
    {"id": 27109, "n": "Vida", "stat": "pv", "color": "A", "valores": [4,8,12,16,20,28,40,52,64,80,88], "doble": ["FIRST_WEAPON", "HEAD"]}
  ],
  "sublimaciones": [
    {"id": 31650, "n": "Congelación III", "r": 4, "engarces": "AAV", "estado": 8519, "nivel": 3, "txt": "Congelación (nivel 3)"},
    {"id": 24130, "n": "Inflexibilidad", "r": 3, "engarces": "", "epica": true, "estado": 5073, "nivel": 1, "txt": "Inflexible (nivel 1)"},
    {"id": 24131, "n": "Constancia", "r": 3, "engarces": "", "epica": true, "estado": 5074, "nivel": 1, "txt": "Constancia (nivel 1)"}
  ],
  "nivelesRuna": [0, 36, 51, 66, 81, 96, 126, 141, 171, 186, 216]
}"#;

fn cat() -> Catalogo {
    Catalogo::desde_str(CATALOGO).expect("catálogo de prueba")
}

fn pieza(ranura: &str, id: u32) -> Pieza {
    Pieza { ranura: ranura.into(), id: Some(id), ..Default::default() }
}

fn aptitudes(lista: &[(&str, u32)]) -> BTreeMap<String, u32> {
    lista.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}

fn codigos(t: &[wakfu_modelo::calculo::AvisoValidacion]) -> Vec<String> {
    t.iter().map(|a| a.codigo.clone()).collect()
}

#[test]
fn personaje_sin_equipo() {
    let b = Build { clase: "Yopuka".into(), nivel: Some(100), ..Default::default() };
    let t = calcular(&b, &cat());
    assert_eq!(t.nivel, 100);
    // PdV = 50 + 10 × 100
    assert_eq!(t.valor("pv"), 1050);
    assert_eq!(t.stat("pv").map(|s| s.desglose.base), Some(1050));
    assert_eq!((t.valor("pa"), t.valor("pm"), t.valor("pw"), t.valor("golpe_critico")), (6, 3, 6, 3));
    assert_eq!(t.valor("res_fuego_pct"), 0);
    assert!(t.avisos.is_empty(), "{:?}", t.avisos);
}

#[test]
fn xelor_tiene_12_pw_y_nivel_por_defecto() {
    let b = Build { clase: "Xelor".into(), ..Default::default() };
    let t = calcular(&b, &cat());
    assert_eq!(t.nivel, 245);
    assert_eq!(t.valor("pw"), 12);
    assert_eq!(t.valor("pv"), 50 + 2450);
}

/// Build completa con cuentas a mano (ver los comentarios).
#[test]
fn build_con_aptitudes_runas_y_elementos() {
    let mut casco = pieza("HEAD", 1);
    casco.elementos = vec!["fuego".into(), "Agua".into()];
    casco.engarces = vec![
        // casco de nivel 100 → runas de nivel 6 como mucho; melé nivel 6 = 10, ×2 en el casco = 20
        Engarce { color: "R".into(), runa: Some(27097), nivel: 6 },
        // vida pedida a nivel 11 → se cuenta a nivel 6 = 28, ×2 en el casco = 56 (y avisa)
        Engarce { color: "A".into(), runa: Some(27109), nivel: 11 },
    ];
    let b = Build {
        clase: "Yopuka".into(),
        nivel: Some(150),
        piezas: vec![casco, pieza("LEFT_HAND", 2), pieza("RIGHT_HAND", 3)],
        editor: Some(EditorBuild {
            aptitudes: aptitudes(&[("fuerza.dom_elemental", 10), ("intelecto.pct_pv", 10), ("mayor.pa", 1), ("fuerza.pv", 5)]),
            ..Default::default()
        }),
        ..Default::default()
    };
    let t = calcular(&b, &cat());

    // PdV: base 50 + 1500 = 1550; aptitudes 5 × 20 = 100; casco 200; runa 56 → 1906 planos;
    // × (1 + 10 × 4 / 100) = 2668,4 → 2668. Lo que suma el % (762) va a «aptitudes».
    let pv = t.stat("pv").expect("pv");
    assert_eq!(pv.total, 2668);
    assert_eq!(pv.desglose, Desglose { base: 1550, aptitudes: 100 + 762, equipo: 200, runas: 56, sublimaciones: 0, conjuntos: 0 });

    // PA: 6 + 1 (mayor) + 1 (casco)
    assert_eq!(t.valor("pa"), 8);
    // dominio elemental de aptitudes: 10 × 5 = 50
    assert_eq!(t.valor("dom_elemental"), 50);
    // fuego: 50 elemental + 100 (casco, 2 elementos: fuego y agua) + 50 (Anillo A)
    assert_eq!(t.valor("dom_fuego"), 200);
    assert_eq!(t.stat("dom_fuego").map(|s| s.desglose.equipo), Some(150));
    assert_eq!(t.valor("dom_agua"), 150);
    assert_eq!(t.valor("dom_tierra"), 50);
    assert_eq!(t.valor("dom_aire"), 50);
    // melé: 40 (Anillo B) + 20 (runa doblada en el casco)
    assert_eq!(t.stat("dom_mele").map(|s| (s.total, s.desglose.equipo, s.desglose.runas)), Some((60, 40, 20)));
    // resistencia: 20 elemental (Anillo A) + 30 en 3 elementos (fuego, agua y, como falta uno, tierra)
    assert_eq!(t.valor("res_fuego"), 50);
    assert_eq!(t.valor("res_tierra"), 50);
    assert_eq!(t.valor("res_aire"), 20);
    // % = floor((1 − 0,8^(50/100)) × 100) = floor(10,56) = 10; aire: floor(4,36) = 4
    assert_eq!(t.valor("res_fuego_pct"), 10);
    assert_eq!(t.valor("res_aire_pct"), 4);
    assert!(t.stat("res_fuego_pct").is_some_and(|s| s.derivado && s.pct));
    // crítico: 3 + 5
    assert_eq!(t.valor("golpe_critico"), 8);
    // elementos usados en el casco
    assert_eq!(t.elementos, vec![("HEAD".to_string(), vec!["fuego".to_string(), "agua".to_string(), "tierra".to_string()])]);
    // aptitudes usadas
    let fuerza = t.aptitudes.iter().find(|r| r.rama == "fuerza").expect("fuerza");
    assert_eq!((fuerza.usados, fuerza.limite), (15, 38));
    // avisos: runa por encima del nivel y un elemento sin elegir para la resistencia
    let c = codigos(&t.avisos);
    assert!(c.contains(&"runa_nivel".to_string()), "{c:?}");
    assert!(c.contains(&"elementos_sin_elegir".to_string()), "{c:?}");
    assert_eq!(c.len(), 2, "{c:?}");
}

#[test]
fn elemento_principal_rellena_los_aleatorios() {
    let b = Build {
        nivel: Some(150),
        piezas: vec![pieza("HEAD", 1)],
        editor: Some(EditorBuild { elemento: Some("aire".into()), ..Default::default() }),
        ..Default::default()
    };
    let t = calcular(&b, &cat());
    // 2 elementos sin elegir → aire (el principal) y fuego
    assert_eq!(t.valor("dom_aire"), 100);
    assert_eq!(t.valor("dom_fuego"), 100);
    assert_eq!(t.valor("dom_agua"), 0);
}

#[test]
fn sublimaciones_a_mano() {
    let mut opciones = BTreeMap::new();
    opciones.insert("sublimaciones".to_string(), serde_json::json!({"dom_critico": 60, "pv": 100}));
    let b = Build { nivel: Some(100), editor: Some(EditorBuild { opciones, ..Default::default() }), ..Default::default() };
    let t = calcular(&b, &cat());
    assert_eq!(t.stat("dom_critico").map(|s| s.desglose.sublimaciones), Some(60));
    assert_eq!(t.valor("pv"), 1150);
}

#[test]
fn arma_de_dos_manos_repetida_como_en_wakfuli_no_cuenta_doble() {
    let b = Build { nivel: Some(200), piezas: vec![pieza("FIRST_WEAPON", 4), pieza("SECOND_WEAPON", 4)], ..Default::default() };
    let t = calcular(&b, &cat());
    assert_eq!(t.valor("pv"), 50 + 2000 + 100);
    assert_eq!(t.valor("dom_fuego"), 80);
    assert!(t.avisos.is_empty(), "{:?}", t.avisos);
}

#[test]
fn validaciones() {
    let mut escudo = pieza("SECOND_WEAPON", 5);
    escudo.engarces = vec![Engarce { color: "R".into(), runa: Some(27097), nivel: 1 }];
    let mut casco_mal = pieza("HEAD", 4); // un hacha en el casco
    casco_mal.engarces = vec![Engarce { color: "V".into(), runa: Some(27097), nivel: 1 }];
    let b = Build {
        nivel: Some(150),
        piezas: vec![
            pieza("FIRST_WEAPON", 4),
            escudo,
            pieza("LEGS", 6),
            pieza("LEGS", 7),
            pieza("LEFT_HAND", 2),
            pieza("RIGHT_HAND", 2),
            casco_mal,
        ],
        sublimaciones: vec![
            Sublimacion { nombre: "Inflexibilidad".into(), ..Default::default() },
            Sublimacion { id: Some(24131), ..Default::default() },
            Sublimacion { nombre: "Congelación III".into(), ..Default::default() },
        ],
        editor: Some(EditorBuild { aptitudes: aptitudes(&[("fuerza.dom_mele", 41), ("rara.cosa", 3)]), ..Default::default() }),
        ..Default::default()
    };
    let av = validar(&b, Some(&cat()));
    let c = codigos(&av);
    for esperado in [
        "dos_manos",
        "dos_reliquias",
        "nivel_pieza",
        "anillo_repetido",
        "ranura_incorrecta",
        "ranura_repetida",
        "engarces_max",
        "runa_color",
        "aptitudes_max",
        "aptitudes_rama",
        "aptitud_desconocida",
        "sublimaciones_epicas",
        "sublimacion_engarces",
    ] {
        assert!(c.contains(&esperado.to_string()), "falta {esperado}: {c:?}");
    }
    let nivel = av.iter().find(|a| a.codigo == "nivel_pieza").expect("nivel");
    assert_eq!(nivel.gravedad, Gravedad::Error);
    assert_eq!(nivel.ranura.as_deref(), Some("LEGS"));
    assert!(nivel.texto.contains("Botas de nivel 200"), "{}", nivel.texto);
}

#[test]
fn sublimacion_con_engarces_que_cumplen() {
    let mut casco = pieza("HEAD", 1);
    casco.engarces = ["R", "A", "B", "V"].iter().map(|c| Engarce { color: c.to_string(), runa: None, nivel: 0 }).collect();
    let b = Build {
        nivel: Some(150),
        piezas: vec![casco],
        sublimaciones: vec![Sublimacion { nombre: "Congelación III".into(), ..Default::default() }],
        ..Default::default()
    };
    let c = codigos(&validar(&b, Some(&cat())));
    assert!(!c.contains(&"sublimacion_engarces".to_string()), "{c:?}");
}

#[test]
fn patron_de_engarces() {
    let e = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert!(engarces_cumplen(&e(&["A", "A", "V"]), "AAV"));
    assert!(engarces_cumplen(&e(&["R", "A", "A", "V"]), "AAV"));
    assert!(engarces_cumplen(&e(&["B", "A", "V", "R"]), "AAV"), "el blanco vale por cualquiera");
    assert!(!engarces_cumplen(&e(&["A", "V", "A", "R"]), "AAV"), "tienen que ir seguidos y en orden");
    assert!(!engarces_cumplen(&e(&["A", "A"]), "AAV"));
    assert!(engarces_cumplen(&e(&[]), ""));
}

#[test]
fn resistencia_en_porcentaje() {
    assert_eq!(resistencia_pct(0), 0);
    assert_eq!(resistencia_pct(100), 20);
    assert_eq!(resistencia_pct(1000), 89);
    assert_eq!(resistencia_pct(2000), 90);
    assert_eq!(resistencia_pct(-100), -25);
}

#[test]
fn efectos_de_texto_de_wakfuli() {
    let e = efecto_desde_texto(" 1 PA").expect("PA");
    assert_eq!((e.stat.as_str(), e.valor), ("pa", 1));
    let e = efecto_desde_texto("350 Dominio en 2 elementos").expect("dominio");
    assert_eq!((e.stat.as_str(), e.valor, e.elementos), ("dom_elem_aleatorio", 350, Some(2)));
    let e = efecto_desde_texto(" 1% de golpe crítico").expect("crítico");
    assert_eq!((e.stat.as_str(), e.valor), ("golpe_critico", 1));
    let e = efecto_desde_texto(" 914 PdV").expect("pv");
    assert_eq!((e.stat.as_str(), e.valor), ("pv", 914));
    let e = efecto_desde_texto("-3 PW").expect("pw");
    assert_eq!((e.stat.as_str(), e.valor), ("pw", -3));
    let e = efecto_desde_texto(" 45 Resistencia elemental").expect("res");
    assert_eq!(e.stat, "res_elemental");
    assert!(efecto_desde_texto("Algo raro").is_none());
}

#[test]
fn sin_catalogo_usa_el_texto() {
    let p = Pieza {
        ranura: "HEAD".into(),
        nombre: "Anteojos".into(),
        efectos: vec![" 1 PA".into(), " 625 PdV".into(), "350 Dominio en 2 elementos".into(), " 1% de golpe crítico".into()],
        elementos: vec!["tierra".into(), "aire".into()],
        ..Default::default()
    };
    let b = Build { nivel: Some(200), piezas: vec![p], ..Default::default() };
    let t = calcular_con(&b, None);
    assert_eq!(t.valor("pa"), 7);
    assert_eq!(t.valor("pv"), 50 + 2000 + 625);
    assert_eq!(t.valor("dom_tierra"), 350);
    assert_eq!(t.valor("dom_aire"), 350);
    assert_eq!(t.valor("dom_fuego"), 0);
    assert_eq!(t.valor("golpe_critico"), 4);
}

fn totales(valores: &[(&str, i64)]) -> Totales {
    Totales {
        stats: valores.iter().map(|(k, v)| TotalStat { clave: k.to_string(), total: *v, ..Default::default() }).collect(),
        ..Default::default()
    }
}

#[test]
fn danio_a_mano() {
    let t = totales(&[
        ("dom_fuego", 500),
        ("dom_mele", 200),
        ("dom_critico", 100),
        ("dom_espalda", 100),
        ("golpe_critico", 30),
        ("danios_infligidos", 10),
    ]);
    let h = Hechizo { base: 100.0, elemento: "fuego".into(), alcance: Alcance::Mele, resistencia_objetivo: 20.0, ..Default::default() };
    let d = danio(&Build::default(), &t, &h);
    // 100 × (1 + 700/100) × 1 × 1,10 × 0,80 = 704
    assert_eq!(d.dominio, 700);
    assert_eq!(d.normal, 704.0);
    // 125 × (1 + 800/100) × 1,10 × 0,80 = 990
    assert_eq!(d.dominio_critico, 800);
    assert_eq!(d.critico, 990.0);
    // 704 × 0,7 + 990 × 0,3 = 789,8
    assert!((d.medio - 789.8).abs() < 1e-9, "{}", d.medio);
    assert_eq!(d.pasos.len(), 4);

    // por la espalda: + 100 de dominio y × 1,25
    let d = danio(&Build::default(), &t, &Hechizo { espalda: true, ..h.clone() });
    // 100 × 9 × 1,25 × 1,1 × 0,8 = 990; crítico 125 × 10 × 1,25 × 0,88 = 1375
    assert_eq!((d.normal, d.critico), (990.0, 1375.0));

    // distancia sin dominio distancia, base crítica dada y daños infligidos muy negativos (se quedan en −50)
    let d = danio(
        &Build::default(),
        &t,
        &Hechizo { alcance: Alcance::Distancia, base_critico: Some(150.0), danios_extra: -200.0, resistencia_objetivo: 0.0, ..h },
    );
    assert_eq!(d.danios_infligidos, -50.0);
    // 100 × 6 × 0,5 = 300; 150 × 7 × 0,5 = 525
    assert_eq!((d.normal, d.critico), (300.0, 525.0));
}

#[test]
fn danio_elige_el_elemento_con_mas_dominio() {
    let t = totales(&[("dom_fuego", 100), ("dom_agua", 300)]);
    let d = danio(&Build::default(), &t, &Hechizo { base: 10.0, ..Default::default() });
    assert_eq!(d.dominio, 300);
    // con el elemento de la build manda ese
    let b = Build { editor: Some(EditorBuild { elemento: Some("fuego".into()), ..Default::default() }), ..Default::default() };
    assert_eq!(danio(&b, &t, &Hechizo { base: 10.0, ..Default::default() }).dominio, 100);
}
