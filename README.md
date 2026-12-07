# Wakfu Companion

App de escritorio para Wakfu, escrita entera en Rust. Tiene dos ventanas:

1. **App compañera.** Tu roster de 2 cuentas × 6 personajes, con:
   - un **editor de builds** al estilo de Wakfuli: catálogo de objetos del juego, engarces y runas, sublimaciones, aptitudes, totales calculados y daño estimado;
   - importación de builds de Wakfuli;
   - combos, equipos y amigos;
   - un registro de mazmorras por estasis y modo, con pasadas detectadas en los logs;
   - misiones Modulox y lágrimas de Ogrest;
   - **avisos de botín**.
2. **Overlay de combate.** Una ventana transparente sobre el juego con daño, curas, armadura y tanqueo de cada combate, con detalle por hechizo y por turno. Solo se ve cuando Wakfu es la ventana activa, y se va solo a la pantalla donde está esa ventana de Wakfu.

**Avisos de botín.** Cuando cae un objeto que una de tus builds busca, te avisa encima del juego y en la app. Si ya lo tenías, te dice que está repetido y que puedes destruirlo para sacar recursos para engarces.

## Regla número uno: solo lectura

El programa **nunca escribe nada en el juego** ni en sus archivos:

- Los logs (`~/.config/zaap/gamesLogs/wakfu/logs/`) se abren solo para leer: se lee lo nuevo y se cierran enseguida, sin bloquearlos. En Windows se abren compartiendo lectura, escritura y borrado, así que el juego puede seguir escribiendo y rotando sus archivos.
- No toca el proceso, la memoria ni las ventanas del juego, y no envía teclas ni clics.
- Para saber si Wakfu está en primer plano, pregunta al sistema de ventanas cuál está activa (nombre, título y programa) y lee la línea de órdenes del programa en `/proc`. Solo lee.
- No usa la red, salvo en dos casos que pides tú:
  - `wakfu-tools descargar`: imágenes y datos públicos del juego desde el CDN de Ankama;
  - importar una build de Wakfuli: una sola petición a su API.

Lo único que guarda va a `~/.config/wakfu-overlay/` (`%APPDATA%\wakfu-overlay` en Windows):

| Archivo | Qué guarda |
|---|---|
| `companion.db` | base de datos SQLite de la app |
| `overlay.json` | disposición del overlay |
| `cazas.json` | cazas Modulox por cuenta |
| `cuentas.json` | opcional: nombres de las cuentas |

Nunca guarda nada en la carpeta del juego.

## Estructura

La arquitectura completa está en [docs/arquitectura.md](docs/arquitectura.md). Los comandos de cada función están en `docs/comandos/`.

```
crates/          BACK: lógica sin ventanas, una carpeta por función (cada una con sus pruebas)
  modelo/        tipos compartidos entre el back y la interfaz
  logs/          leer los wakfu.log (solo lectura), rotaciones, varios clientes
  combate/       parser de combate, historial, vista del overlay, caza Modulox
  botin/         detectar «Has recogido…» y compararlo con tus builds → avisos
  catalogo/      catálogo de objetos del juego (data/catalogo/) y su descarga
  builds/        cálculo de una build: características, aptitudes, runas, sublimaciones, daño
  wakfuli/       importar una build pública de Wakfuli
  almacen/       base de datos SQLite (esquema, migraciones, importación de lo antiguo)
  pasadas/       proponer pasadas de mazmorra a partir de los logs
src-tauri/       PUENTE: arranque, comandos (uno por función), ventanas, bandeja, hilos
ui/              FRONT: interfaz en Rust (Leptos → WebAssembly)
  src/api/       llamadas al back
  src/app/       marco de la app
  src/features/  una carpeta por pantalla (personajes, builds, mazmorras…)
  src/overlay/   módulos del overlay
  src/comun/     piezas reutilizables
  estilos/       CSS
tools/           CLI wakfu-tools: resumen, descargar
scripts/         compilar.sh
assets/  data/   imágenes y datos del juego (descargados una vez; uso personal)
docs/            arquitectura y comandos
design/          mockups y contratos
```

## Uso

En el escritorio y en el menú de aplicaciones está el lanzador **Wakfu Companion**. Abre la app y, con ella, el overlay:

- **Visibilidad:** el overlay solo se ve mientras Wakfu es la ventana activa; mientras editas su diseño se ve siempre.
- **Cerrar:** al cerrar la ventana de la app se cierra también el overlay.
- **Una sola copia:** si lo abres otra vez, solo vuelve al frente la app.
- **Solo para ver (por defecto):** el overlay no acepta el ratón: los clics y el paso del ratón van siempre al juego. Para moverlo o tocarlo, «Editar overlay» en la app o en la bandeja; «Overlay: interactivo» lo vuelve clicable (pestañas del medidor, detalle, clic derecho).
- **Bandeja:** desde el icono puedes abrir la app, editar el diseño del overlay, cambiar entre «solo para ver» e interactivo, cambiar de pantalla y salir.
- **Solo tu equipo:** el medidor y la pantalla de combates enseñan solo a tus personajes y sus invocaciones; el módulo «Daño de monstruos» empieza oculto (se activa al editar el diseño).
- **Primera vez:** copia tus datos de la versión anterior (`datos/*.json`) a `companion.db`.

### Compilar

Requiere Rust y, una vez, el objetivo de WebAssembly y trunk:

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
```

En Linux hacen falta además `webkit2gtk-4.1` y `libayatana-appindicator` (en CachyOS ya vienen).

```bash
scripts/compilar.sh                       # interfaz + app → target/release/wakfu-companion
cargo test                                # pruebas del back
```

### macOS

```bash
scripts/lanzador-mac.sh          # compila y crea «Wakfu Companion.app» en ~/Applications (Launchpad, Spotlight)
```

El lanzador lee las imágenes y los datos de la carpeta del proyecto: si la mueves, vuelve a ejecutarlo. Lo que
escribe el programa va a `~/Library/Logs/wakfu-companion.log`. Los logs del juego se buscan en
`~/Library/Application Support/zaap/gamesLogs/wakfu/logs`; si no están, la app abre igual, sin combates.
En macOS aún no se detecta si Wakfu está en primer plano, así que el overlay se ve siempre.

### Opciones

```bash
target/release/wakfu-companion                 # la app y el overlay
target/release/wakfu-companion --editar        # con el overlay en «Editar diseño»
target/release/wakfu-companion --solo-overlay  # solo el overlay, sin la app
target/release/wakfu-companion --solo-nuevos   # ignora lo que ya hay en los logs
target/release/wakfu-companion --log /otra/ruta/logs
WAKFU_DEBUG=1 target/release/wakfu-companion   # muestra en la terminal qué ventana está activa, etc.
```

### Herramientas

```bash
target/release/wakfu-tools resumen [--todos]                  # combates de los logs, en texto
target/release/wakfu-tools descargar                          # imágenes de clases, monstruos y objetos + catálogo
target/release/wakfu-tools descargar --solo catalogo          # solo el catálogo de objetos (data/catalogo/)
```

### Varias cuentas a la vez

Cada cliente escribe su propio `wakfu.log`: el juego rota el archivo y cada cliente sigue en el que abrió. El programa lleva cada archivo por separado:

- **Combate compartido:** si los dos clientes ven el mismo combate, cuenta una sola vez.
- **Mismo archivo:** si los dos clientes escriben en el mismo archivo, cada línea va al combate que conoce a los personajes que nombra, así que dos combates distintos no se mezclan.
- **«Todas las cuentas»:** el overlay se queda en el combate que estás viendo mientras siga vivo.
- **Botón de cuenta:** en el módulo Combate, o con clic derecho, eliges a quién seguir.
- **Caza Modulox y botín:** salen del `wakfu.log` de cada cliente, nunca del chat compartido.
- **Nombres de las cuentas (opcional):** créalos en `~/.config/wakfu-overlay/cuentas.json`:

```json
{ "Cuenta 1": ["Logolidas", "Slumrike-Tyma", "Whereiswally"], "Cuenta 2": ["Silvass", "Slumaddict", "Slumtank"] }
```

## Cómo se atribuye cada número

El log dice quién **recibe** cada golpe, pero no quién lo hizo. Se atribuye igual que en Details Wakfu y Wakfu-Companion:

1. `X lanza el hechizo Y.` convierte a X en el lanzador actual.
2. `T: -N PdV (elemento) (Fuente)`: si la fuente es un hechizo o estado que alguien aplicó antes (venenos, marcas, balizas), el daño es de quien lo aplicó. Si no, es del lanzador actual.
3. `N segundos devueltos para el siguiente turno` cierra el turno, y los efectos del turno siguiente no se asignan por error.
4. Las invocaciones (`X: Invoca un(a) Y`) suman a su invocador.
5. `-N Armadura` en un objetivo cuenta como daño del atacante y como armadura absorbida del objetivo (tanqueo).
6. Los aliados salen de las líneas `join the fight ... isControlledByAI=false`. El número `breed` de esas líneas da la clase.
7. Un turno empieza cada vez que lanza un personaje distinto. De ahí sale el **daño por turno** que se ve en el detalle de cada personaje.
8. Con dos clientes abiertos en el mismo combate, las líneas duplicadas se descartan. Si cada cliente escribe en su propio archivo, el combate repetido se oculta. Si dos clientes en combates distintos escriben en el mismo archivo, cada combate lleva su propio lanzador actual y cada línea va al combate que conoce sus nombres.

**Límites conocidos:** los glifos y otros efectos sin etiqueta en el log se atribuyen al lanzador actual o quedan como "Sin atribuir". Si el log empieza a mitad de un combate, ese combate sale sin aliados.

## Cómo se organiza el contenido del juego

**Mazmorras.** Cada pasada se registra con fecha, grupo, modo, estasis (1–10), estelas y resultado:

- **Modo:** *modulado* (competitivo) ajusta tu nivel al de la mazmorra; *normal* usa tu nivel real.
- **Estasis:** 1 Fácil, 2 Normal, 3–4 Difícil, 5–7 Muy difícil y 8–10 Extremo. Experiencia y botín en modulado: ×0,6, ×1, ×1,4, ×2,5, ×4, ×5,5, ×6, ×6,5, ×6,8 y ×7,1.
- **Botín:** desde la estasis 3 entran los legendarios, épicos y reliquias.

La tabla de progreso muestra la estasis más alta que cada grupo superó en cada mazmorra.

**Misiones Modulox.** Mod'Ule, en el Merkasako, propone cada día un jefe por tramo de nivel: 6–50, 51–95, 96–140, 141–185 y 186–230. Hay que vencerlo en modulado, y cada tramo da 2 fichas Modulox. Un tramo se desbloquea al superar su nivel máximo. La app marca qué tramos tiene abiertos cada personaje y cuenta las fichas del día y de la semana. Además puedes añadir tus propias misiones diarias, semanales o de una sola vez.

**Lágrimas de Ogrest.** Cuando el servidor calma a Ogrest (se llena la Progrest Barra), Mod'Ule ofrece desde el día siguiente hasta fin de mes la misión «Recuperación de lágrimas». Las lágrimas se cobran en el primer jefe que vences en modulado, según su nivel y la estasis. La app guarda por mes:

- si Ogrest está calmado y desde cuándo;
- tu objetivo de lágrimas;
- por personaje y día, cuántas lágrimas, en qué mazmorra y con qué estasis.

Con eso calcula qué mazmorra rinde más.

Fuente de las reglas: guías de Method Wakfu (versión 1.91 del juego). Si Ankama cambia los valores, se ajustan en el código de la pantalla correspondiente (`ui/src/features/`).

**Builds de Wakfuli.** El importador hace una sola petición a la API pública de Wakfuli, la misma que usa su página al abrir una build, y solo cuando tú lo pides. Los términos de Wakfuli prohíben el scraping a gran escala, así que el proyecto no recorre listados ni descarga el sitio. Al importar se guardan los objetos por ranura con su rareza y efectos, las sublimaciones y los totales de estadísticas del equipo. Después marcas qué piezas ya tienes. También se guarda cómo se consigue cada pieza según Wakfuli (jefe, monstruos dominantes, fabricación, fragmentos u otros), y la app lo usa para el resumen «Dónde conseguir».

**Biblioteca de builds.** Las builds se ordenan por franja de nivel de 15 en 15 (1–20, 21–35 … 231–245, igual que los objetos y las mazmorras) y por nombre. Pueden estar asignadas a un personaje o solo guardadas en la biblioteca. El «Plan de farmeo» junta lo que te falta de las builds sin completar y lo agrupa por mazmorra; avisa cuando hay legendarios, épicos o reliquias, que solo caen desde la estasis 3.

**Pasadas, equipos y misiones.** Cada pasada guarda la mazmorra, el día, los personajes que fueron (de cualquier cuenta, más amigos), el modo, la estasis y el resultado. Las misiones para las que contó las eliges tú, con sus datos: caza Modulox (franja), recuperación de lágrimas (lágrimas por personaje), farmeo, estelas o una misión propia. En cada una indicas para qué personajes cuenta. Nada se marca solo: Misiones y Lágrimas se calculan a partir de lo que registras. Los equipos son combinaciones guardadas de personajes que se eligen de un toque al registrar una pasada.

**Pasadas detectadas en los logs.** El back (`crates/pasadas`) lee los logs (solo lectura) y saca, por cada combate, quiénes fueron, contra qué monstruos y el botín que importa (lágrimas de Ogrest, fichas Modulox, cofres de mazmorra). Del chat saca las cazas Modulox («Caza de los jefes, 96 a 110», «Caza del jefe: X»), la misión Recolección de lágrimas (inicio, entregas y fin) y las subidas de nivel. En la app, en Mazmorras › Detectadas del log, el detector hace esto:
- reconoce la mazmorra por el cofre, el jefe o la familia de los monstruos;
- junta las salas seguidas del mismo equipo en una sola pasada;
- propone las misiones que encajan;
- avisa si ya la tenías registrada.

Tú confirmas o descartas cada propuesta, y al confirmar aprende el jefe. Los logs no traen fecha (se deduce de la fecha del archivo y del paso por medianoche), ni estasis, ni modo. Tampoco dicen qué personaje recibe cada mensaje de botín o de misión: con héroes se repite una vez por personaje, sin nombre.

**Caza Modulox.** Va por franjas de 15 niveles (6–20, 21–35 … 231–245), como en el juego, y se puede cazar en una franja desde su nivel mínimo.

**Catálogo de mazmorras** (`data/mazmorras.json`). 120 mazmorras con su nivel, sacadas de la lista de guías de Method Wakfu. Cada una guarda su nombre en francés, su nombre en español y de dónde sale ese nombre (`src`):
- `llave`: nombre oficial, tomado de la llave o del fragmento de llave en los datos públicos del juego (`wakfu.cdn.ankama.com/gamedata`).
- `familia`: construido con el nombre oficial en español de la familia de monstruos (enciclopedia de wakfu.com).
- `aprox`: traducción propia; cámbialo en la app por el nombre que veas en el juego.

El campo `match` lista trozos del nombre de los monstruos de esa mazmorra. Con eso la app reconoce de qué mazmorra cae una pieza: primero por los jefes que anotaste en la mazmorra, luego por familia (eligiendo la de nivel más cercano por debajo del objeto). Si un objeto trae monstruos reconocidos y un jefe desconocido, deduce que el jefe es de la misma mazmorra. Los jefes que no reconoce los asignas tú una vez y quedan anotados.

## Hoja de ruta

- [x] Todo en Rust: back por funciones, puente Tauri e interfaz Leptos; datos en SQLite
- [x] Overlay modular para varias cuentas, visible solo con Wakfu activo
- [x] Editor de builds con catálogo, engarces, aptitudes, totales y daño estimado
- [x] Avisos de botín: piezas que buscas y repetidas para engarces
- [x] Importar builds de Wakfuli por enlace
- [x] Proponer pasadas a partir de los logs, sin copiar y pegar
- [ ] Ejecutable para Windows (y detección de Wakfu activo en Windows)
- [ ] Efectos de sublimaciones y bonos de conjunto (los datos públicos no los traen)
- [ ] Que el overlay guarde cada combate terminado en la base de datos
- [ ] Detector de pasadas por cliente: hoy lee el chat compartido y puede mezclar el botín de las dos cuentas
- [ ] Detectar desde el log la estasis de cada combate
- [ ] Soporte probado para clientes en francés, inglés y portugués
