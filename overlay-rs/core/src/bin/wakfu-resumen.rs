//! Imprime los combates de los logs, sin ventana (igual que `python3 -m wakfu_overlay --resumen`).
//!     cargo run -p wakfu-core --bin wakfu-resumen -- [--log RUTA] [--todos]
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let log = args
        .iter()
        .position(|a| a == "--log")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from)
        .unwrap_or_else(wakfu_core::logs::default_log_dir);
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut core = wakfu_core::Core::new(&log, true, &root.join("assets"), &root.join("data/monstruos.txt"), None);
    core.poll();
    if args.iter().any(|a| a == "--vista") {
        let req = wakfu_core::view::ViewReq { solo_aliados: true, ..Default::default() };
        println!("{}", serde_json::to_string_pretty(&core.view(&req)).unwrap());
        return;
    }
    print!("{}", core.summary(!args.iter().any(|a| a == "--todos")));
}
