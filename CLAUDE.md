# CLAUDE.md

Wakfu Companion: app de escritorio (app compañera + overlay de combate) para Wakfu, todo en Rust.
Detalle funcional en [README.md](README.md); arquitectura y API entre crates en [docs/arquitectura.md](docs/arquitectura.md).

## Regla número uno
Solo **lee** los logs del juego (`~/.config/zaap/gamesLogs/wakfu/logs/`). Nunca escribe en la carpeta del juego,
ni toca su proceso, memoria o ventanas, ni envía teclas/clics. Red solo a petición (`wakfu-tools descargar`,
importar de Wakfuli). Lo propio va a `~/.config/wakfu-overlay/`.

## Stack
- Workspace Cargo (edition 2021). Back en `crates/*`, puente Tauri v2 en `src-tauri/`, interfaz Leptos (CSR → WebAssembly, trunk) en `ui/`.
- SQLite con `rusqlite` (bundled). Tipos compartidos solo en `crates/modelo` (compila también a wasm).
- `ui` no está en `default-members`: solo se compila con trunk para `wasm32-unknown-unknown`.

## Estructura
```
crates/<función>/   BACK sin ventanas: modelo, logs, combate, botin, catalogo, builds, wakfuli, almacen, pasadas
  src/  tests/      pruebas de integración; datos de prueba en tests/fixtures/
src-tauri/src/      main.rs, estado.rs, hilos.rs, protocolo.rs (wo://), bandeja.rs
  comandos/         un archivo por función (= crate)
  ventanas/         app, overlay, capa (Wayland layer-shell), juego (¿Wakfu activo?)
ui/src/             api/ (un archivo por función), app/ (marco), features/<pantalla>/, overlay/, comun/
ui/estilos/         CSS (base, app, overlay)
tools/              CLI wakfu-tools: resumen, descargar (un archivo por subcomando)
assets/ data/       imágenes, fuentes y datos del juego descargados (uso personal)
docs/               arquitectura.md, comandos/<función>.md
design/             mockups (.dc.html) y contratos (contratos-builds.md está desactualizado)
scripts/compilar.sh compila ui (trunk) y luego la app
```

## Convenciones
- Todo en español: nombres de módulos, funciones, comandos y mensajes.
- Una función nueva = crate en `crates/` + `src-tauri/src/comandos/<f>.rs` + `ui/src/api/<f>.rs` + `docs/comandos/<f>.md`.
- Comandos Tauri `<función>_<acción>`, `#[tauri::command(rename_all = "snake_case")]`, errores `Result<T, String>` en español.
- Nunca mantener un `Mutex` del `Estado` mientras se llama a métodos de ventana de Tauri.
- `rustfmt.toml`: `max_width = 140`.

## Comandos
```bash
rustup target add wasm32-unknown-unknown && cargo install trunk --locked   # una vez
scripts/compilar.sh [--debug]     # ui + app → target/{release,debug}/wakfu-companion
(cd ui && trunk build)            # necesario antes de cargo test: src-tauri incrusta ui/dist
cargo test                        # pruebas del back (default-members)
cargo test -p wakfu-almacen       # pruebas de un crate
scripts/lanzador-mac.sh [--debug] # macOS: compila y crea ~/Applications/Wakfu Companion.app
```
VS Code: «Run and Debug» (`.vscode/launch.json`, CodeLLDB) compila interfaz + app y abre `target/debug/wakfu-companion`; tareas en `.vscode/tasks.json`.
macOS: sin detección de «Wakfu activo» (overlay siempre visible); transparencia vía feature `macos-private-api`.
Linux necesita `webkit2gtk-4.1`, `libayatana-appindicator`; opcional `gtk-layer-shell` (feature `capa`).

## Estado
- 2026-12-07: overlay «solo para ver» por defecto (`Opciones.paso=true`, `overlay.json` con `v: 2` migra los viejos y oculta «Daño de monstruos»); en Linux `WEBKIT_DISABLE_COMPOSITING_MODE=1` contra trozos que se borran al pasar el ratón (sin verificar en Linux). Daño solo de tu equipo (`Fight::rows` + filtro por catálogo en `view.rs`).
- 2026-12-06: buscador de equipables en `ui/src/features/builds/editor/buscador/` (filtros por nivel mín./máx. y franjas, rareza, categoría, características con mínimo, orden; `Filtro.tipos` y `Filtro.minimos` en el back).
- 2026-12-06: estilo inspirado en Wakfu (petróleo + oro, versión propia) en app y overlay; navegación en 3 grupos y franja del overlay (`ui/src/app/franja.rs`). Visibilidad del overlay robusta en `src-tauri/src/primer_plano.rs` (histéresis, toques, ventanas propias). Diseños en el lienzo https://claude.ai/artifact/HUkuLJKMY6VHuxugeXciFC (incluye el buscador de equipo por características, aún sin implementar).
- 2026-12-05: se eliminó el código legado (versión Python/PyQt, app HTML y `overlay-rs/`); sigue en el historial (commit b879a67).
- Pendiente (ver hoja de ruta del README): ejecutable Windows, efectos de sublimaciones, guardar combates en BD, detector de pasadas por cliente.
- Pendiente de limpieza: módulos de `crates/combate` con nombres en inglés (data, hunt, images, model, parser, view); archivos de >500 líneas (`modelo/src/almacen.rs`, `builds/src/lib.rs`, `catalogo/src/compilar.rs`, `ui/src/app/demo.rs`, `ui/src/overlay/mod.rs`, `ui/src/features/misiones/mod.rs`).
