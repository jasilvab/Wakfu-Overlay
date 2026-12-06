//! Modo demostración para probar la app en un navegador sin el back: `index.html?demo=1`
//! (y `&assets=http://localhost:PUERTO/` para las imágenes y fuentes servidas aparte).
//!
//! Son datos de ejemplo realistas, construidos con los tipos de `wakfu_modelo` (inspirados en los de
//! la versión anterior). Nunca se activa dentro de la app de escritorio.

use std::collections::BTreeMap;

use leptos::prelude::*;
use serde_json::json;
use wakfu_modelo::almacen::*;
use wakfu_modelo::botin::{Aviso, AvisoBuild, TipoAviso};
use wakfu_modelo::builds::{Build, Pieza, Sublimacion};
use wakfu_modelo::combate::{FightView, Foe, Row, View};

use super::datos::Datos;
use crate::comun::{hoy, mover_mes, parametro, semana_iso, sumar_dias};

/// ¿Modo demostración? (`?demo=1` y sin back)
pub fn activo() -> bool {
    !crate::api::hay_back() && parametro("demo").as_deref() == Some("1")
}

/// Con `&assets=URL` en el navegador, declara también las fuentes servidas desde ahí (en la app de
/// escritorio salen de `wo://localhost/fonts/`, declaradas en `estilos/base.css`).
pub fn fuentes_de_prueba() {
    if crate::api::hay_back() {
        return;
    }
    let Some(base) = parametro("assets").filter(|b| !b.is_empty()) else { return };
    let base = if base.ends_with('/') { base } else { format!("{base}/") };
    let mut css = String::new();
    for w in [500, 600, 700] {
        css.push_str(&format!("@font-face{{font-family:\"Fredoka\";font-weight:{w};src:url(\"{base}fonts/Fredoka-{w}.ttf\")}}"));
    }
    for w in [400, 600, 700, 800] {
        css.push_str(&format!("@font-face{{font-family:\"Nunito Sans\";font-weight:{w};src:url(\"{base}fonts/NunitoSans-{w}.woff2\")}}"));
    }
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if let (Ok(estilo), Some(cabeza)) = (doc.create_element("style"), doc.head()) {
            estilo.set_text_content(Some(&css));
            let _ = cabeza.append_child(&estilo);
        }
    }
}

fn pj(id: &str, nombre: &str, clase: &str, nivel: u32, rol: &str, cuenta: u32, orden: f64) -> Personaje {
    Personaje { id: id.into(), nombre: nombre.into(), clase: clase.into(), nivel, rol: rol.into(), cuenta, notas: String::new(), orden }
}

fn mazmorra(id: &str, nombre: &str, fr: &str, nivel: Option<u32>, tipo: &str, jefes: &[&str], coinc: &[&str], orden: f64) -> Mazmorra {
    Mazmorra {
        id: id.into(),
        nombre: nombre.into(),
        nombre_fr: Some(fr.into()),
        origen_nombre: Some("llave".into()),
        nivel,
        tipo: tipo.into(),
        zona: String::new(),
        estelas: nivel.is_some_and(|n| n >= 100),
        jefes: jefes.iter().map(|s| s.to_string()).collect(),
        coincidencias: coinc.iter().map(|s| s.to_string()).collect(),
        catalogo: true,
        notas: String::new(),
        orden,
        jefe_antiguo: None,
    }
}

fn mision(tipo: TipoMision, franja: Option<u32>, lagrimas: Option<u32>, mision_id: Option<&str>, pjs: Option<&[&str]>) -> MisionPasada {
    MisionPasada {
        tipo,
        franja,
        lagrimas,
        mision_id: mision_id.map(Into::into),
        personajes: pjs.map(|l| l.iter().map(|s| s.to_string()).collect()),
    }
}

#[allow(clippy::too_many_arguments)]
fn pasada(
    id: &str,
    fecha: String,
    maz: Option<&str>,
    pjs: &[&str],
    misiones: Vec<MisionPasada>,
    modo: &str,
    estasis: Option<u32>,
    notas: &str,
) -> Pasada {
    Pasada {
        id: id.into(),
        fecha,
        mazmorra_id: maz.map(Into::into),
        personajes: pjs.iter().map(|s| s.to_string()).collect(),
        amigos: Vec::new(),
        equipo_id: None,
        misiones,
        modo: modo.into(),
        estasis,
        estelas: 0,
        resultado: "victoria".into(),
        notas: notas.into(),
    }
}

fn pieza(ranura: &str, nombre_ranura: &str, nombre: &str, nivel: u32, rareza: &str, tengo: bool, mobs: serde_json::Value) -> Pieza {
    Pieza {
        ranura: ranura.into(),
        ranura_nombre: nombre_ranura.into(),
        nombre: nombre.into(),
        nivel: Some(nivel),
        rareza: rareza.into(),
        tengo,
        obtencion: Some(json!({ "how": ["boss"], "mobs": mobs, "frag": [] })),
        ..Default::default()
    }
}

fn fila(nombre: &str, clase: &str, valor: i64, turnos: u32, hechizos: &[(&str, i64, &str, u32, u32)]) -> FilaMedidor {
    FilaMedidor {
        nombre: nombre.into(),
        clase: clase.into(),
        valor,
        turnos,
        hechizos: hechizos.iter().map(|&(n, v, e, g, c)| HechizoMedidor(n.into(), v, e.into(), g, c)).collect(),
    }
}

fn combate(n: u32, id: &str, hora: &str, dur: &str, enemigos: &str, grupo: &str, pestanas: PestanasCombate) -> CombateGuardado {
    CombateGuardado {
        id: format!("f{id}"),
        combate_id: id.into(),
        numero: n,
        fecha: "11 nov".into(),
        hora: hora.into(),
        duracion: dur.into(),
        enemigos: enemigos.into(),
        grupo: grupo.into(),
        pestanas,
    }
}

/// Rellena todas las colecciones con los datos de ejemplo.
pub fn cargar(d: &Datos) {
    let h = hoy();
    let mes = &h[..7];
    let dia = |n: i64| sumar_dias(&h, -n);

    d.personajes.set(vec![
        pj("c-logolidas", "Logolidas", "Ocra", 131, "DPS distancia", 1, 1.0),
        pj("c-slumrike-tyma", "Slumrike-Tyma", "Tymador", 120, "DPS melé", 1, 2.0),
        pj("c-whereiswally", "Whereiswally", "Sram", 118, "DPS melé", 1, 3.0),
        pj("c-slumtank", "Slumtank", "Feca", 108, "Tanque", 2, 4.0),
        pj("c-silvass", "Silvass", "Aniripsa", 111, "Curas", 2, 5.0),
        Personaje { notas: "Sube a 120 para la Torre".into(), ..pj("c-slumaddict", "Slumaddict", "Zurcarák", 111, "Apoyo", 2, 6.0) },
    ]);

    d.equipos.set(vec![
        Equipo {
            id: "g-cuenta1".into(),
            nombre: "Cuenta 1".into(),
            miembros: vec!["c-logolidas".into(), "c-slumrike-tyma".into(), "c-whereiswally".into()],
            notas: String::new(),
            orden: 1.0,
        },
        Equipo {
            id: "g-cuenta2".into(),
            nombre: "Cuenta 2".into(),
            miembros: vec!["c-slumtank".into(), "c-silvass".into(), "c-slumaddict".into()],
            notas: String::new(),
            orden: 2.0,
        },
        Equipo {
            id: "g-ambas".into(),
            nombre: "Las 2 cuentas".into(),
            miembros: ["c-logolidas", "c-slumrike-tyma", "c-whereiswally", "c-slumtank", "c-silvass", "c-slumaddict"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            notas: "Para las mazmorras de estasis alta".into(),
            orden: 3.0,
        },
    ]);

    d.amigos.set(vec![
        Amigo {
            id: "fr-popeye".into(),
            nombre: "Popeye".into(),
            clase: None,
            nivel: Some(52),
            notas: "Visto en tus logs".into(),
            orden: 1.0,
        },
        Amigo {
            id: "fr-gomezs".into(),
            nombre: "Gomezs".into(),
            clase: Some("Yopuka".into()),
            nivel: Some(124),
            notas: String::new(),
            orden: 2.0,
        },
        Amigo {
            id: "fr-franklinbello".into(),
            nombre: "Franklinbello".into(),
            clase: Some("Pandawa".into()),
            nivel: Some(124),
            notas: String::new(),
            orden: 3.0,
        },
    ]);

    d.mazmorras.set(vec![
        mazmorra("d-eskualo-real", "Mazmorra Eskualo", "La Skouale Sèche", Some(51), "mazmorra", &["Eskualo Real"], &["eskualo"], 15.0),
        mazmorra("d-trool", "Academia Trool", "Académie Trool", Some(81), "mazmorra", &[], &["trool"], 32.0),
        mazmorra("d-bilby", "Bilbiza", "Bilbyza", Some(96), "mazmorra", &["Reina Bilby"], &["bilby"], 36.0),
        mazmorra("d-mansot", "Mansión de Mansot", "Manoir des Mansots", Some(111), "mazmorra", &["Mansot Real"], &["mansot"], 44.0),
        mazmorra("d-embajadora", "Ala de la Embajadora", "Aile de l'Ambassadrice", Some(111), "mazmorra", &[], &[], 45.0),
        mazmorra("d-torre-xelor", "Torre de Xelor", "Tour de Xélor", Some(126), "torre", &["Xelor el Sombrío"], &["xelor"], 50.0),
        mazmorra("d-kanniboul", "Pueblo Kanniboul", "Village Kanniboul", Some(126), "mazmorra", &["Kanniboul Ebil"], &["kanniboul"], 51.0),
        mazmorra("d-tofu", "Tofulera Real", "Tofulailler Royal", Some(21), "mazmorra", &["Tofu Real"], &["tofu"], 5.0),
        mazmorra("d-bovis", "Antro de Bovis", "Antre de Bovis", None, "mision", &[], &[], 112.0),
        mazmorra("d-navidad", "Taller de Papá Nowel", "Atelier du Père Fwetar", Some(110), "evento", &[], &[], 118.0),
    ]);

    d.misiones.set(vec![
        Mision {
            id: "q-almanax".into(),
            nombre: "Ofrenda del Almanax".into(),
            frecuencia: "diaria".into(),
            notas: "Templo de Astrub".into(),
            hecha: BTreeMap::new(),
            orden: 1.0,
        },
        Mision {
            id: "q-kolosso".into(),
            nombre: "Kolossium 3 victorias".into(),
            frecuencia: "semanal".into(),
            notas: String::new(),
            hecha: BTreeMap::new(),
            orden: 2.0,
        },
        Mision {
            id: "q-naciones".into(),
            nombre: "Quête des Nations, cap. 3".into(),
            frecuencia: "unica".into(),
            notas: String::new(),
            hecha: [("c-logolidas".to_string(), true)].into_iter().collect(),
            orden: 3.0,
        },
    ]);

    let c1 = ["c-logolidas", "c-slumrike-tyma", "c-whereiswally"];
    let c2 = ["c-slumtank", "c-silvass", "c-slumaddict"];
    d.pasadas.set(vec![
        pasada(
            "r-1",
            h.clone(),
            Some("d-mansot"),
            &c1,
            vec![mision(TipoMision::Modulox, Some(7), None, None, None), mision(TipoMision::Lagrimas, None, Some(24), None, None)],
            "modulado",
            Some(5),
            "",
        ),
        pasada(
            "r-2",
            h.clone(),
            Some("d-bilby"),
            &c2,
            vec![mision(TipoMision::Modulox, Some(6), None, None, None)],
            "modulado",
            Some(4),
            "Reina con 2 estelas",
        ),
        pasada(
            "r-3",
            dia(1),
            Some("d-kanniboul"),
            &c1,
            vec![mision(TipoMision::Lagrimas, None, Some(22), None, None)],
            "modulado",
            Some(3),
            "",
        ),
        pasada("r-4", dia(2), Some("d-torre-xelor"), &c1, vec![], "modulado", Some(6), ""),
        pasada(
            "r-5",
            dia(3),
            Some("d-mansot"),
            &["c-slumtank", "c-silvass"],
            vec![
                mision(TipoMision::Lagrimas, None, Some(18), None, None),
                mision(TipoMision::Propia, None, None, Some("q-kolosso"), Some(&["c-silvass"])),
            ],
            "modulado",
            Some(2),
            "",
        ),
        Pasada {
            resultado: "derrota".into(),
            ..pasada("r-6", dia(4), Some("d-kanniboul"), &c2, vec![], "modulado", Some(7), "Nos faltó daño")
        },
        pasada("r-7", dia(6), Some("d-eskualo-real"), &c1, vec![mision(TipoMision::Farmeo, None, None, None, None)], "normal", Some(1), ""),
        pasada("r-eskualo", dia(9), Some("d-eskualo-real"), &c1, vec![], "modulado", None, "Detectado en el log. Completa la estasis."),
    ]);

    d.diario.set(vec![Diario {
        id: h.clone(),
        fecha: h.clone(),
        semana: semana_iso(&h),
        jefe_modulox: [("b7".to_string(), "d-mansot".to_string()), ("b6".to_string(), "d-bilby".to_string())].into_iter().collect(),
        propias: [("q-almanax".to_string(), [("c-logolidas".to_string(), true)].into_iter().collect())].into_iter().collect(),
        modulox_antiguo: BTreeMap::new(),
    }]);
    d.ogrest.set(vec![
        OgrestMes { id: mes.into(), mes: mes.into(), calmado: true, desde: Some(format!("{mes}-03")), objetivo: 600 },
        OgrestMes { id: mover_mes(mes, -1), mes: mover_mes(mes, -1), calmado: false, desde: None, objetivo: 0 },
    ]);

    d.combos.set(vec![Combo {
        id: "k-logo-t2".into(),
        personaje_id: Some("c-logolidas".into()),
        nombre: "Turno 2 del 11 nov, 03:19".into(),
        pasos: vec!["Tiro Preciso".into(), "Flecha Estática".into(), "Baliza de Contacto".into(), "Flecha Explosiva".into()],
        notas: "Detectado en el log".into(),
        origen: "log".into(),
        orden: 2.0,
    }]);

    d.builds.set(vec![
        Build {
            id: "b-ocra".into(),
            nombre: "Ocra fuego distancia 140".into(),
            clase: "Ocra".into(),
            nivel: Some(140),
            personaje_id: Some("c-logolidas".into()),
            estado: "En progreso".into(),
            origen: Some("wakfuli".into()),
            autor: Some("Reaper".into()),
            piezas: vec![
                pieza("HEAD", "Casco", "Casco de Mansot", 125, "MYTHIC", true, json!({ "boss": ["Mansot Real"] })),
                pieza("LEGS", "Botas", "Botas de mimut", 128, "LEGENDARY", false, json!({ "boss": ["Kanniboul Ebil"] })),
                pieza("NECK", "Amuleto", "Amuleto Xelórico", 135, "MYTHIC", false, json!({ "boss": ["Xelor el Sombrío"] })),
                pieza("BACK", "Capa", "Capa Bilbizante", 100, "RARE", false, json!({ "monsters": ["Bilby guerrero"] })),
            ],
            sublimaciones: vec![Sublimacion { nombre: "Ataque doble".into(), rareza: "EPIC".into(), ..Default::default() }],
            ..Default::default()
        },
        Build {
            id: "b-feca".into(),
            nombre: "Feca tanque tierra".into(),
            clase: "Feca".into(),
            nivel: Some(110),
            personaje_id: Some("c-slumtank".into()),
            estado: "Objetivo".into(),
            piezas: vec![pieza("CHEST", "Coraza", "Coraza del Mansot", 110, "MYTHIC", false, json!({ "boss": ["Mansot Real"] }))],
            ..Default::default()
        },
    ]);

    let dano = vec![
        fila(
            "Logolidas",
            "Ocra",
            8615,
            2,
            &[
                ("Flecha Explosiva", 5957, "fuego", 4, 2),
                ("Flecha de Inmolación", 2171, "fuego", 4, 3),
                ("Baliza de Destrucción", 487, "fuego", 2, 0),
            ],
        ),
        fila(
            "Slumrike-Tyma",
            "Tymador",
            2786,
            1,
            &[
                ("Púlsar II", 1122, "tierra", 1, 1),
                ("Golpe Rápido", 428, "aire", 3, 1),
                ("Ejecución", 428, "fuego", 1, 0),
                ("Vuelta de Daga", 395, "tierra", 1, 0),
            ],
        ),
        fila("Whereiswally", "Sram", 1940, 2, &[("Engaño", 1210, "aire", 2, 1), ("Veneno paralizante", 730, "agua", 3, 0)]),
    ];
    // builds y mazmorras de ejemplo del editor (van con su catálogo de ejemplo)
    let (builds, mazmorras) = crate::features::builds::demo::datos();
    d.builds.update(|l| l.extend(builds));
    d.mazmorras.update(|l| l.extend(mazmorras));

    d.combates.set(vec![
        combate(
            6,
            "1568073277",
            "03:14",
            "1:07",
            "Eskualos",
            "Cuenta 1",
            PestanasCombate {
                dano: dano.clone(),
                curas: vec![],
                armadura: vec![fila("Slumrike-Tyma", "Tymador", 403, 1, &[("Maestro Tymador", 403, "neutral", 1, 0)])],
                tanqueo: vec![
                    fila("Slumrike-Tyma", "Tymador", 188, 1, &[("PdV perdidos", 188, "agua", 2, 0)]),
                    fila("Bomba cegadora", "", 53, 0, &[("PdV perdidos", 53, "fuego", 1, 0)]),
                ],
            },
        ),
        combate(
            7,
            "1568073281",
            "03:17",
            "1:42",
            "Eskualindroso",
            "Cuenta 1",
            PestanasCombate { dano: dano[..2].to_vec(), ..Default::default() },
        ),
        combate(
            8,
            "1568073288",
            "03:19",
            "2:31",
            "Eskualo Real",
            "Cuenta 1",
            PestanasCombate {
                dano: vec![
                    fila(
                        "Logolidas",
                        "Ocra",
                        14230,
                        4,
                        &[("Flecha Explosiva", 9020, "fuego", 7, 3), ("Flecha de Inmolación", 5210, "fuego", 6, 2)],
                    ),
                    fila("Whereiswally", "Sram", 6120, 3, &[("Engaño", 4100, "aire", 4, 2), ("Veneno paralizante", 2020, "agua", 5, 0)]),
                    fila("Slumrike-Tyma", "Tymador", 5880, 3, &[("Púlsar II", 3300, "tierra", 3, 2), ("Golpe Rápido", 2580, "aire", 6, 1)]),
                ],
                curas: vec![fila("Slumrike-Tyma", "Tymador", 920, 2, &[("Segunda oportunidad", 920, "luz", 2, 0)])],
                ..Default::default()
            },
        ),
    ]);

    d.logs_vistos.set(vec![LogVisto { id: "f:1568070001".into(), estado: EstadoVisto::Descartada, pasada_id: None, fecha: dia(2) }]);

    let ahora = (js_sys::Date::now() / 1000.0) as i64;
    let aviso_build = |build_id: &str, build: &str, personaje: &str, ranura: &str, rareza: &str, tengo: bool, indice: usize| AvisoBuild {
        build_id: build_id.into(),
        build: build.into(),
        personaje: Some(personaje.into()),
        ranura: ranura.into(),
        rareza: rareza.into(),
        tengo,
        indice,
        sublimacion: false,
    };
    d.avisos.set(vec![
        Aviso {
            id: "a-3".into(),
            ts: ahora - 300,
            hora: String::new(),
            objeto: "Botas de mimut".into(),
            cantidad: 1,
            tipo: TipoAviso::Necesitas,
            builds: vec![aviso_build("b-ocra", "Ocra fuego distancia 140", "Logolidas", "Botas", "LEGENDARY", false, 1)],
            visto: false,
        },
        Aviso {
            id: "a-2".into(),
            ts: ahora - 1800,
            hora: String::new(),
            objeto: "Coraza del Mansot".into(),
            cantidad: 1,
            tipo: TipoAviso::Necesitas,
            builds: vec![aviso_build("b-feca", "Feca tanque tierra", "Slumtank", "Coraza", "MYTHIC", false, 0)],
            visto: false,
        },
        Aviso {
            id: "a-1".into(),
            ts: ahora - 86400,
            hora: String::new(),
            objeto: "Casco de Mansot".into(),
            cantidad: 2,
            tipo: TipoAviso::Repetido,
            builds: vec![aviso_build("b-ocra", "Ocra fuego distancia 140", "Logolidas", "Casco", "MYTHIC", true, 0)],
            visto: true,
        },
    ]);
    // la hora de cada aviso sale de su ts
    d.avisos.update(|l| {
        for a in l {
            a.hora = crate::comun::fecha_de_ts(a.ts).1 + ":00";
        }
    });
}

/// Lo que «leería» el detector en los logs de ejemplo.
pub fn deteccion() -> Deteccion {
    let h = hoy();
    let ayer = sumar_dias(&h, -1);
    let c1: Vec<String> = ["c-logolidas", "c-slumrike-tyma", "c-whereiswally"].iter().map(|s| s.to_string()).collect();
    let borrador = |fecha: &str, maz: Option<&str>, pjs: &[String], misiones: Vec<MisionPasada>, notas: &str| Pasada {
        fecha: fecha.into(),
        mazmorra_id: maz.map(Into::into),
        personajes: pjs.to_vec(),
        misiones,
        modo: "modulado".into(),
        resultado: "victoria".into(),
        notas: notas.into(),
        ..Default::default()
    };
    let modulox = vec![mision(TipoMision::Modulox, None, None, None, None)];
    let combate = |id: &str, ini: &str, fin: &str, monstruos: &[&str]| CombateDetectado {
        combate_id: id.into(),
        fecha: h.clone(),
        inicio: ini.into(),
        fin: fin.into(),
        aliados: vec![
            AliadoDetectado { nombre: "Logolidas".into(), raza: 9 },
            AliadoDetectado { nombre: "Slumrike-Tyma".into(), raza: 13 },
            AliadoDetectado { nombre: "Whereiswally".into(), raza: 4 },
        ],
        monstruos: monstruos.iter().map(|s| s.to_string()).collect(),
        botin: BTreeMap::new(),
        caza: None,
    };
    Deteccion {
        leido: format!("{h} 01:07"),
        combates_leidos: 11,
        sin_proponer: 5,
        subidas_nivel: vec![SubidaNivel {
            personaje_id: "c-logolidas".into(),
            nombre: "Logolidas".into(),
            nivel_actual: 131,
            nivel_nuevo: 132,
        }],
        propuestas: vec![
            PropuestaPasada {
                clave: "f:1568073301".into(),
                tipo: TipoPropuesta::Pasada,
                fecha: h.clone(),
                inicio: "00:31".into(),
                fin: "00:44".into(),
                personajes: c1.clone(),
                otros: vec!["Kirikou".into()],
                combates: vec![
                    combate("1568073297", "00:31", "00:35", &["Mansot guerrero"]),
                    combate("1568073301", "00:40", "00:44", &["Mansot Real"]),
                ],
                mazmorra_id: Some("d-mansot".into()),
                mazmorra: Some("Mansión de Mansot".into()),
                nivel_mazmorra: Some(111),
                jefe: Some("Mansot Real".into()),
                lagrimas: 72,
                fichas: vec![BotinDetectado { objeto: "Ficha antigua".into(), cantidad: 2 }],
                motivos: vec!["Jefe Mansot Real".into(), "72 lágrimas de botín".into(), "2× Ficha antigua".into()],
                misiones: vec![
                    mision(TipoMision::Modulox, Some(7), None, None, None),
                    mision(TipoMision::Lagrimas, None, Some(24), None, None),
                ],
                notas: vec![
                    "Cayeron 72 lágrimas en total entre el grupo; el log no dice a quién, así que se reparten por igual.".into(),
                    "También estaban: Kirikou (no están en tus personajes ni amigos).".into(),
                ],
                ya_registrada: Some("r-1".into()),
                borrador: borrador(
                    &h,
                    Some("d-mansot"),
                    &c1,
                    vec![mision(TipoMision::Modulox, Some(7), None, None, None), mision(TipoMision::Lagrimas, None, Some(24), None, None)],
                    "Detectada en el log (00:31–00:44)",
                ),
                ..Default::default()
            },
            PropuestaPasada {
                clave: "f:1568072950".into(),
                tipo: TipoPropuesta::Pasada,
                fecha: ayer.clone(),
                inicio: "22:10".into(),
                fin: "22:18".into(),
                personajes: c1.clone(),
                combates: vec![combate("1568072950", "22:10", "22:18", &["Jalató gigante", "Jalató"])],
                fichas: vec![BotinDetectado { objeto: "Ficha frágil".into(), cantidad: 52 }],
                motivos: vec!["52× Ficha frágil".into()],
                misiones: modulox.clone(),
                notas: vec!["Cayeron fichas Modulox: suele ser la caza del día. Confirma la franja.".into()],
                borrador: borrador(&ayer, None, &c1, modulox, "Detectada en el log (22:10–22:18)"),
                ..Default::default()
            },
            PropuestaPasada {
                clave: format!("q:{ayer}T21:49:Recolección de lágrimas"),
                tipo: TipoPropuesta::Mision,
                fecha: ayer.clone(),
                inicio: "21:49".into(),
                fin: "21:49".into(),
                motivos: vec![
                    "Misión «Recolección de lágrimas» completada por 3 personajes".into(),
                    "Entregaron 22, 22, 22 lágrimas".into(),
                ],
                misiones: vec![mision(TipoMision::Lagrimas, None, Some(22), None, None)],
                notas: vec!["El log no dice qué personajes la completaron: elige los 3.".into()],
                borrador: borrador(
                    &ayer,
                    None,
                    &[],
                    vec![mision(TipoMision::Lagrimas, None, Some(22), None, None)],
                    "Detectada en el log (21:49)",
                ),
                ..Default::default()
            },
            PropuestaPasada {
                clave: "f:1568070001".into(),
                tipo: TipoPropuesta::Pasada,
                fecha: sumar_dias(&h, -2),
                inicio: "19:02".into(),
                fin: "19:09".into(),
                personajes: c1.clone(),
                mazmorra: Some("Bilbiza".into()),
                mazmorra_id: Some("d-bilby".into()),
                nivel_mazmorra: Some(96),
                jefe: Some("Reina Bilby".into()),
                motivos: vec!["Jefe Reina Bilby".into()],
                borrador: borrador(&sumar_dias(&h, -2), Some("d-bilby"), &c1, vec![], "Detectada en el log (19:02–19:09)"),
                ..Default::default()
            },
        ],
    }
}

/// Lo que devolvería `combate_vista`: el último combate leído.
pub fn vista() -> View {
    let fila = |actor: &str, breed: i32, class: &str, color: &str, total: i64, turns: u32, sources: &[(&str, i64)]| Row {
        actor: actor.into(),
        total,
        breed: Some(breed),
        class: Some(class.into()),
        color: Some(color.into()),
        img: Some(format!("img/clases/{breed}.png")),
        turns,
        sources: sources.iter().map(|(n, v)| (n.to_string(), *v)).collect(),
    };
    View {
        version: 12,
        following: true,
        ids: vec![3, 7],
        reading: "leyendo wakfu.log".into(),
        clients: 1,
        fight: Some(FightView {
            id: 7,
            n: 2,
            total: 2,
            ended: false,
            elapsed: 95,
            fight_id: Some("77".into()),
            clients: 1,
            allies: vec!["Logolidas".into(), "Slumtank".into()],
            tabs: vec![
                vec![
                    fila("Logolidas", 9, "Ocra", "#6CC27A", 12500, 4, &[("Flecha Explosiva", 8000), ("Flecha de Inmolación", 4500)]),
                    fila("Slumtank", 1, "Feca", "#E3BE45", 3100, 3, &[("Ataque Natural", 3100)]),
                ],
                vec![],
                vec![fila("Slumtank", 1, "Feca", "#E3BE45", 2400, 3, &[("Armadura Terrestre", 2400)])],
                vec![fila("Slumtank", 1, "Feca", "#E3BE45", 1800, 3, &[("PdV perdidos", 1800)])],
            ],
            foes: vec![Foe { name: "Jalató".into(), img: None, boss: false, received: 15600, dealt: 1800 }],
        }),
        ..Default::default()
    }
}
