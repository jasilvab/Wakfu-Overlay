# Comandos del overlay y de la app

Puente: `src-tauri/src/comandos/overlay.rs` (también los `app_*`), ventanas en `src-tauri/src/ventanas/`.
Todos llevan `#[tauri::command(rename_all = "snake_case")]`: los argumentos van en snake_case.

## Ventanas

| Etiqueta | Carga | Qué es |
|---|---|---|
| `app` | `index.html` | la app compañera. Al cerrarla se cierra todo. Los enlaces http(s) externos se abren en el navegador. |
| `overlay` | `index.html?vista=overlay` (con `--editar`: `index.html?vista=overlay&editar=1`) | transparente, sin bordes, siempre encima, del tamaño de un monitor. Empieza dejando pasar todos los clics. |

El overlay solo debe dibujarse con Wakfu en primer plano (`overlay_en_juego` / evento `juego`) o editando.

El overlay **sigue a la ventana de Wakfu activa**: cuando Wakfu está en primer plano, el back mira en qué monitor
está su ventana (el que contiene su centro, por RandR) y, si no es el del overlay, lo mueve allí y emite `pantalla`.
Con varios clientes en varias pantallas, el overlay sale en la del que estés usando. Se desactiva con `--pantalla-fija`.

## Comandos

### `overlay_zonas`

Dice dónde acepta el ratón el overlay. Un hilo mira el ratón cada 35 ms y solo captura los clics encima
de un rectángulo (y con Wakfu activo).

- **Argumentos**: `{ rects: [[x, y, ancho, alto], …], todo: bool, paso: bool }` en px CSS relativos a la ventana.
  - `todo`: editando el diseño, toda la pantalla acepta el ratón.
  - `paso`: «solo para ver» (lo normal desde `v: 2` de `overlay.json`): nunca acepta el ratón (salvo con `todo`). Marca también la casilla del menú de la bandeja.
- **Respuesta**: nada.

```js
await invoke("overlay_zonas", { rects: [[20, 40, 300, 180]], todo: false, paso: false });
```

### `overlay_ajustes`

- **Argumentos**: ninguno.
- **Respuesta**: `Option<String>`: el texto JSON de `~/.config/wakfu-overlay/overlay.json`, o `null` si no existe.
  La interfaz decide su formato; el back solo lee de él la clave `"pantalla"` (nombre del monitor al arrancar).

### `overlay_guardar_ajustes`

- **Argumentos**: `{ json: String }` (texto JSON; se comprueba que sea válido).
- **Respuesta**: `Result<(), String>`. Escribe `overlay.json` de forma atómica.

```js
await invoke("overlay_guardar_ajustes", { json: JSON.stringify({ pantalla: "HDMI-1", modulos: {/*…*/} }) });
```

### `overlay_pantallas`

- **Argumentos**: ninguno.
- **Respuesta**: `Vec<Pantalla>` (`wakfu_modelo::combate::Pantalla`):

```json
[{ "nombre": "DP-1", "ancho": 2560, "alto": 1440, "actual": true }, { "nombre": "HDMI-1", "ancho": 1920, "alto": 1080, "actual": false }]
```

### `overlay_usar_pantalla`

- **Argumentos**: `{ nombre: String }` (de `overlay_pantallas`).
- **Respuesta**: `Result<(), String>` (error si no existe ese monitor). Mueve el overlay a ese monitor.
  Para recordarlo al arrancar, guarda `"pantalla"` en los ajustes con `overlay_guardar_ajustes`.

### `overlay_en_juego`

- **Argumentos**: ninguno.
- **Respuesta**: `bool`: Wakfu está en primer plano. Es `true` siempre si no se puede saber (sin X11, Windows/macOS por ahora).

El overlay no se oculta por un parpadeo: hacen falta 3 lecturas seguidas (~750 ms) fuera de Wakfu. Tampoco se
oculta si la activación cambia al tocar el overlay o con el ratón encima, ni por ventanas del propio programa
que no sean la app (menús, desplegables). Mientras se juega se vuelve a subir cada segundo por si el juego
se puso delante. La lógica está en `src-tauri/src/primer_plano.rs`.

### `overlay_menu`

Lo mismo que elegir en la bandeja «Editar diseño del overlay» o «Overlay solo para ver», desde la app.

- **Argumentos**: `{ id: "editar" | "paso" }`.
- **Respuesta**: `Result<(), String>`. Emite `menu` (carga: el id) solo al overlay.

### `overlay_paso`

- **Argumentos**: ninguno.
- **Respuesta**: `bool`: el overlay deja pasar todos los clics al juego. El evento `paso` (carga: bool) avisa cuando cambia.

### `app_registro`

- **Argumentos**: `{ msg: String }`. Lo escribe en la terminal como `[interfaz] …` (errores, comprobaciones).
- **Respuesta**: nada.

### `app_salir`

- **Argumentos**: ninguno. Cierra todo el programa.

### `app_mostrar`

- **Argumentos**: ninguno. Trae la ventana de la app al frente (por ejemplo, desde un botón del overlay).

## Eventos

| Evento | Carga | Cuándo |
|---|---|---|
| `juego` | `bool` | Wakfu entra (`true`) o sale (`false`) del primer plano |
| `menu` | `String` (id) | elección en la bandeja que debe hacer la interfaz: `"editar"` (editar diseño), `"paso"` (casilla «Overlay solo para ver»: la interfaz alterna su estado y llama a `overlay_zonas`) |
| `pantalla` | `String` (nombre del monitor) | el overlay cambió de monitor (desde la bandeja o siguiendo a Wakfu): guarda `"pantalla"` en los ajustes |

Las opciones «Abrir la app», «Pasar a la otra pantalla» y «Salir» de la bandeja las hace el back solo.

## Esquema `wo://`

Archivos del proyecto (nunca nada del juego). En Linux/macOS `wo://localhost/<ruta>`; en Windows `http://wo.localhost/<ruta>`.

| Ruta | Sale de |
|---|---|
| `img/...` | `assets/img/...` (`?trim` en un PNG recorta el borde transparente) |
| `fonts/...` | `assets/fonts/...` |
| `data/....json` | `data/...` (solo `.json`) |

## Línea de órdenes

```
wakfu-companion [--log RUTA] [--solo-nuevos] [--editar] [--solo-overlay] [--intervalo MS] [--pantalla-fija] [--wayland] [--help]
```

- `--log RUTA`: carpeta de los logs o un `wakfu.log` concreto (por defecto la del juego).
- `--solo-nuevos`: no leer los combates que ya estaban en los logs.
- `--editar`: abrir el overlay en modo edición (`&editar=1`).
- `--solo-overlay`: no abrir la ventana de la app.
- `--intervalo MS`: cada cuánto se leen los logs (300 por defecto, mínimo 100).
- `--pantalla-fija`: el overlay no sigue a la ventana de Wakfu; se queda en el monitor guardado o elegido.
- `--wayland`: no forzar `GDK_BACKEND=x11` en Wayland.
- El resumen sin ventana ahora es `wakfu-tools resumen`.

Variables: `WAKFU_OVERLAY_ROOT` (carpeta del proyecto, con `assets/` y `data/`), `WAKFU_DEBUG` (mensajes de depuración).
