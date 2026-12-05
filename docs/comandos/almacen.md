# Comandos del almacén

Base de datos SQLite de la app (`~/.config/wakfu-overlay/companion.db`, `%APPDATA%\wakfu-overlay\companion.db` en Windows). Back: crate `wakfu-almacen`. Puente: `src-tauri/src/comandos/almacen.rs`.

Los comandos son **genéricos por colección**: la interfaz dice qué colección (`coleccion`) y recibe o manda documentos JSON. Cada colección tiene su tipo en `wakfu_modelo` (tabla de abajo): la interfaz deserializa la respuesta a ese tipo (`serde_json::from_value::<Personaje>(v)`) y serializa el suyo para guardarlo.

Reglas comunes:

- Los argumentos van en **snake_case** (`build_id`, no `buildId`).
- Los campos de los documentos van con los **nombres en español** del tipo (`nombre`, `nivel`, `personaje_id`…). Al **guardar** se aceptan también los nombres antiguos de la app HTML (`name`, `level`, `charId`…) y los campos desconocidos se ignoran. Al **actualizar** solo se aceptan los nombres en español: un campo desconocido es un error.
- `coleccion` acepta el nombre nuevo o el antiguo (`"personajes"` o `"chars"`).
- Todos devuelven `Result<T, String>`: si falla, la promesa se rechaza con un mensaje en español para la persona (ejemplos al final).
- Tras cada escritura el back emite el evento **`datos`** con el nombre (nuevo) de la colección, p. ej. `"pasadas"`. La interfaz vuelve a pedir esa colección con `almacen_listar`.

## Colecciones

| `coleccion` | antiguo | tipo (`wakfu_modelo::…`) | id | orden de `almacen_listar` |
|---|---|---|---|---|
| `personajes` | `chars` | `almacen::Personaje` | `c-…` | cuenta, orden, nombre |
| `builds` | `builds` | `builds::Build` | `b-…` | orden, nombre |
| `combos` | `combos` | `almacen::Combo` | `k-…` | orden, nombre |
| `equipos` | `groups` | `almacen::Equipo` (alias `Grupo`) | `g-…` | orden, nombre |
| `amigos` | `friends` | `almacen::Amigo` | `fr-…` | orden, nombre |
| `mazmorras` | `dungeons` | `almacen::Mazmorra` | `d-…` | orden, nombre |
| `pasadas` | `runs` | `almacen::Pasada` | `r-…` | fecha (más reciente primero) |
| `misiones` | `quests` | `almacen::Mision` (misiones propias) | `q-…` | orden, nombre |
| `diario` | `daily` | `almacen::Diario` | la fecha `"2026-11-11"` | fecha (más reciente primero) |
| `semanal` | `weekly` | `almacen::Semanal` | la semana ISO `"2026-W45"` | semana (más reciente primero) |
| `ogrest` | `ogrest` | `almacen::OgrestMes` | el mes `"2026-11"` | mes (más reciente primero) |
| `combates` | `fights` | `almacen::CombateGuardado` | `f<fightId>` | número (más alto primero) |
| `logs_vistos` | `logseen` | `almacen::LogVisto` | la clave de la propuesta (`"f:1568073288"`) | fecha (más reciente primero) |
| `avisos` | — | `botin::Aviso` | `a-…` | ts (más reciente primero) |

Ids: si guardas un documento sin `id` (o con `""`), el back le da uno nuevo con el prefijo de la tabla (`"r-mwd36dam0"`). En `diario`, `semanal`, `ogrest` y `combates` el id nuevo sale de los datos (la fecha, la semana, el mes o `f` + `combate_id`), así que basta con mandar `fecha`/`semana`/`mes`.

Los avisos se leen y marcan con los comandos de botín (`docs/comandos/botin.md`); aquí también se pueden listar.

### Campos de cada tipo

Entre paréntesis, el nombre antiguo que se acepta al guardar o importar. `?` = puede ser `null`.

**Personaje** (`personajes`): `id`, `nombre` (name), `clase` (cls: "Ocra", "Zurcarák"…), `nivel` u32 (level, mínimo 1), `rol` (role: uno de `ROLES` = Tanque, Curas, DPS distancia, DPS melé, Apoyo, Colocador, Otro), `cuenta` u32 (account: 1 o 2), `notas` (notes), `orden` f64 (order).

```json
{ "id": "c-logolidas", "nombre": "Logolidas", "clase": "Ocra", "nivel": 131, "rol": "DPS distancia", "cuenta": 1, "notas": "", "orden": 1.0 }
```

**Build** (`builds`): ver `crates/modelo/src/builds.rs` (`nombre`, `clase`, `nivel?`, `personaje_id?`, `estado` "Objetivo" | "En progreso" | "Completa", `url`, `notas`, `orden`, `objetivos`, `origen?`, `uuid?`, `autor?`, `version?`, `piezas`, `sublimaciones`, `totales_wakfuli`, `editor?`). Para marcar una pieza usa `almacen_pieza_tengo`.

**Combo** (`combos`): `id`, `personaje_id?` (charId), `nombre` (name), `pasos` [texto] (steps), `notas`, `origen` "manual" | "log" (source), `orden`.

```json
{ "id": "k-logo-t2", "personaje_id": "c-logolidas", "nombre": "Turno 2 del 11 nov, 03:19", "pasos": ["Tiro Preciso", "Flecha Estática", "Baliza de Contacto", "Flecha Explosiva"], "notas": "Detectado en el log", "origen": "log", "orden": 2.0 }
```

**Equipo** (`equipos`): `id`, `nombre` (name), `miembros` [texto] (members: ids de personaje; los amigos van como `"f:<id del amigo>"`), `notas`, `orden`.

```json
{ "id": "g-cuenta1", "nombre": "Cuenta 1", "miembros": ["c-logolidas", "c-slumrike-tyma", "c-whereiswally"], "notas": "", "orden": 1.0 }
```

**Amigo** (`amigos`): `id`, `nombre` (name), `clase?` (cls), `nivel?` (level), `notas`, `orden`.

```json
{ "id": "fr-popeye", "nombre": "Popeye", "clase": null, "nivel": 52, "notas": "Visto en tus logs", "orden": 1.0 }
```

**Mazmorra** (`mazmorras`): `id`, `nombre` (name, en español), `nombre_fr?` (nameFr), `origen_nombre?` (src: "llave" | "familia" | "aprox"), `nivel?` (level), `tipo` (kind: "mazmorra" | "torre" | "mision" | "evento"), `zona` (zone), `estelas` bool (steles), `jefes` [texto] (bosses; también se lee el antiguo `boss` y se añade aquí), `coincidencias` [texto] (match: trozos del nombre de sus monstruos), `catalogo` bool (catalog: viene de `data/mazmorras.json`), `notas`, `orden`.

```json
{
  "id": "d-eskualo-real", "nombre": "Mazmorra Eskualo", "nombre_fr": "La Skouale Sèche", "origen_nombre": "familia",
  "nivel": 51, "tipo": "mazmorra", "zona": "Playa Salvaje, Monte Zinit", "estelas": false,
  "jefes": ["Eskualo Real"], "coincidencias": ["eskualo"], "catalogo": true,
  "notas": "Jefe detectado en tus logs (hoy 03:19, Cuenta 1)", "orden": 15.0
}
```

**Pasada** (`pasadas`): `id`, `fecha` "AAAA-MM-DD" (date), `mazmorra_id?` (dungeonId; `null` = solo la misión), `personajes` [id] (chars), `amigos` [id] (friends), `equipo_id?` (groupId: solo pasadas muy antiguas; al importar se rellenan sus `personajes`), `misiones` [MisionPasada] (missions), `modo` "modulado" | "normal" (mode), `estasis?` 1–10 (stasis), `estelas` 0–4 (steles), `resultado` "victoria" | "derrota" (result), `notas`.

**MisionPasada** (dentro de `misiones`): `tipo` "modulox" | "lagrimas" | "propia" (antes "quest") | "farmeo" | "estelas" | "otra" (type), `franja?` (bracket: posición en `FRANJAS_MODULOX`, 0 = 6–20 … 15 = 231–245; `null` = según el nivel de la mazmorra), `lagrimas?` por personaje (tears), `mision_id?` (questId, para "propia"), `personajes?` [id] (chars: para quién cuenta; `null` = todos los de la pasada; usa `Pasada::personajes_de`).

```json
{
  "id": "r-eskualo-20261111", "fecha": "2026-11-11", "mazmorra_id": "d-eskualo-real",
  "personajes": ["c-logolidas", "c-slumrike-tyma", "c-whereiswally"], "amigos": [], "equipo_id": null,
  "misiones": [{ "tipo": "modulox", "franja": 3, "lagrimas": null, "mision_id": null, "personajes": null }],
  "modo": "modulado", "estasis": null, "estelas": 0, "resultado": "victoria",
  "notas": "Detectado en el log (03:19). Completa la estasis y el modo."
}
```

**Mision** (`misiones`, misiones propias): `id`, `nombre` (name), `frecuencia` "diaria" | "semanal" | "unica" (freq), `notas`, `hecha` {id de personaje: bool} (done: solo las de una vez), `orden`.

**Diario** (`diario`, id = fecha): `fecha` (date), `semana` (week, "2026-W45"), `jefe_modulox` {"b<franja>": id de mazmorra} (modTarget: el jefe de hoy de cada franja), `propias` {id de misión: {id de personaje: bool}} (custom: misiones propias diarias marcadas a mano), `modulox_antiguo` (modulox: marcas de una versión vieja; solo se conservan).

```json
{ "id": "2026-11-11", "fecha": "2026-11-11", "semana": "2026-W45", "jefe_modulox": {}, "propias": {},
  "modulox_antiguo": { "c-logolidas": { "b1": false }, "c-slumrike-tyma": { "b1": false } } }
```

**Semanal** (`semanal`, id = semana): `semana` (week), `propias` (custom) igual que en Diario.

**OgrestMes** (`ogrest`, id = mes): `mes` (month), `calmado` bool (calm), `desde?` "AAAA-MM-DD" (since), `objetivo` u32 (goal).

```json
{ "id": "2026-11", "mes": "2026-11", "calmado": true, "desde": "2026-11-11", "objetivo": 0 }
```

**CombateGuardado** (`combates`): `id`, `combate_id` (fightId), `numero` (n), `fecha` texto tal cual (date, "11 nov"), `hora` (time), `duracion` (dur), `enemigos` (enemies), `grupo` (group), `pestanas` (tabs) `{ dano, curas, armadura, tanqueo }`, cada una [FilaMedidor]. **FilaMedidor**: `nombre` (name), `clase` (cls), `valor` i64 (v), `turnos` (turns), `hechizos` (spells): listas `[nombre, valor, elemento, golpes, críticos]`.

```json
{
  "id": "f1568073277", "combate_id": "1568073277", "numero": 6, "fecha": "11 nov", "hora": "03:14", "duracion": "1:07",
  "enemigos": "Eskualos", "grupo": "Cuenta 1",
  "pestanas": {
    "dano": [{ "nombre": "Logolidas", "clase": "Ocra", "valor": 8615, "turnos": 2,
               "hechizos": [["Flecha Explosiva", 5957, "fuego", 4, 2], ["Flecha de Inmolación", 2171, "fuego", 4, 3]] }],
    "curas": [], "armadura": [], "tanqueo": []
  }
}
```

**LogVisto** (`logs_vistos`, id = clave de la propuesta): `estado` "confirmada" | "descartada" (status), `pasada_id?` (runId), `fecha` (date). Normalmente lo escriben los comandos de pasadas (`docs/comandos/pasadas.md`).

## Comandos

### `almacen_listar`

Todos los documentos de una colección, en el orden de la tabla.

- Argumentos: `{ "coleccion": "personajes" }`
- Respuesta: `Vec<Value>` (lista de documentos del tipo de la colección).

```json
[
  { "id": "c-logolidas", "nombre": "Logolidas", "clase": "Ocra", "nivel": 131, "rol": "DPS distancia", "cuenta": 1, "notas": "", "orden": 1.0 },
  { "id": "c-slumrike-tyma", "nombre": "Slumrike-Tyma", "clase": "Tymador", "nivel": 120, "rol": "DPS melé", "cuenta": 1, "notas": "", "orden": 2.0 }
]
```

### `almacen_obtener`

Un documento por id.

- Argumentos: `{ "coleccion": "mazmorras", "id": "d-eskualo-real" }`
- Respuesta: `Option<Value>`: el documento o `null` si no existe.

### `almacen_guardar`

Crea o **reemplaza entero** un documento.

- Argumentos: `{ "coleccion": "pasadas", "doc": { … } }`. Sin `id` (o `""`) se crea uno nuevo.
- Respuesta: `Value`, el documento tal como quedó guardado (con su `id` y lo normalizado: p. ej. `nivel` mínimo 1, `tipo` de mazmorra por defecto "mazmorra", `modo` "modulado", `resultado` "victoria", `estado` de build "Objetivo").
- Evento: `datos` con la colección.

```json
// petición
{ "coleccion": "amigos", "doc": { "nombre": "Gomezs", "nivel": 124, "clase": null, "notas": "", "orden": 2 } }
// respuesta
{ "id": "fr-mwd36dam0", "nombre": "Gomezs", "clase": null, "nivel": 124, "notas": "", "orden": 2.0 }
```

### `almacen_actualizar`

Cambia **solo algunos campos** (como el `patch`/`merge` de la app anterior): los objetos anidados se combinan campo a campo (p. ej. `propias` de `diario`); las listas y los demás valores se reemplazan enteros. Si el documento no existe, error (para crear, usa `almacen_guardar`).

- Argumentos: `{ "coleccion": "personajes", "id": "c-silvass", "cambios": { "nivel": 112 } }`
- Respuesta: `Value`, el documento entero ya guardado.
- Evento: `datos` con la colección.

```json
{ "id": "c-silvass", "nombre": "Silvass", "clase": "Aniripsa", "nivel": 112, "rol": "Curas", "cuenta": 2, "notas": "", "orden": 5.0 }
```

Ejemplos útiles:

- marcar una misión propia diaria: `almacen_actualizar { coleccion: "diario", id: "2026-11-12", cambios: { "propias": { "q-1": { "c-logolidas": true } } } }` (si el día aún no existe, primero `almacen_guardar { coleccion: "diario", doc: { "fecha": "2026-11-12", "semana": "2026-W46" } }`);
- calmar a Ogrest: `almacen_guardar { coleccion: "ogrest", doc: { "mes": "2026-11", "calmado": true, "desde": "2026-11-11", "objetivo": 300 } }`;
- asignar un jefe a una mazmorra: `almacen_actualizar { coleccion: "mazmorras", id: "d-…", cambios: { "jefes": ["Jefe A", "Jefe B"] } }` (manda la lista entera);
- cambiar el estado o el personaje de una build: `cambios: { "estado": "Completa" }`, `cambios: { "personaje_id": null }`.

### `almacen_borrar`

- Argumentos: `{ "coleccion": "pasadas", "id": "r-mwd36dam0" }`
- Respuesta: `bool`: si existía.
- Evento: `datos` con la colección (solo si existía).
- No borra en cascada: borrar un personaje no toca sus builds, pasadas ni equipos (igual que la app anterior).

### `almacen_pieza_tengo`

Marca o desmarca que ya tienes una pieza o una sublimación de una build.

- Argumentos: `{ "build_id": "b-wk1", "indice": 0, "sublimacion": false, "tengo": true }`. `indice` es la posición en `piezas` (si `sublimacion` es `false`) o en `sublimaciones` (si es `true`); es el mismo `indice`/`sublimacion` de `AvisoBuild`.
- Respuesta: `Build`, la build entera guardada.
- Evento: `datos` con `"builds"`.

### `almacen_importar_antiguo`

Importa los datos de la app anterior: un archivo por colección (`chars.json`, `builds.json`, `combos.json`, `groups.json`, `friends.json`, `dungeons.json`, `runs.json`, `quests.json`, `daily.json`, `weekly.json`, `ogrest.json`, `fights.json`, `logseen.json`), cada uno `{ id: documento }` con los nombres antiguos. **Solo con la base vacía** (los avisos no cuentan). Todo en una transacción; los documentos que no se entienden se saltan y se listan en `omitidos`. Nunca modifica los archivos antiguos.

- Argumentos: `{ "dir": null }` (por defecto `~/.config/wakfu-overlay/datos`) o `{ "dir": "/otra/carpeta" }`.
- Respuesta: `ResumenImportacion` `{ colecciones: {colección: importados}, omitidos: [texto] }`. Solo aparecen las colecciones que tenían archivo.
- Evento: `datos` por cada colección importada.

```json
{
  "colecciones": { "amigos": 4, "combates": 8, "combos": 2, "diario": 1, "equipos": 3, "mazmorras": 121, "ogrest": 1, "pasadas": 1, "personajes": 6 },
  "omitidos": []
}
```

Al arrancar, `main.rs` hace lo mismo sin que la interfaz lo pida: si la base está vacía y existe la carpeta antigua, la importa.

## Errores

Mensajes que puede devolver cualquier comando (el texto es para enseñárselo a la persona):

- `No existe la colección «personas»`
- `No encuentro «c-x» en personajes`
- `personajes no tiene el campo «level»` (al actualizar con un nombre antiguo o mal escrito)
- `No se puede cambiar el id de un documento`
- `El documento tiene que ser un objeto JSON` / `Los cambios tienen que ser un objeto JSON`
- `La build «Ocra fuego 131» no tiene la pieza número 5`
- `La base de datos ya tiene datos: solo se importa lo antiguo en una base vacía`
- `No encuentro la carpeta de datos antiguos: …`
- `Los datos no tienen el formato esperado: …` (un campo con un tipo imposible, p. ej. `"pasos": 3`)
- `La base de datos se quedó bloqueada por un error anterior. Reinicia la app.`

## Esquema SQL

Una tabla por colección (nombre = `coleccion`), columnas con el mismo nombre que los campos del tipo; las listas y mapas anidados (`piezas`, `misiones`, `pestanas`…) van como texto JSON; los bool como 0/1. Versión del esquema en `PRAGMA user_version` (ahora 1); migraciones en `crates/almacen/src/esquema.rs`. Índices: `builds(personaje_id)`, `combos(personaje_id)`, `pasadas(fecha)`, `pasadas(mazmorra_id)`, `combates(numero)`, `avisos(ts)`.

## Uso desde Rust (back)

```rust
let mut a = wakfu_almacen::Almacen::abrir(&wakfu_almacen::ruta_por_defecto())?;
let builds: Vec<Build> = a.builds()?;
let pj: Vec<Personaje> = a.personajes()?;
let p = a.guardar(&Pasada { fecha: "2026-11-12".into(), ..Default::default() })?;   // p.id = "r-…"
a.actualizar::<Personaje>("c-silvass", &json!({ "nivel": 112 }))?;
a.guardar_aviso(&aviso)?; a.avisos(50)?; a.marcar_aviso_visto("a-…")?; a.marcar_avisos_vistos()?;
```
