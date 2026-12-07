//! El filtro del medidor combina la información del combate y el catálogo de monstruos.

use std::path::Path;

use wakfu_combate::model::DANO;
use wakfu_combate::Core;
use wakfu_modelo::combate::ViewReq;

fn middle_of_fight() -> Core {
    let monsters = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/monstruos.txt");
    let absent_path = monsters.with_extension("missing");
    let mut core = Core::new(&absent_path, false, &absent_path, &monsters, None);
    let seq = core.history.new_fight(0, None);
    let fight = core.history.get_mut(seq).unwrap();
    for (actor, damage) in [("JALATO", 400), ("Logolidas", 300), ("Eskualo lancero", 200), ("Cría", 100)] {
        fight.add(DANO, actor, "Golpe", damage, None, false);
    }
    fight.summons.insert("Eskualo lancero".into(), "Logolidas".into());
    fight.summons.insert("Cría".into(), "Jefe".into());
    fight.ai.insert("Jefe".into());
    core
}

fn damage_actors(core: &Core, solo_aliados: bool) -> Vec<String> {
    let req = ViewReq { equipo: None, combate: None, actual: None, solo_aliados };
    let fight = core.view(&req).fight.expect("combate con daño");
    fight.tabs[DANO].iter().map(|row| row.actor.clone()).collect()
}

#[test]
fn catalog_filters_monsters_without_images_but_keeps_summon_of_unmarked_player() {
    let core = middle_of_fight();
    assert_eq!(damage_actors(&core, true), ["Logolidas", "Eskualo lancero"]);
    assert_eq!(damage_actors(&core, false), ["JALATO", "Logolidas", "Eskualo lancero", "Cría"]);
}

#[test]
fn catalogued_monster_cannot_bypass_filter_by_summoning_another_monster() {
    let mut core = middle_of_fight();
    let seq = core.history.latest().unwrap().seq;
    let fight = core.history.get_mut(seq).unwrap();
    fight.summons.insert("Eskualo lancero".into(), "JALATO".into());

    assert_eq!(damage_actors(&core, true), ["Logolidas"]);
}
