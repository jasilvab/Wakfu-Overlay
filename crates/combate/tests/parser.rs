//! Pruebas del parser con líneas en el formato real de wakfu.log (cliente en español),
//! incluidas las de varios clientes abiertos a la vez.

use std::collections::HashMap;

use chrono::{Local, TimeZone};
use wakfu_combate::hunt::HuntTracker;
use wakfu_combate::model::{History, CURAS, DANO, TANQUEO};
use wakfu_combate::parser::Parser;

fn l(ts: &str, msg: &str) -> String {
    format!(" INFO {ts},100 [AWT-EventQueue-0] (aOb:174) - {msg}")
}

fn c(ts: &str, body: &str) -> String {
    l(ts, &format!("[Información (combate)] {body}"))
}

fn join(ts: &str, fid: i64, name: &str, breed: i32, eid: i64, ai: bool) -> String {
    l(
        ts,
        &format!(
            "[_FL_] fightId={fid} {name} breed : {breed} [{eid}] isControlledByAI={ai} obstacleId : -1 join the fight at {{Point3 : (0, 0, 0)}}"
        ),
    )
}

fn base() -> Vec<String> {
    vec![
        l("10:00:00", "CREATION DU COMBAT"),
        join("10:00:00", 77, "Logolidas", 9, 7253219, false),
        join("10:00:00", 77, "Slumtank", 1, 10011347, false),
        join("10:00:00", 77, "Eskualo lancero", 4243, -17, true),
    ]
}

fn run(lines: &[String]) -> History {
    let mut h = History::default();
    let mut p = Parser::new(1);
    for line in lines {
        p.feed(&mut h, line);
    }
    h
}

/// Varios archivos: [(fuente, línea)] en el orden en que se leen.
fn run_sources(lines: &[(u64, String)]) -> History {
    let mut h = History::default();
    let mut ps: HashMap<u64, Parser> = HashMap::new();
    for (s, line) in lines {
        ps.entry(*s).or_insert_with(|| Parser::new(*s)).feed(&mut h, line);
    }
    h
}

fn with(mut a: Vec<String>, b: &[String]) -> Vec<String> {
    a.extend_from_slice(b);
    a
}

fn totals(h: &History, tab: usize) -> HashMap<String, i64> {
    h.latest().unwrap().rows(tab, true).into_iter().map(|(a, v, _)| (a.to_string(), v)).collect()
}

#[test]
fn damage_goes_to_last_caster() {
    let h = run(&with(
        base(),
        &[c("10:00:05", "Logolidas lanza el hechizo Flecha Explosiva. (Crítico)"), c("10:00:06", "Eskualo lancero: -1.122 PdV (fuego)")],
    ));
    let f = h.latest().unwrap();
    let rows = f.rows(DANO, true);
    assert_eq!(rows[0].0, "Logolidas");
    assert_eq!(rows[0].1, 1122);
    let e = &rows[0].2["Flecha Explosiva"];
    assert_eq!(e.crits, 1);
    assert_eq!(e.elements["fuego"], 1122);
}

#[test]
fn classes_come_from_breed() {
    let h = run(&base());
    let f = h.fights.last().unwrap();
    assert_eq!(f.class_of("Logolidas"), Some("Ocra"));
    assert_eq!(f.class_of("Slumtank"), Some("Feca"));
}

#[test]
fn damage_received_counts_as_tanking() {
    let h = run(&with(
        base(),
        &[
            c("10:00:05", "Eskualo lancero lanza el hechizo Lanzada."),
            c("10:00:06", "Slumtank: -300 PdV (tierra)"),
            c("10:00:06", "Slumtank: -120 Armadura (Lanzada)"),
        ],
    ));
    let f = h.latest().unwrap();
    let tank = &f.stats[TANQUEO]["Slumtank"];
    assert_eq!(tank["PdV perdidos"].value, 300);
    assert_eq!(tank["Armadura absorbida"].value, 120);
}

#[test]
fn friendly_damage_is_not_counted() {
    let h =
        run(&with(base(), &[c("10:00:05", "Logolidas lanza el hechizo Flecha Explosiva."), c("10:00:06", "Slumtank: -50 PdV (fuego)")]));
    assert!(h.latest().unwrap().rows(DANO, true).is_empty());
}

#[test]
fn state_applier_gets_later_damage() {
    let h = run(&with(
        base(),
        &[
            c("10:00:05", "Logolidas lanza el hechizo Tiro Preciso."),
            c("10:00:05", "Eskualo lancero: Tiro Preciso (Niv. 1)"),
            c("10:00:09", "12 segundos devueltos para el siguiente turno."),
            c("10:00:10", "Slumtank lanza el hechizo Bastión."),
            c("10:00:11", "Eskualo lancero: -200 PdV (fuego) (Tiro Preciso)"),
        ],
    ));
    let t = totals(&h, DANO);
    assert_eq!(t.get("Logolidas"), Some(&200));
    assert!(!t.contains_key("Slumtank"));
}

#[test]
fn turns_are_counted_per_character() {
    let h = run(&with(
        base(),
        &[
            c("10:00:05", "Logolidas lanza el hechizo Voltereta."),
            c("10:00:06", "Logolidas lanza el hechizo Flecha Luminosa."),
            c("10:00:08", "Eskualo lancero lanza el hechizo Lanzada."),
            c("10:00:10", "Logolidas lanza el hechizo Tiro Preciso."),
        ],
    ));
    assert_eq!(h.fights.last().unwrap().turns["Logolidas"], 2);
}

#[test]
fn end_of_fight_closes_it() {
    let h = run(&with(
        base(),
        &[
            c("10:00:05", "Logolidas lanza el hechizo Flecha Explosiva."),
            c("10:00:06", "Eskualo lancero: -10 PdV (fuego)"),
            l("10:01:00", "[FIGHT] End fight with id 77"),
        ],
    ));
    assert!(h.latest().unwrap().ended);
}

#[test]
fn heals_and_armor_hits_get_their_element() {
    let h = run(&with(
        base(),
        &[
            c("10:00:05", "Eskualo lancero lanza el hechizo Lanzada."),
            c("10:00:06", "Slumtank: -120 Armadura (Lanzada)"),
            c("10:00:06", "Slumtank: -0 PdV (tierra)"),
            c("10:00:07", "Logolidas lanza el hechizo Precisión Voraz."),
            c("10:00:08", "Logolidas: +80 PdV (luz)"),
        ],
    ));
    let f = h.latest().unwrap();
    assert_eq!(f.stats[TANQUEO]["Slumtank"]["Armadura absorbida"].elements["tierra"], 120);
    assert_eq!(f.stats[CURAS]["Logolidas"]["Precisión Voraz"].value, 80);
}

// ── varios clientes ─────────────────────────────────────────────────────────

#[test]
fn two_clients_in_same_file_are_deduplicated() {
    let mut dup = Vec::new();
    for line in base() {
        dup.push(line.clone());
        dup.push(line); // cada cliente escribe su copia
    }
    for line in [c("10:00:05", "Logolidas lanza el hechizo Flecha Explosiva."), c("10:00:06", "Eskualo lancero: -500 PdV (fuego)")] {
        dup.push(line.clone());
        dup.push(line);
    }
    let h = run(&dup);
    assert_eq!(h.latest().unwrap().rows(DANO, true)[0].1, 500);
}

/// Dos clientes, cada uno en SU combate, escribiendo en el mismo archivo (las líneas se mezclan).
#[test]
fn two_fights_in_same_file_stay_apart() {
    let lines = vec![
        l("10:00:00", "CREATION DU COMBAT"),
        join("10:00:00", 1, "Jalató", 4243, -11, true),
        join("10:00:00", 1, "Ana", 9, 11, false),
        l("10:00:02", "CREATION DU COMBAT"),
        join("10:00:02", 2, "Mimut", 2367, -22, true),
        join("10:00:02", 2, "Beto", 1, 21, false),
        c("10:00:05", "Ana lanza el hechizo Flecha."),
        c("10:00:06", "Beto lanza el hechizo Golpe."),
        c("10:00:06", "Jalató: -100 PdV (fuego)"),
        c("10:00:07", "Mimut: -50 PdV (tierra)"),
        c("10:00:08", "Ana lanza el hechizo Flecha."),
        c("10:00:09", "Jalató: -30 PdV (fuego)"),
        l("10:00:20", "[FIGHT] End fight with id 2"),
        c("10:00:21", "Ana lanza el hechizo Flecha."),
        c("10:00:22", "Jalató: -7 PdV (fuego)"),
    ];
    let h = run(&lines);
    let v = h.visible();
    assert_eq!(v.len(), 2);
    let f1 = v.iter().find(|f| f.fight_id.as_deref() == Some("1")).unwrap();
    let f2 = v.iter().find(|f| f.fight_id.as_deref() == Some("2")).unwrap();
    assert_eq!(f1.dealt("Ana"), 137);
    assert_eq!(f1.dealt("Beto"), 0);
    assert_eq!(f2.dealt("Beto"), 50);
    assert!(f2.ended && !f1.ended);
}

/// El mismo combate visto por dos clientes, cada uno en su archivo: se cuenta una sola vez.
#[test]
fn same_fight_in_two_files_counts_once() {
    let body =
        with(base(), &[c("10:00:05", "Logolidas lanza el hechizo Flecha Explosiva."), c("10:00:06", "Eskualo lancero: -500 PdV (fuego)")]);
    let mut lines: Vec<(u64, String)> = body.iter().map(|x| (1, x.clone())).collect();
    lines.extend(body.iter().map(|x| (2, x.clone())));
    let h = run_sources(&lines);
    assert_eq!(h.visible().len(), 1);
    assert_eq!(h.latest().unwrap().dealt("Logolidas"), 500);
}

/// El juego rota wakfu.log a mitad de combate: el archivo nuevo continúa el mismo combate.
#[test]
fn rotation_mid_fight_continues_the_fight() {
    let mut lines: Vec<(u64, String)> =
        with(base(), &[c("10:00:05", "Logolidas lanza el hechizo Flecha Explosiva."), c("10:00:06", "Eskualo lancero: -500 PdV (fuego)")])
            .into_iter()
            .map(|x| (1, x))
            .collect();
    lines.push((2, c("10:00:07", "Logolidas lanza el hechizo Flecha Explosiva.")));
    lines.push((2, c("10:00:08", "Eskualo lancero: -250 PdV (fuego)")));
    let h = run_sources(&lines);
    assert_eq!(h.visible().len(), 1);
    assert_eq!(h.latest().unwrap().dealt("Logolidas"), 750);
}

/// Dos clientes en combates distintos, cada uno en su archivo, al mismo tiempo.
#[test]
fn two_clients_two_files_two_fights() {
    let a = [
        l("10:00:00", "CREATION DU COMBAT"),
        join("10:00:00", 1, "Jalató", 4243, -11, true),
        join("10:00:00", 1, "Ana", 9, 11, false),
        c("10:00:05", "Ana lanza el hechizo Flecha."),
        c("10:00:06", "Jalató: -100 PdV (fuego)"),
    ];
    let b = vec![
        l("10:00:01", "CREATION DU COMBAT"),
        join("10:00:01", 2, "Mimut", 2367, -22, true),
        join("10:00:01", 2, "Beto", 1, 21, false),
        c("10:00:05", "Beto lanza el hechizo Golpe."),
        c("10:00:06", "Mimut: -50 PdV (tierra)"),
    ];
    let mut lines = Vec::new();
    for (x, y) in a.iter().zip(&b) {
        lines.push((1, x.clone()));
        lines.push((2, y.clone()));
    }
    let h = run_sources(&lines);
    let v = h.visible();
    assert_eq!(v.len(), 2);
    assert!(v.iter().all(|f| !f.duplicate && !f.ended));
    assert_eq!(v.iter().map(|f| f.dealt("Ana") + f.dealt("Beto")).sum::<i64>(), 150);
}

// ── caza Modulox por cliente ────────────────────────────────────────────────

fn info(ts: &str, body: &str) -> String {
    l(ts, &format!("[Información (juego)] {body}"))
}

#[test]
fn hunt_is_read_per_client_log() {
    let reference = Local.with_ymd_and_hms(2026, 11, 11, 3, 30, 0).unwrap();
    let mut a = HuntTracker::default();
    let mut b = HuntTracker::default();
    for line in [
        info("03:00:00", "La misión Caza de los jefes, 96 a 110 ha comenzado."),
        info("03:00:00", "La misión Caza del jefe: Sombrero Mágiko ha comenzado."),
    ] {
        a.feed(&line, reference, reference);
    }
    for line in [
        info("03:10:00", "La misión Caza de los jefes, 51 a 65 ha comenzado."),
        info("03:10:01", "La misión Caza del jefe: Eskualo Real ha comenzado."),
        info("03:20:55", "Has recogido 4x Ficha frágil ."),
        info("03:20:55", "Has recogido 10x Ficha frágil ."),
    ] {
        b.feed(&line, reference, reference);
    }
    let ha = a.hunt.unwrap();
    let hb = b.hunt.unwrap();
    assert_eq!((ha.min, ha.max, ha.boss.as_deref(), ha.tokens), (Some(96), Some(110), Some("Sombrero Mágiko"), 0));
    assert_eq!((hb.min, hb.max, hb.boss.as_deref(), hb.tokens), (Some(51), Some(65), Some("Eskualo Real"), 14));
}

#[test]
fn old_hunt_is_ignored() {
    let reference = Local.with_ymd_and_hms(2026, 11, 11, 3, 30, 0).unwrap();
    let mut t = HuntTracker::default();
    t.feed(&info("03:00:00", "La misión Caza de los jefes, 96 a 110 ha comenzado."), reference, reference + chrono::Duration::days(1));
    assert!(t.hunt.is_none());
}

#[test]
fn allies_only_hides_ai_even_without_known_allies() {
    let mut h = History::new(5);
    let seq = h.new_fight(0, None);
    let f = h.get_mut(seq).unwrap();
    f.ai.insert("Eskualo lancero".into());
    f.add(DANO, "Eskualo lancero", "Lanzada", 300, None, false);
    f.add(DANO, "Logolidas", "Flecha", 500, None, false);
    let solo: Vec<&str> = f.rows(DANO, true).into_iter().map(|r| r.0).collect();
    assert_eq!(solo, ["Logolidas"]);
    assert_eq!(f.rows(DANO, false).len(), 2);
}

#[test]
fn allies_only_keeps_ai_marked_summon_of_known_ally() {
    let mut h = History::new(5);
    let seq = h.new_fight(0, None);
    let f = h.get_mut(seq).unwrap();
    f.allies.insert("Logolidas".into());
    f.ai.insert("Eskualo lancero".into());
    f.ai.insert("Jalató".into());
    f.summons.insert("Jalató".into(), "Logolidas".into());
    f.summons.insert("Cría de eskualo".into(), "Eskualo lancero".into());
    for actor in ["Jalató", "Cría de eskualo", "Eskualo lancero", "Desconocido"] {
        f.add(DANO, actor, "Golpe", 100, None, false);
    }
    let solo: Vec<_> = f.rows(DANO, true).into_iter().map(|r| r.0).collect();
    assert_eq!(solo, ["Jalató"]);
}

#[test]
fn damage_from_an_allied_summon_is_credited_to_its_owner() {
    let h = run(&with(
        base(),
        &[
            join("10:00:01", 77, "Jalató", 123, -18, true),
            c("10:00:02", "Logolidas: Invoca un(a) Jalató"),
            c("10:00:03", "Jalató lanza el hechizo Mordisco."),
            c("10:00:04", "Eskualo lancero: -120 PdV (tierra)"),
        ],
    ));
    assert_eq!(totals(&h, DANO), HashMap::from([("Logolidas".to_string(), 120)]));
}
