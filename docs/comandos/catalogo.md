# Comandos del catálogo (`catalogo_*`)

Catálogo de objetos del juego: objetos, tipos, características, ranuras, runas y sublimaciones.
Archivo de los comandos: `src-tauri/src/comandos/catalogo.rs`. Tipos: `wakfu_modelo::catalogo`.

El catálogo sale de los datos públicos del juego y se guarda en `data/catalogo/catalogo.json`
(JSON compacto, ~1,6 MB, 7929 objetos en la versión 1.93.1.62). Solo se descarga cuando la persona
ejecuta `wakfu-tools descargar --solo catalogo`. Mientras no exista, `Estado.catalogo` es `None`:
los comandos que lo necesitan devuelven el error
`"Aún no tienes el catálogo de objetos. Descárgalo con «wakfu-tools descargar --solo catalogo»."`.

Todos llevan `#[tauri::command(rename_all = "snake_case")]`: los argumentos van en snake_case.
Las imágenes: objeto → `wo://localhost/img/objetos/<gfx>.png` (Windows: `http://wo.localhost/img/...`).

| Comando | Argumentos | Respuesta | Sin catálogo |
|---|---|---|---|
| `catalogo_estado` | — | `EstadoCatalogo` | `{ "hay": false, … }` |
| `catalogo_recargar` | — | `Result<EstadoCatalogo, String>` | error |
| `catalogo_buscar` | `filtro: Filtro` | `Result<Vec<ObjetoResumen>, String>` | error |
| `catalogo_objeto` | `id: u32` | `Result<Option<Objeto>, String>` | error |
| `catalogo_por_nombre` | `nombre: String` | `Result<Vec<Objeto>, String>` | error |
| `catalogo_ranuras` | — | `Vec<Ranura>` | funciona (lista fija) |
| `catalogo_tipos` | — | `Result<Vec<Tipo>, String>` | error |
| `catalogo_stats` | — | `Vec<Stat>` | funciona (lista fija) |
| `catalogo_runas` | — | `Result<Vec<Runa>, String>` | error |
| `catalogo_niveles_runa` | — | `Result<Vec<u32>, String>` | error |
| `catalogo_sublimaciones` | — | `Result<Vec<SublimacionCatalogo>, String>` | error |

No emiten eventos.

## `catalogo_estado`

¿Hay catálogo y de qué versión?

```json
{ "hay": true, "version": "1.93.1.62", "generado": "2026-11-12", "objetos": 7929, "runas": 17, "sublimaciones": 477 }
```

Sin catálogo: `{ "hay": false, "version": null, "generado": null, "objetos": 0, "runas": 0, "sublimaciones": 0 }`.

## `catalogo_recargar`

Vuelve a leer `data/catalogo/catalogo.json` (por ejemplo después de descargar una versión nueva) y lo
pone en `Estado.catalogo`. Devuelve el `EstadoCatalogo` nuevo o un error en español.

## `catalogo_buscar { filtro }`

`Filtro` (todos los campos son opcionales; el filtro vacío `{}` devuelve los 200 primeros por nivel):

| Campo | Tipo | Qué hace |
|---|---|---|
| `texto` | string | todas las palabras deben estar en el nombre, sin distinguir tildes ni mayúsculas («mimut» encuentra «Botas de mimut» y «Mimutas») |
| `ranura` | string \| null | solo los que van en esa ranura (`"LEGS"`, `"LEFT_HAND"`…) |
| `tipo` | u32 \| null | solo ese tipo de objeto (ver `catalogo_tipos`) |
| `tipos` | u32[] | solo esos tipos (cualquiera de ellos); vacío = todos. Si va con `tipo`, se cumplen los dos |
| `nivel_min`, `nivel_max` | u32 \| null | rango de nivel, ambos incluidos |
| `rarezas` | string[] | `COMMON`, `UNCOMMON`, `RARE`, `MYTHIC`, `LEGENDARY`, `RELIC`, `SOUVENIR`, `EPIC` (acepta también `MYTHICAL` y `MEMORY` de Wakfuli); vacío = todas |
| `con_stat` | string[] | deben tener todas esas características con valor > 0 (claves de `catalogo_stats`) |
| `minimos` | `{ stat, min }[]` | valor mínimo de cada característica (`[{ "stat": "dom_fuego", "min": 300 }]`); cuenta igual que `con_stat` (ver `estricto`) |
| `estricto` | bool | vale para `con_stat` y `minimos`: con `estricto: false` (por defecto), `"dom_fuego"` cuenta también el Dominio elemental y el «en N elementos» (y lo mismo con `res_<elemento>`); con `true`, solo el dominio de fuego propio |
| `orden` | `"nivel"` \| `"nombre"` \| `{ "stat": "<clave>" }` | por defecto `"nivel"`; por característica usa el mismo valor amplio de arriba |
| `descendente` | bool | de mayor a menor |
| `limite` | usize \| null | máximo de resultados (por defecto 200) |
| `incluir_ocultos` | bool | incluir los objetos que el juego oculta de su enciclopedia (de evento, de prueba…) |

Ejemplo: botas con «mimut» en el nombre.

```json
{ "filtro": { "texto": "mimut", "ranura": "LEGS", "limite": 2 } }
```

Respuesta (`ObjetoResumen[]`; `valor_orden` solo se rellena al ordenar por característica):

```json
[
  { "id": 16027, "nombre": "Mimutas", "nivel": 101, "rareza": "RARE", "tipo": 119, "tipo_nombre": "Botas", "ranuras": ["LEGS"], "gfx": 11916027,
    "efectos": [ { "stat": "pm", "valor": 1 }, { "stat": "pv", "valor": 90 }, { "stat": "placaje", "valor": 20 }, { "stat": "anticipacion", "valor": 2 },
                 { "stat": "dom_elem_aleatorio", "valor": 26, "elementos": 1 }, { "stat": "dom_mele", "valor": 6 }, { "stat": "res_elemental", "valor": 15 } ],
    "valor_orden": null },
  { "id": 15948, "nombre": "Botas de mimut", "nivel": 104, "rareza": "RARE", "tipo": 119, "tipo_nombre": "Botas", "ranuras": ["LEGS"], "gfx": 11915948,
    "efectos": [ { "stat": "pm", "valor": 1 }, { "stat": "pv", "valor": 81 }, { "stat": "placaje", "valor": 18 }, { "stat": "anticipacion", "valor": 2 },
                 { "stat": "dom_elem_aleatorio", "valor": 23, "elementos": 1 }, { "stat": "dom_distancia", "valor": 12 }, { "stat": "res_elemental", "valor": 18 } ],
    "valor_orden": null }
]
```

Más ejemplos de filtro:

```jsonc
// botas de nivel 50
{ "filtro": { "ranura": "LEGS", "nivel_min": 50, "nivel_max": 50 } }
// objetos con dominio de fuego propio, del que más tiene al que menos
{ "filtro": { "con_stat": ["dom_fuego"], "estricto": true, "orden": { "stat": "dom_fuego" }, "descendente": true, "limite": 3 } }
// → Garras de Ignemikhal (200) valor_orden 322, Garras de Ignemikhal (200) 266, Escaramosca (mascota) 106
// anillos legendarios o reliquia entre 180 y 200 ordenados por PdV
{ "filtro": { "ranura": "LEFT_HAND", "nivel_min": 180, "nivel_max": 200, "rarezas": ["LEGENDARY", "RELIC"], "orden": { "stat": "pv" }, "descendente": true } }
```

### Efectos (`Efecto`)

`{ "stat": "<clave>", "valor": i32, "elementos"?: u32 }`. Los valores ya están calculados al nivel del objeto.
`dom_elem_aleatorio` / `res_elem_aleatorio` son los «N Dominio / Resistencia en `elementos` elementos» (a elegir
en la build, `Pieza.elementos`). Las mascotas, monturas y objetos que crecen con su nivel (`escala: true`) vienen
calculados a nivel 50.

## `catalogo_objeto { id }`

```json
{ "id": 31523 }
```

```json
{ "id": 31523, "nombre": "Hoja de Toross", "nivel": 230, "rareza": "RELIC", "tipo": 223, "gfx": 22331523, "conjunto": null,
  "efectos": [ { "stat": "pa", "valor": 2 }, { "stat": "pm", "valor": 1 }, { "stat": "pw", "valor": -3 }, { "stat": "pv", "valor": 750 },
               { "stat": "esquiva", "valor": 250 }, { "stat": "dom_elem_aleatorio", "valor": 800, "elementos": 2 },
               { "stat": "res_fuego", "valor": 60 }, { "stat": "res_tierra", "valor": 60 } ],
  "textos": [], "engarces_max": 4, "escala": false, "oculto": false }
```

`textos`: efectos que no son una característica, en español («10% de cantidad recolectada en Minero»,
«Emblema de yopuka (nivel 1)»). `null` si no existe ese id.

## `catalogo_por_nombre { nombre }`

Objetos con ese nombre exacto (sin tildes ni mayúsculas). Puede devolver varios: el mismo objeto en
varias rarezas o niveles (`"Botas de mimut"` → ids 15948 raro nv. 104, 23267 mítico nv. 107…).
Devuelve `Objeto[]` (mismo formato que `catalogo_objeto`).

## `catalogo_ranuras`

Ranuras del personaje en el orden en que se dibujan (`Ranura[]`):

```json
[ { "clave": "HEAD", "nombre": "Casco" }, { "clave": "NECK", "nombre": "Amuleto" }, { "clave": "CHEST", "nombre": "Coraza" },
  { "clave": "LEFT_HAND", "nombre": "Anillo izq." }, { "clave": "RIGHT_HAND", "nombre": "Anillo der." }, { "clave": "LEGS", "nombre": "Botas" },
  { "clave": "BACK", "nombre": "Capa" }, { "clave": "SHOULDERS", "nombre": "Hombreras" }, { "clave": "BELT", "nombre": "Cinturón" },
  { "clave": "FIRST_WEAPON", "nombre": "Arma" }, { "clave": "SECOND_WEAPON", "nombre": "Segunda mano" }, { "clave": "ACCESSORY", "nombre": "Emblema" },
  { "clave": "PET", "nombre": "Mascota" }, { "clave": "COSTUME", "nombre": "Traje" }, { "clave": "MOUNT", "nombre": "Montura" } ]
```

## `catalogo_tipos`

`Tipo[]` ordenados por nombre. `dos_manos: true` = arma de dos manos (bloquea `SECOND_WEAPON`).
Los anillos (`103`) van en `LEFT_HAND` y `RIGHT_HAND`.

```json
[ { "id": 115, "nombre": "Aguja (Una mano)", "ranuras": ["FIRST_WEAPON"], "dos_manos": false },
  { "id": 101, "nombre": "Hacha (Dos manos)", "ranuras": ["FIRST_WEAPON"], "dos_manos": true } ]
```

## `catalogo_stats`

Todas las características que puede haber en efectos y totales, en su orden de dibujo (`Stat[]`).
`pct: true` → se dibuja con «%». Lista completa de claves (los nombres de las de objetos salen de `actions.json`):

`pv`, `pa`, `pm`, `pw`, `alcance`, `control`, `dom_elemental`, `dom_fuego`, `dom_agua`, `dom_tierra`, `dom_aire`,
`dom_elem_aleatorio`, `dom_mele`, `dom_distancia`, `dom_berserker`, `dom_critico`, `dom_espalda`, `dom_cura`,
`dom_objetivo_unico`, `dom_zona`, `golpe_critico`%, `anticipacion`%, `danios_infligidos`%, `curas_realizadas`%,
`curas_recibidas`%, `res_elemental`, `res_fuego`, `res_agua`, `res_tierra`, `res_aire`, `res_elem_aleatorio`,
`res_critica`, `res_espalda`, `res_fuego_pct`%, `res_agua_pct`%, `res_tierra_pct`%, `res_aire_pct`%, `iniciativa`,
`placaje`, `esquiva`, `voluntad`, `armadura_dada`%, `armadura_recibida`%, `pct_pv`%, `pct_armadura`%, `barrera`,
`sabiduria`, `prospeccion`.

```json
[ { "clave": "pv", "nombre": "PdV", "pct": false }, { "clave": "golpe_critico", "nombre": "Golpe crítico", "pct": true } ]
```

## `catalogo_runas`

`Runa[]` (17). `color`: `"R"` rojo, `"V"` verde, `"A"` azul. `valores[n-1]` = valor al nivel de runa `n` (1…11).
`doble`: ranuras donde el valor se duplica.

```json
{ "id": 27097, "nombre": "Dominio de melé", "stat": "dom_mele", "color": "R",
  "valores": [1, 3, 4, 6, 7, 10, 15, 19, 24, 30, 33], "doble": ["HEAD", "BACK"], "gfx": 81127095 }
```

## `catalogo_niveles_runa`

Nivel mínimo de la pieza para cada nivel de runa: `[0, 36, 51, 66, 81, 96, 126, 141, 171, 186, 216]`
(una pieza de nivel 104 admite runas hasta nivel 6).

## `catalogo_sublimaciones`

`SublimacionCatalogo[]` (477). `engarces`: colores que pide, seguidos y en orden, en una pieza
(`"AAV"` = azul-azul-verde; un engarce blanco `B` vale por cualquiera). Las épicas y de reliquia no piden
engarces (`engarces: ""`, `epica`/`reliquia: true`; una de cada por build). Los datos públicos no traen
los efectos de la sublimación: solo el estado que aplica y su nivel (`texto`).

```json
{ "id": 31650, "nombre": "Congelación III", "rareza": "LEGENDARY", "gfx": 81227111, "engarces": "AAV",
  "epica": false, "reliquia": false, "estado": 8519, "nivel": 3, "texto": "Congelación (nivel 3)" }
```
