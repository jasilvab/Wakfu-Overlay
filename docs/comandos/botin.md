# Avisos de botín

Back: `crates/botin` (`wakfu_botin::Detector`). Puente: `src-tauri/src/comandos/botin.rs` y el hilo lector
(`src-tauri/src/hilos.rs`). Tipos: `wakfu_modelo::botin`. Contrato: `design/contratos-builds.md`, punto 3.

## Qué hace

En cada `wakfu.log` se leen las líneas `[Información (juego)] Has recogido 1x Botas de mimut .`
(también en francés, inglés y portugués) y el nombre se compara, **sin tildes ni mayúsculas** (y con los
espacios juntos), con `piezas[].nombre` y `sublimaciones[].nombre` de las builds activas
(`Build::activa()`: estado distinto de `"Completa"`):

- alguna build lo busca (`tengo: false`) → aviso `"necesitas"`;
- si no, alguna build ya lo tiene → aviso `"repetido"` (puedes destruirlo para recursos de engarces);
- ninguna build lo lleva → nada.

`builds` del aviso lleva **todas** las builds activas que tienen ese objeto: primero las que lo buscan
(`tengo: false`), después las que ya lo tienen. El log no dice la rareza: `rareza` es la que busca cada build.

**Solo líneas nuevas**: nunca se avisa de lo que ya estaba escrito en los logs al abrir el programa.
`wakfu_logs::LogWatcher` recuerda el tamaño de cada archivo la primera vez que lo ve y marca como viejas
las líneas de antes (`Batch::viejas`); `wakfu_combate::Core::poll_lineas()` devuelve en `info_nuevas` solo
las líneas nuevas del canal `[Información (juego)]`, y el hilo lector solo pasa esas al detector. Los
archivos que aparecen después (rotación del log) son nuevos desde el principio.

**Héroes**: con varios personajes en un cliente la misma línea sale repetida (misma hora y texto). El
detector no repite el aviso si ya avisó del mismo objeto y cantidad con una hora a menos de 2 s.

## API del crate

```rust
let mut d = wakfu_botin::Detector::new();
// referencia: fecha de modificación del archivo (para poner fecha a la hora de la línea)
// personajes: pares (id, nombre) para rellenar `personaje` de cada build
let aviso: Option<Aviso> = d.linea(&linea, referencia, &builds, &personajes);
```

- `personajes` es `&[(String /* id */, String /* nombre */)]` porque `modelo::almacen::Personaje` se
  definió a la vez en otro crate. En el puente se convierte con
  `personajes.into_iter().map(|p| (p.id, p.nombre)).collect()` (`builds_y_personajes` en `hilos.rs`).
- `Detector::parece_botin(&linea)` dice si una línea es una recogida (para no pedir las builds en balde).
- `wakfu_botin::normalizar(&str)` es la comparación de nombres (sin tildes, minúsculas, espacios juntos, `’` → `'`).

## Formato de un aviso (`wakfu_modelo::botin::Aviso`)

```json
{
  "id": "a-1731391234567-3",
  "ts": 1731391234,
  "hora": "03:19:45",
  "objeto": "Botas de mimut",
  "cantidad": 1,
  "tipo": "necesitas",
  "builds": [
    { "build_id": "b-1", "build": "Ocra fuego 140", "personaje": "Logolidas", "ranura": "Botas",
      "rareza": "MYTHIC", "tengo": false, "indice": 4, "sublimacion": false }
  ],
  "visto": false
}
```

- `tipo`: `"necesitas"` | `"repetido"`.
- `ranura`: `ranura_nombre` de la pieza (o su clave si no tiene nombre); `"Sublimación"` para sublimaciones.
- `indice`: posición en `piezas` (o en `sublimaciones` si `sublimacion: true`) de esa build: con él la app
  marca la pieza como conseguida (`tengo: true`) con los comandos del almacén.
- `personaje`: nombre del personaje de la build, o `null`.

## Comandos

Todos llevan `#[tauri::command(rename_all = "snake_case")]`.

### `botin_avisos`

- **Argumentos**: ninguno.
- **Respuesta**: `Result<Vec<Aviso>, String>`: los últimos 50, el más nuevo primero.

```js
const avisos = await invoke("botin_avisos");
```

### `botin_visto`

- **Argumentos**: `{ id: String }`.
- **Respuesta**: `Result<(), String>` (error si el aviso ya no existe). Emite `datos` con `"avisos"`.

```js
await invoke("botin_visto", { id: aviso.id });
```

### `botin_vistos`

- **Argumentos**: ninguno. Marca todos como vistos.
- **Respuesta**: `Result<(), String>`. Emite `datos` con `"avisos"`.

## Eventos

| Evento | Carga | Cuándo |
|---|---|---|
| `aviso` | `Aviso` | cae un objeto que alguna build lleva (a todas las ventanas: el overlay lo enseña un rato, la app lo lista) |
| `datos` | `"avisos"` | hay un aviso nuevo o se marcó alguno como visto: vuelve a pedir `botin_avisos` |

## Dónde se guardan

En la base de datos de la app (`wakfu_almacen::Almacen::guardar_aviso`, `avisos`, `marcar_aviso_visto`,
`marcar_avisos_vistos`). Hasta que se conecte el almacén (TODO de integración en `src-tauri/src/estado.rs`),
un almacén provisional los guarda solo en memoria y lee las builds y personajes, en solo lectura, de
`~/.config/wakfu-overlay/datos/builds.json` y `chars.json` (la versión anterior de la app).
