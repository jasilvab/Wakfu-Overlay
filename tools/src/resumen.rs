//! `wakfu-tools resumen [--log RUTA] [--todos] [--vista]`: imprime los combates de los logs, sin
//! ventana. El texto es el mismo que el de `wakfu-overlay --resumen` (y el de la versión en Python).
//!
//! Solo lee los logs del juego y no guarda nada (ni siquiera las cazas).

use std::path::PathBuf;

use wakfu_combate::Core;
use wakfu_logs::default_log_dir;
use wakfu_modelo::combate::ViewReq;

pub fn run(args: &[String]) {
    let has = |f: &str| args.iter().any(|a| a == f);
    if has("--help") || has("-h") {
        println!("Uso: wakfu-tools resumen [--log RUTA] [--todos] [--vista]\n");
        println!("  --log RUTA   carpeta de los logs o un wakfu.log concreto (por defecto la del juego)");
        println!("  --todos      incluye también a los enemigos en las tablas");
        println!("  --vista      imprime en JSON la vista que recibe el overlay (comando combate_vista)");
        return;
    }
    let log = args.iter().position(|a| a == "--log").and_then(|i| args.get(i + 1)).map(PathBuf::from).unwrap_or_else(default_log_dir);
    if !log.exists() {
        eprintln!("No encuentro los logs en: {}\nUsa --log para indicar la carpeta.", log.display());
        std::process::exit(1);
    }
    let root = crate::raiz_proyecto();
    let mut core = Core::new(&log, true, &root.join("assets"), &root.join("data/monstruos.txt"), None);
    core.poll();
    if has("--vista") {
        match serde_json::to_string_pretty(&core.view(&ViewReq::default())) {
            Ok(t) => println!("{t}"),
            Err(e) => eprintln!("no pude convertir la vista a JSON: {e}"),
        }
        return;
    }
    print!("{}", core.summary(!has("--todos")));
}
