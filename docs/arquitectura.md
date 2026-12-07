# Arquitectura de Wakfu Companion

Wakfu Companion es una app de escritorio con dos ventanas:

- la **app compañera**: personajes, builds, equipos, mazmorras, misiones, lágrimas y combates;
- el **overlay de combate**: una ventana transparente encima del juego.

Todo está escrito en Rust: el back, el puente con Tauri y la interfaz (Leptos compilado a WebAssembly).

## Regla número uno

El programa **solo lee** los logs del juego (`~/.config/zaap/gamesLogs/wakfu/logs/`):

- los abre en solo lectura y los cierra enseguida;
- jamás escribe, borra ni renombra nada en la carpeta del juego;
- jamás toca el proceso, la memoria ni las ventanas del juego, ni le envía teclas o clics.

Lo propio del programa se guarda en `~/.config/wakfu-overlay/` (`%APPDATA%\wakfu-overlay` en Windows):

| Archivo | Qué guarda |
|---|---|
| `companion.db` | base de datos SQLite de la app |
| `overlay.json` | disposición del overlay |
| `cazas.json` | cazas Modulox |
| `cuentas.json` | nombres de las cuentas (opcional) |

Lo que se descarga (imágenes y datos públicos del juego) va al proyecto, a `assets/` y `data/`. Solo se descarga cuando el usuario ejecuta `wakfu-tools descargar`.

## Carpetas

```
Cargo.toml        workspace
crates/           BACK: lógica sin ventanas, una carpeta por función. Cada una con sus pruebas (tests/).
  modelo/         tipos compartidos back ↔ interfaz (solo serde; también compila a WebAssembly)
  logs/           encontrar y leer los wakfu.log (solo lectura), rotación, varios clientes, partir líneas
  combate/        parser de combate, historial, vista del overlay, caza Modulox
  botin/          detectar «Has recogido Nx Objeto .» y compararlo con las builds → avisos
  catalogo/       catálogo de objetos del juego (data/catalogo/), búsqueda; descarga de datos públicos
  builds/         cálculo de una build: características, aptitudes, runas, sublimaciones, daño estimado
  wakfuli/        importar una build pública de Wakfuli por su enlace (una petición, a petición del usuario)
  almacen/        base de datos SQLite: esquema, migraciones, guardar/leer cada cosa, importar lo antiguo
  pasadas/        proponer pasadas de mazmorra a partir de los logs (reconocer mazmorra, juntar salas)
src-tauri/        PUENTE: arranque, estado, comandos (uno por función), ventanas, bandeja, hilos
  src/main.rs     arranque y registro de comandos
  src/estado.rs   estado compartido (struct Estado)
  src/comandos/   un archivo por función: combate.rs, almacen.rs, builds.rs, catalogo.rs, botin.rs, pasadas.rs, wakfuli.rs, overlay.rs
  src/ventanas/   app.rs (ventana de la app), overlay.rs (ventana transparente, paso de clics), juego.rs (¿Wakfu activo?)
  src/hilos.rs    hilo lector de logs (combate + botín) y demás hilos
  src/protocolo.rs  esquema wo:// (imágenes de assets/, datos de data/)
  src/bandeja.rs  icono de la bandeja
ui/               FRONT: Leptos (CSR) → WebAssembly con trunk. Una sola página: ?vista=overlay dibuja el overlay
  src/api/        llamadas a los comandos y eventos del back (un archivo por función)
  src/app/        marco de la app: barra lateral, rutas
  src/features/   una carpeta por pantalla: personajes, builds, equipos, mazmorras, misiones, lagrimas, combates, avisos
  src/overlay/    módulos del overlay
  src/comun/      piezas comunes (modal, iconos, emblema de clase…)
  estilos/        CSS
tools/            CLI wakfu-tools: resumen, descargar (un archivo por subcomando)
assets/  data/    imágenes y datos (descargados una vez)
docs/             esta documentación; docs/comandos/<función>.md describe los comandos de cada función
```

## Cómo se hablan el back y la interfaz

- **Comandos** de Tauri. Se llaman `<función>_<acción>`: `almacen_listar`, `builds_calcular`, `combate_vista`…
  - Todos llevan `#[tauri::command(rename_all = "snake_case")]`, así que la interfaz pasa los argumentos en snake_case.
  - Los que pueden fallar devuelven `Result<T, String>`, con un mensaje en español para la persona.
  - Cada función documenta los suyos en `docs/comandos/<función>.md`: nombre, argumentos, respuesta y eventos.
- **Eventos** del back a la interfaz:

| Evento | Carga | Cuándo |
|---|---|---|
| `cambio` | versión (u64) | hay combates nuevos |
| `juego` | bool | Wakfu entra o sale del primer plano |
| `aviso` | `modelo::botin::Aviso` | cae un objeto que buscas |
| `datos` | nombre de la colección | algo cambió en la base de datos |
| `menu` | id | elección en la bandeja |
| `pantalla` | nombre del monitor | el overlay cambió de monitor |
| `paso` | bool | cambió «solo para ver» del overlay (el ratón va al juego) |

- **Tipos**: siempre los de `crates/modelo`. La interfaz no define sus propias copias.
- **Ventanas**: `app` (normal, al cerrarla se cierra todo) y `overlay` (transparente, siempre encima, solo visible con Wakfu activo o editando).

## Estado compartido (`src-tauri/src/estado.rs`)

```rust
pub struct Estado {
    pub combate: Mutex<wakfu_combate::Core>,          // logs + combates + cazas
    pub almacen: Mutex<wakfu_almacen::Almacen>,       // SQLite
    pub catalogo: RwLock<Option<Arc<wakfu_catalogo::Catalogo>>>,  // None si aún no se descargó
    pub botin: Mutex<wakfu_botin::Detector>,
    pub zonas: Mutex<Zonas>, pub en_juego: AtomicBool, …  // lo del overlay
    pub raiz: PathBuf,                                 // carpeta del proyecto (assets/, data/)
}
```

Nunca se tiene un `Mutex` cogido mientras se llama a métodos de ventana de Tauri desde un hilo: los comandos síncronos van por el hilo principal y se bloquea todo.

## API mínima entre crates (para que cada uno pueda trabajar por su lado)

- `wakfu_almacen::Almacen`:
  - `abrir(ruta: &Path) -> Result<Almacen, Error>`: crea el esquema si hace falta y migra.
  - `importar_json_antiguo(dir: &Path) -> Result<Resumen, Error>`: lee `~/.config/wakfu-overlay/datos/*.json`; solo se usa si la base está vacía.
  - `builds() -> Result<Vec<modelo::builds::Build>, Error>`
  - `personajes() -> Result<Vec<modelo::almacen::Personaje>, Error>`
  - `guardar_aviso(&Aviso)`, `avisos(limite) -> Vec<Aviso>`, `marcar_aviso_visto(id)`, `marcar_avisos_vistos()`
  - CRUD genérico por colección, descrito en `docs/comandos/almacen.md`.
- `wakfu_catalogo::Catalogo`:
  - `cargar(dir_data: &Path) -> Result<Catalogo, Error>`: lee `data/catalogo/`.
  - `buscar(&modelo::catalogo::Filtro) -> Vec<modelo::catalogo::ObjetoResumen>`
  - `objeto(id) -> Option<&modelo::catalogo::Objeto>`
  - `por_nombre(&str) -> Vec<&Objeto>`
- `wakfu_builds::calcular(&Build, &Catalogo) -> modelo::calculo::Totales`
- `wakfu_botin::Detector`:
  - `new()`
  - `linea(&mut self, linea: &str, referencia: DateTime<Local>, builds: &[Build], personajes: &[Personaje]) -> Option<Aviso>`
- `wakfu_wakfuli::importar(enlace: &str) -> Result<Build, Error>`
- `wakfu_pasadas::detectar(dir_logs: &Path, mazmorras: &[Mazmorra], …) -> Vec<modelo::almacen::PropuestaPasada>`

## Compilar

```bash
cd ui && trunk build --release          # interfaz → ui/dist
cargo build --release -p wakfu-companion # app (incrusta ui/dist)
cargo test                               # pruebas del back
```

`scripts/compilar.sh` hace las dos cosas.

## Estilo

- Identificadores, comentarios y textos en español. Los nombres de campos antiguos van como `#[serde(alias)]`.
- `rustfmt` con `max_width = 140` (`rustfmt.toml`). Sin `unwrap()` en caminos que dependan de datos del usuario o de archivos.
- Textos para la persona: claros, sin jerga, en español de tú.
