//! Pruebas del importador de Wakfuli sin red: con una respuesta reducida (la misma de
//! la versión Python anterior) y con una build pública real guardada en `fixtures/build_real.json`
//! («kana v2», d7d273b2-86d2-44d8-a00b-ba93d48407a4, bajada una vez para estas pruebas).

use std::path::PathBuf;

use serde_json::{json, Value};
use wakfu_catalogo::Catalogo;
use wakfu_wakfuli::{clase, completar_con_catalogo, normalizar, rareza, uuid_de};

fn reducida() -> Value {
    json!({"data": {
        "uuid": "d7d273b2-86d2-44d8-a00b-ba93d48407a4", "name": "kana v2", "characterClass": "enutrof", "level": 245,
        "version": "1.93.1.5367.336", "user": {"username": "alguien"},
        "equipments": [
            {"id": 0, "data": {"id": "HEAD"}, "itemId": 1, "item": {
                "name": "Sombrero burlón", "level": 200, "rarity": "LEGENDARY",
                "encyclopedia_link": "https://www.wakfu.com/es/mmorpg/enciclopedia/armaduras/26323",
                "acquisition_method": ["dominant_monsters", "boss"],
                "acquisition_data": {"monsters": {
                    "boss": [{"idMob": 5650, "name": "Protozortiempo"}, {"idMob": 5650, "name": "Protozortiempo"}],
                    "dominant_monsters": [{"idMob": 5651, "name": "Máquinas de Nox dominantes"}]}},
                "effects": [
                    {"type": "AP", "value": 1, "format": " 1 PA"},
                    {"type": "HP", "value": 625, "format": " 625 PdV"},
                    {"type": "DMG_IN_PERCENT", "value": 350, "format": "350 Dominio en 2 elementos"}
                ]}},
            {"id": 1, "data": {"id": "NECK"}, "itemId": null, "item": null},
            {"id": 2, "data": {"id": "CHEST"}, "itemId": 2, "item": {
                "name": "Coraza", "level": 200, "rarity": "MYTHICAL",
                "acquisition_method": ["boss", "fragments"],
                "acquisition_data": {"fragments": [{"name": "Fragmento de coraza", "quantity": 100}]},
                "effects": [{"type": "HP", "value": 500, "format": " 500 PdV"}]}}
        ],
        "sublimations": [
            {"id": 0, "sublimationData": {"name": "Congelación III", "rarity": "LEGENDARY",
                "effects": [{"type": null, "value": 8519, "format": "8519 {[99>3]?:}"}]}},
            {"id": 1, "sublimationData": null}
        ]
    }})
}

fn real() -> Value {
    let ruta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/build_real.json");
    serde_json::from_str(&std::fs::read_to_string(ruta).expect("fixture")).expect("json")
}

#[test]
fn uuid_de_cualquier_enlace() {
    assert_eq!(
        uuid_de("https://wakfuli.com/es/builder/D7D273B2-86d2-44d8-a00b-ba93d48407a4/items").expect("uuid"),
        "d7d273b2-86d2-44d8-a00b-ba93d48407a4"
    );
    assert_eq!(uuid_de("d7d273b2-86d2-44d8-a00b-ba93d48407a4").expect("uuid"), "d7d273b2-86d2-44d8-a00b-ba93d48407a4");
    assert!(uuid_de("https://wakfuli.com/builder/public").is_err());
    assert!(uuid_de("").is_err());
    let e = uuid_de("https://wakfuli.com/").expect_err("sin id").to_string();
    assert!(e.contains("wakfuli.com/builder/"), "{e}");
}

#[test]
fn clases_y_rarezas() {
    assert_eq!(clase("enutrof"), "Anutrof");
    assert_eq!(clase("ECAFLIP"), "Zurcarák");
    assert_eq!(clase("nueva"), "Nueva");
    assert_eq!(rareza("MYTHICAL"), "MYTHIC");
    assert_eq!(rareza("MEMORY"), "SOUVENIR");
    assert_eq!(rareza("EPIC"), "EPIC");
}

#[test]
fn normaliza_como_el_importador_antiguo() {
    let b = normalizar(&reducida(), None).expect("build");
    assert_eq!(b.clase, "Anutrof");
    assert_eq!(b.nivel, Some(245));
    assert_eq!(b.origen.as_deref(), Some("wakfuli"));
    assert_eq!(b.autor.as_deref(), Some("alguien"));
    assert_eq!(b.version.as_deref(), Some("1.93.1.5367.336"));
    assert_eq!(b.url, "https://wakfuli.com/builder/d7d273b2-86d2-44d8-a00b-ba93d48407a4");
    assert_eq!(b.piezas.iter().map(|p| p.ranura_nombre.as_str()).collect::<Vec<_>>(), vec!["Casco", "Coraza"]);
    assert_eq!(b.piezas[1].rareza, "MYTHIC");
    assert_eq!(b.piezas[0].efectos, vec!["1 PA", "625 PdV", "350 Dominio en 2 elementos"]);
    assert_eq!(
        b.piezas[0].obtencion,
        Some(
            json!({"how": ["dominant_monsters", "boss"], "frag": [], "mobs": {"boss": ["Protozortiempo"], "dominant_monsters": ["Máquinas de Nox dominantes"]}})
        )
    );
    assert_eq!(b.piezas[1].obtencion.as_ref().map(|o| o["frag"].clone()), Some(json!([{"name": "Fragmento de coraza", "qty": 100}])));
    assert_eq!(b.sublimaciones.len(), 1);
    assert_eq!(b.sublimaciones[0].nombre, "Congelación III");
    assert_eq!(b.sublimaciones[0].obtencion, Some(json!({"how": [], "mobs": {}, "frag": []})));
    let totales: Vec<(&str, f64)> = b.totales_wakfuli.iter().map(|t| (t.nombre.as_str(), t.valor)).collect();
    assert_eq!(totales, vec![("PdV", 1125.0), ("Dominio en 2 elementos", 350.0), ("PA", 1.0)]);
}

#[test]
fn acepta_el_formato_de_la_app_antigua() {
    let v = json!({"source": "wakfuli", "name": "X", "cls": "Ocra", "level": 100,
        "items": [{"slot": "LEGS", "name": "Botas de mimut", "level": 104, "rarity": "MYTHICAL", "have": true}]});
    let b = normalizar(&v, None).expect("build");
    assert_eq!(b.clase, "Ocra");
    assert_eq!(b.piezas[0].rareza, "MYTHIC");
    assert!(b.piezas[0].tengo);
}

#[test]
fn formato_desconocido() {
    assert!(normalizar(&json!({"hola": 1}), None).is_err());
}

#[test]
fn build_real() {
    let b = normalizar(&real(), Some("https://wakfuli.com/builder/d7d273b2-86d2-44d8-a00b-ba93d48407a4")).expect("build");
    assert_eq!(b.nombre, "kana v2");
    assert_eq!(b.clase, "Anutrof");
    assert_eq!(b.nivel, Some(245));
    assert_eq!(b.autor.as_deref(), Some("Kanails"));
    // 13 equipos con objeto; el arma de dos manos repetida en la segunda mano se guarda una vez
    assert_eq!(b.piezas.len(), 12);
    assert_eq!(b.piezas.iter().filter(|p| p.nombre == "Hoja de Toross").count(), 1);
    let casco = &b.piezas[0];
    assert_eq!(
        (casco.ranura.as_str(), casco.nombre.as_str(), casco.id, casco.gfx),
        ("HEAD", "Anteojos de Richard", Some(32107), Some(13432107))
    );
    assert_eq!(casco.rareza, "EPIC");
    // 350 Dominio en 2 elementos → los dos primeros de masteriesSlots
    assert_eq!(casco.elementos, vec!["fuego", "agua"]);
    let anillo = b.piezas.iter().find(|p| p.ranura == "LEFT_HAND").expect("anillo");
    assert_eq!(anillo.rareza, "SOUVENIR", "MEMORY de Wakfuli");
    // sublimaciones (incluidas la épica y la de reliquia)
    assert_eq!(b.sublimaciones.len(), 12);
    assert!(b.sublimaciones.iter().any(|s| s.nombre == "Media vuelta II" && s.rareza == "MYTHIC"));
    // aptitudes de subAptitudes
    let ed = b.editor.as_ref().expect("editor");
    assert_eq!(ed.aptitudes.get("intelecto.pct_pv"), Some(&52));
    assert_eq!(ed.aptitudes.get("fuerza.dom_mele"), Some(&40));
    assert_eq!(ed.aptitudes.get("mayor.pa"), Some(&1));
    assert_eq!(ed.aptitudes.iter().filter(|(k, _)| k.starts_with("mayor.")).count(), 5);
    assert_eq!(ed.elemento.as_deref(), Some("fuego"));
    // el resultado se puede serializar y volver a leer como Build
    let texto = serde_json::to_string(&b).expect("serializar");
    let otra: wakfu_modelo::builds::Build = serde_json::from_str(&texto).expect("leer");
    assert_eq!(otra, b);
}

#[test]
fn completa_ids_con_el_catalogo() {
    let mut b = normalizar(&reducida(), None).expect("build");
    for p in &mut b.piezas {
        p.id = None;
    }
    let cat = Catalogo::desde_str(
        r#"{"version": "x", "tipos": {"134": {"es": "Casco", "ranuras": ["HEAD"]}},
            "items": [{"id": 26323, "n": "Sombrero burlón", "lvl": 200, "r": 4, "t": 134, "g": 13426323, "fx": []},
                      {"id": 26324, "n": "Sombrero burlón", "lvl": 200, "r": 7, "t": 134, "g": 1, "fx": []}],
            "sublimaciones": [{"id": 31650, "n": "Congelación III", "r": 4, "engarces": "AAV", "estado": 8519, "nivel": 3, "txt": ""}]}"#,
    )
    .expect("catálogo");
    completar_con_catalogo(&mut b, Some(&cat));
    assert_eq!((b.piezas[0].id, b.piezas[0].gfx), (Some(26323), Some(13426323)));
    assert_eq!(b.piezas[1].id, None, "la coraza no está en el catálogo");
    assert_eq!(b.sublimaciones[0].id, Some(31650));
    // sin catálogo no cambia nada
    let antes = b.clone();
    completar_con_catalogo(&mut b, None);
    assert_eq!(b, antes);
}
