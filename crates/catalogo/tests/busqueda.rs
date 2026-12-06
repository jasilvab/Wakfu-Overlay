//! Pruebas de carga y búsqueda: con un catálogo pequeño escrito a mano y, si está descargado,
//! con el catálogo real de `data/catalogo/`.

use std::path::PathBuf;

use wakfu_catalogo::{nivel_max_runa, normalizar, valor_stat, Catalogo};
use wakfu_modelo::catalogo::{Filtro, MinimoStat, Orden};

const PEQUENO: &str = r#"{
  "version": "1.0", "generado": "2026-11-12",
  "rarezas": {"0": "COMMON", "2": "RARE", "3": "MYTHIC", "4": "LEGENDARY", "5": "RELIC"},
  "ranuras": [{"k": "HEAD", "es": "Casco"}, {"k": "LEGS", "es": "Botas"}, {"k": "LEFT_HAND", "es": "Anillo izq."}, {"k": "RIGHT_HAND", "es": "Anillo der."}, {"k": "FIRST_WEAPON", "es": "Arma"}],
  "tipos": {
    "119": {"es": "Botas", "ranuras": ["LEGS"]},
    "103": {"es": "Anillo", "ranuras": ["LEFT_HAND", "RIGHT_HAND"]},
    "101": {"es": "Hacha (Dos manos)", "ranuras": ["FIRST_WEAPON"], "dosManos": true}
  },
  "stats": {"pv": {"es": "PdV", "pct": false}, "dom_fuego": {"es": "Dominio de fuego", "pct": false}},
  "items": [
    {"id": 1, "n": "Botas de mimut", "lvl": 104, "r": 2, "t": 119, "g": 11, "set": 9, "fx": [["pv", 81], ["dom_elem_aleatorio", 23, 1]], "eng": 4},
    {"id": 2, "n": "Botas de mimut", "lvl": 107, "r": 3, "t": 119, "g": 11, "fx": [["pv", 100], ["dom_elem_aleatorio", 32, 1]], "eng": 4},
    {"id": 3, "n": "Sandalias Ígneas", "lvl": 50, "r": 2, "t": 119, "fx": [["dom_fuego", 30], ["pv", 40]]},
    {"id": 4, "n": "Anillo Ígneo", "lvl": 52, "r": 4, "t": 103, "fx": [["dom_elemental", 20]]},
    {"id": 5, "n": "Hacha Prohibida", "lvl": 200, "r": 5, "t": 101, "fx": [["pv", 500]], "x": true}
  ],
  "runas": [{"id": 27097, "n": "Dominio de melé", "stat": "dom_mele", "color": "R", "valores": [1,3,4,6,7,10,15,19,24,30,33], "doble": ["HEAD", "BACK"]}],
  "sublimaciones": [{"id": 31650, "n": "Congelación III", "r": 4, "engarces": "AAV", "estado": 8519, "nivel": 3, "txt": "Congelación (nivel 3)"}],
  "conjuntos": {"9": {"n": "Botas de mimut", "items": [1]}},
  "nivelesRuna": [0, 36, 51, 66, 81, 96, 126, 141, 171, 186, 216]
}"#;

fn pequeno() -> Catalogo {
    Catalogo::desde_str(PEQUENO).expect("catálogo de prueba")
}

#[test]
fn normaliza_tildes_y_mayusculas() {
    assert_eq!(normalizar("  Sandalias   ÍGNEAS "), "sandalias igneas");
    assert_eq!(normalizar("Zurcarák"), "zurcarak");
}

#[test]
fn carga_y_busca_por_id_y_nombre() {
    let c = pequeno();
    assert_eq!(c.version(), "1.0");
    assert_eq!(c.objeto(3).map(|o| o.nombre.as_str()), Some("Sandalias Ígneas"));
    assert_eq!(c.objeto(3).map(|o| o.rareza.as_str()), Some("RARE"));
    assert_eq!(c.por_nombre("botas DE MIMUT").len(), 2);
    assert!(c.por_nombre("botas").is_empty(), "por_nombre es exacto");
    assert_eq!(c.buscar_pieza("Botas de mimut", Some(107), "MYTHIC").map(|o| o.id), Some(2));
    assert_eq!(c.buscar_pieza("Botas de mimut", Some(107), "RARE").map(|o| o.id), Some(1), "la rareza manda");
    assert_eq!(c.buscar_pieza("Botas de mimut", Some(100), "MYTHICAL").map(|o| o.id), Some(2), "rareza de Wakfuli");
    assert!(c.dos_manos(c.objeto(5).expect("hacha")));
    assert_eq!(c.sublimacion_por_nombre("congelacion iii").map(|s| s.id), Some(31650));
    assert_eq!(c.conjunto(9).map(|s| s.objetos.clone()), Some(vec![1]));
    let e = c.estado();
    assert!(e.hay);
    assert_eq!((e.objetos, e.runas, e.sublimaciones), (5, 1, 1));
}

#[test]
fn busca_texto_sin_tildes() {
    let c = pequeno();
    let r = c.buscar(&Filtro { texto: "igne".into(), ..Default::default() });
    assert_eq!(r.iter().map(|o| o.id).collect::<Vec<_>>(), vec![3, 4]);
    // todas las palabras deben estar
    let r = c.buscar(&Filtro { texto: "botas mimut".into(), ..Default::default() });
    assert_eq!(r.len(), 2);
    assert_eq!(r[0].tipo_nombre, "Botas");
    assert_eq!(r[0].ranuras, vec!["LEGS"]);
}

#[test]
fn filtra_por_ranura_nivel_y_rareza() {
    let c = pequeno();
    let r = c.buscar(&Filtro { ranura: Some("RIGHT_HAND".into()), ..Default::default() });
    assert_eq!(r.iter().map(|o| o.id).collect::<Vec<_>>(), vec![4]);
    let r = c.buscar(&Filtro { ranura: Some("LEGS".into()), nivel_min: Some(100), nivel_max: Some(105), ..Default::default() });
    assert_eq!(r.iter().map(|o| o.id).collect::<Vec<_>>(), vec![1]);
    let r = c.buscar(&Filtro { rarezas: vec!["MYTHIC".into(), "LEGENDARY".into()], ..Default::default() });
    assert_eq!(r.iter().map(|o| o.id).collect::<Vec<_>>(), vec![4, 2]);
}

#[test]
fn ocultos_solo_si_se_piden() {
    let c = pequeno();
    assert!(c.buscar(&Filtro { texto: "hacha".into(), ..Default::default() }).is_empty());
    assert_eq!(c.buscar(&Filtro { texto: "hacha".into(), incluir_ocultos: true, ..Default::default() }).len(), 1);
}

#[test]
fn con_stat_amplio_y_estricto() {
    let c = pequeno();
    // amplio: dominio de fuego propio, elemental o en N elementos
    let r = c.buscar(&Filtro { con_stat: vec!["dom_fuego".into()], ..Default::default() });
    assert_eq!(r.iter().map(|o| o.id).collect::<Vec<_>>(), vec![3, 4, 1, 2]);
    let r = c.buscar(&Filtro { con_stat: vec!["dom_fuego".into()], estricto: true, ..Default::default() });
    assert_eq!(r.iter().map(|o| o.id).collect::<Vec<_>>(), vec![3]);
    assert_eq!(valor_stat(c.objeto(2).expect("botas"), "dom_fuego"), 32);
}

#[test]
fn ordena_por_stat_y_limite() {
    let c = pequeno();
    let r = c.buscar(&Filtro { orden: Orden::Stat("pv".into()), descendente: true, limite: Some(2), ..Default::default() });
    assert_eq!(r.iter().map(|o| (o.id, o.valor_orden)).collect::<Vec<_>>(), vec![(2, Some(100)), (1, Some(81))]);
    let r = c.buscar(&Filtro { orden: Orden::Nombre, ..Default::default() });
    assert_eq!(r.first().map(|o| o.id), Some(4));
}

#[test]
fn varias_categorias_a_la_vez() {
    let c = pequeno();
    let ids = |f: &Filtro| c.buscar(f).iter().map(|o| o.id).collect::<Vec<_>>();
    let mut f = Filtro { tipos: vec![119, 103], orden: Orden::Nombre, ..Default::default() };
    assert_eq!(ids(&f), vec![4, 1, 2, 3], "botas y anillos, sin el hacha");
    f.tipos = vec![103];
    assert_eq!(ids(&f), vec![4]);
    // `tipo` y `tipos` se suman (los dos tienen que cumplirse)
    f.tipo = Some(119);
    assert!(ids(&f).is_empty());
}

#[test]
fn minimos_de_caracteristicas() {
    let c = pequeno();
    let ids = |f: &Filtro| c.buscar(f).iter().map(|o| o.id).collect::<Vec<_>>();
    let min = |stat: &str, min: i32| MinimoStat { stat: stat.into(), min };
    // PdV ≥ 81: las dos botas de mimut (81 y 100); no las sandalias (40)
    let f = Filtro { minimos: vec![min("pv", 81)], ..Default::default() };
    assert_eq!(ids(&f), vec![1, 2]);
    // dominio de fuego ≥ 25: cuenta el elemental y el «en N elementos» (23, 32, 30, 20)
    let mut f = Filtro { minimos: vec![min("dom_fuego", 25)], ..Default::default() };
    assert_eq!(ids(&f), vec![3, 2]);
    // estricto: solo el dominio de fuego propio
    f.estricto = true;
    assert_eq!(ids(&f), vec![3]);
    // varios mínimos a la vez
    let f = Filtro { minimos: vec![min("pv", 50), min("dom_fuego", 25)], ..Default::default() };
    assert_eq!(ids(&f), vec![2]);
}

#[test]
fn nivel_maximo_de_runa() {
    let n = [0, 36, 51, 66, 81, 96, 126, 141, 171, 186, 216];
    assert_eq!(nivel_max_runa(&n, 1), 1);
    assert_eq!(nivel_max_runa(&n, 50), 2);
    assert_eq!(nivel_max_runa(&n, 51), 3);
    assert_eq!(nivel_max_runa(&n, 215), 10);
    assert_eq!(nivel_max_runa(&n, 245), 11);
    assert_eq!(pequeno().nivel_max_runa(104), 6);
}

#[test]
fn sin_catalogo_da_error_claro() {
    let e = Catalogo::cargar(&PathBuf::from("/no/existe")).expect_err("no hay catálogo");
    assert!(e.to_string().contains("wakfu-tools descargar"));
}

/// Con el catálogo real (si está descargado en data/catalogo/).
#[test]
fn catalogo_real() {
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let Ok(c) = Catalogo::cargar(&data) else {
        eprintln!("sin catálogo real descargado: me salto esta prueba");
        return;
    };
    assert!(c.objetos().len() > 5000);
    assert_eq!(c.runas().len(), 17);

    // «mimut»
    let r = c.buscar(&Filtro { texto: "mimut".into(), ..Default::default() });
    assert!(r.iter().any(|o| o.nombre == "Botas de mimut"), "{r:?}");
    let botas = c.objeto(15948).expect("Botas de mimut");
    assert_eq!(botas.nivel, 104);
    assert!(botas.efectos.iter().any(|e| e.stat == "pv" && e.valor == 81));

    // botas de nivel 50
    let r = c.buscar(&Filtro { ranura: Some("LEGS".into()), nivel_min: Some(50), nivel_max: Some(50), ..Default::default() });
    assert!(!r.is_empty());
    assert!(r.iter().all(|o| o.nivel == 50 && o.ranuras == vec!["LEGS".to_string()]));

    // dominio de fuego propio, ordenado por su valor
    let r = c.buscar(&Filtro {
        con_stat: vec!["dom_fuego".into()],
        estricto: true,
        orden: Orden::Stat("dom_fuego".into()),
        descendente: true,
        ..Default::default()
    });
    assert!(!r.is_empty());
    assert!(r.windows(2).all(|w| w[0].valor_orden >= w[1].valor_orden));

    // runa de melé: tabla del juego
    let mele = c.runas().iter().find(|r| r.stat == "dom_mele").expect("runa de melé");
    assert_eq!(mele.valores, vec![1, 3, 4, 6, 7, 10, 15, 19, 24, 30, 33]);
    let vida = c.runas().iter().find(|r| r.stat == "pv").expect("runa de vida");
    assert_eq!(vida.valores, vec![4, 8, 12, 16, 20, 28, 40, 52, 64, 80, 88]);
}

#[test]
fn ampliar_limite_conserva_el_prefijo_y_el_desempate_por_id() {
    let c = pequeno();
    let mut filtro = Filtro { orden: Orden::Nombre, descendente: true, limite: Some(3), ..Default::default() };
    let ids = |f: &Filtro| c.buscar(f).iter().map(|o| o.id).collect::<Vec<_>>();

    assert_eq!(ids(&filtro), vec![3, 1, 2]);
    filtro.limite = Some(5);
    assert_eq!(ids(&filtro), vec![3, 1, 2, 4]);
}

#[test]
fn combina_ranura_categorias_presencia_y_minimos() {
    let c = pequeno();
    let mut filtro = Filtro {
        ranura: Some("LEGS".into()),
        tipos: vec![103, 119, 119],
        con_stat: vec!["dom_fuego".into()],
        minimos: vec![MinimoStat { stat: "pv".into(), min: 81 }],
        ..Default::default()
    };
    let ids = |f: &Filtro| c.buscar(f).iter().map(|o| o.id).collect::<Vec<_>>();

    assert_eq!(ids(&filtro), vec![1, 2]);
    filtro.estricto = true;
    assert!(ids(&filtro).is_empty());
}
