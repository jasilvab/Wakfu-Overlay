# Comandos del cálculo de builds (`builds_*`)

Calculan una build tal como está en el editor: características finales con su desglose, puntos de
aptitud, avisos de validación y daño estimado. **No guardan nada** (guardar es de `almacen_*`).
Archivo: `src-tauri/src/comandos/builds.rs`. Lógica: `crates/builds` (`wakfu_builds`).
Tipos: `wakfu_modelo::builds::Build` (entrada) y `wakfu_modelo::calculo` (salida).

Si hay catálogo, cada pieza se busca por `id` (o, si no tiene, por nombre + nivel + rareza) y se usan
sus efectos. Si no lo hay, se usan los efectos en texto de la pieza (`efectos`, los de Wakfuli:
`" 1 PA"`, `"350 Dominio en 2 elementos"`…), sin runas ni comprobaciones de ranura.

| Comando | Argumentos | Respuesta |
|---|---|---|
| `builds_calcular` | `build: Build` | `Totales` |
| `builds_validar` | `build: Build` | `Vec<AvisoValidacion>` |
| `builds_danio` | `build: Build, hechizo: Hechizo` | `Danio` |
| `builds_aptitudes` | — | `Vec<DefAptitud>` |
| `builds_limites_aptitudes` | `nivel: Option<u32>` | `Vec<RamaAptitudes>` |

Ninguno falla (no devuelven `Result`) ni emite eventos.

## Lo que usa de la build

- `nivel` (si falta, 245), `clase` (el Xelor empieza con 12 PW).
- `piezas[]`: `ranura`, `id` (o `nombre` + `nivel` + `rareza`), `elementos` (para los «en N elementos»), `engarces`.
- `sublimaciones[]`: `id` o `nombre` (solo para validar: épicas, de reliquia y engarces).
- `editor.aptitudes`: `"rama.caracteristica"` → puntos (claves abajo).
- `editor.elemento`: elemento principal (`"fuego"`, `"agua"`, `"tierra"`, `"aire"`); rellena los «en N elementos»
  sin elegir y es el elemento por defecto del daño.
- `editor.opciones["sublimaciones"]`: `{ "<stat>": valor, … }` con lo que dan tus sublimaciones en
  características (los datos públicos no traen sus efectos). Va a la columna `sublimaciones`.

### Engarces (`Pieza.engarces[]`)

`{ "color": "R" | "V" | "A" | "B", "runa": <id de catalogo_runas> | null, "nivel": 1…11 }`.
El valor es `runa.valores[nivel-1]`, ×2 si la ranura de la pieza está en `runa.doble`. El nivel se
limita al máximo de la pieza (`catalogo_niveles_runa`); `nivel: 0` = el máximo de la pieza.

### Elementos de los «en N elementos»

Se usan los de `Pieza.elementos` (en orden); si faltan, el `editor.elemento` y luego fuego, agua,
tierra, aire. `Totales.elementos` dice cuáles se usaron en cada ranura.

## Claves de aptitudes (`editor.aptitudes`)

Puntos por rama: Intelecto, Fuerza, Agilidad y Suerte `ceil(nivel / 4)` cada una (62 a nivel 245);
Mayor `floor((nivel + 25) / 50)` (5 a nivel 245).

| clave | cada punto | máx. |
|---|---|---|
| `intelecto.pct_pv` | +4 % de PdV | — |
| `intelecto.res_elemental` | +10 Resistencia elemental | 10 |
| `intelecto.barrera` | +1 nivel de Barrera | 10 |
| `intelecto.curas_recibidas` | +6 % de Curas recibidas | 5 |
| `intelecto.pct_armadura` | +4 % de los PdV en armadura | 10 |
| `fuerza.dom_elemental` | +5 Dominio elemental | — |
| `fuerza.dom_mele` | +8 Dominio de melé | 40 |
| `fuerza.dom_distancia` | +8 Dominio distancia | 40 |
| `fuerza.pv` | +20 PdV | — |
| `agilidad.placaje` | +6 Placaje | — |
| `agilidad.esquiva` | +6 Esquiva | — |
| `agilidad.iniciativa` | +4 Iniciativa | 20 |
| `agilidad.placaje_esquiva` | +4 Placaje y +4 Esquiva | — |
| `agilidad.voluntad` | +1 Voluntad | 20 |
| `suerte.golpe_critico` | +1 % Golpe crítico | 20 |
| `suerte.anticipacion` | +1 % Anticipación | 20 |
| `suerte.dom_critico` | +4 Dominio crítico | — |
| `suerte.dom_espalda` | +6 Dominio espalda | — |
| `suerte.dom_berserker` | +8 Dominio berserker | — |
| `suerte.dom_cura` | +6 Dominio cura | — |
| `suerte.res_espalda` | +4 Resistencia por la espalda | 20 |
| `suerte.res_critica` | +4 Resistencia crítica | 20 |
| `mayor.pa` | +1 PA | 1 |
| `mayor.pm_dominio` | +1 PM y +20 Dominio elemental | 1 |
| `mayor.alcance_dominio` | +1 Alcance y +40 Dominio elemental | 1 |
| `mayor.pw` | +2 PW | 1 |
| `mayor.control_dominio` | +2 Control y +40 Dominio elemental | 1 |
| `mayor.danios_infligidos` | +10 % Daños infligidos | 1 |
| `mayor.res_elemental` | +50 Resistencia elemental | 1 |

## `builds_calcular { build }`

Ejemplo (Yopuka 245 con un casco y dos aptitudes; JSON de `Build` con sus nombres de campo en español):

```json
{ "build": {
    "nombre": "Yopuka fuego", "clase": "Yopuka", "nivel": 245,
    "piezas": [ { "ranura": "HEAD", "id": 32107, "elementos": ["fuego", "agua"],
                  "engarces": [ { "color": "R", "runa": 27097, "nivel": 11 } ] } ],
    "editor": { "aptitudes": { "fuerza.dom_elemental": 30, "mayor.pa": 1 }, "elemento": "fuego" } } }
```

Respuesta `Totales` (recortada):

```jsonc
{
  "nivel": 245,
  "stats": [
    { "clave": "pv", "nombre": "PdV", "pct": false, "total": 3414, "derivado": false,
      "desglose": { "base": 2500, "aptitudes": 0, "equipo": 914, "runas": 0, "sublimaciones": 0, "conjuntos": 0 } },
    { "clave": "pa", "nombre": "PA", "pct": false, "total": 8, "derivado": false,
      "desglose": { "base": 6, "aptitudes": 1, "equipo": 1, "runas": 0, "sublimaciones": 0, "conjuntos": 0 } },
    { "clave": "dom_elemental", "nombre": "Dominio elemental", "pct": false, "total": 150, "derivado": false,
      "desglose": { "base": 0, "aptitudes": 150, "equipo": 0, "runas": 0, "sublimaciones": 0, "conjuntos": 0 } },
    // dominio de un elemento = elemental + el propio + los «en N elementos» asignados
    { "clave": "dom_fuego", "nombre": "Dominio de fuego", "pct": false, "total": 500, "derivado": false,
      "desglose": { "base": 0, "aptitudes": 150, "equipo": 350, "runas": 0, "sublimaciones": 0, "conjuntos": 0 } },
    // runa de melé de nivel 11 (33) doblada en el casco = 66
    { "clave": "dom_mele", "nombre": "Dominio de melé", "pct": false, "total": 396, "derivado": false,
      "desglose": { "base": 0, "aptitudes": 0, "equipo": 330, "runas": 66, "sublimaciones": 0, "conjuntos": 0 } },
    { "clave": "res_fuego", "nombre": "Resistencia al fuego", "pct": false, "total": 45, "derivado": false, "desglose": { "equipo": 45, "…": 0 } },
    // % de resistencia: floor((1 − 0,8^(45/100)) × 100) = 9, como mucho 90; desglose vacío
    { "clave": "res_fuego_pct", "nombre": "Resistencia al fuego (%)", "pct": true, "total": 9, "derivado": true,
      "desglose": { "base": 0, "aptitudes": 0, "equipo": 0, "runas": 0, "sublimaciones": 0, "conjuntos": 0 } }
    // …
  ],
  "aptitudes": [
    { "rama": "intelecto", "nombre": "Intelecto", "usados": 0, "limite": 62 },
    { "rama": "fuerza", "nombre": "Fuerza", "usados": 30, "limite": 62 },
    { "rama": "agilidad", "nombre": "Agilidad", "usados": 0, "limite": 62 },
    { "rama": "suerte", "nombre": "Suerte", "usados": 0, "limite": 62 },
    { "rama": "mayor", "nombre": "Mayor", "usados": 1, "limite": 5 }
  ],
  "avisos": [],
  "elementos": [ ["HEAD", ["fuego", "agua"]] ]
}
```

Notas sobre `stats`:

- Orden: el de `catalogo_stats`. Salen siempre `pv`, `pa`, `pm`, `pw`, `golpe_critico`, `dom_<elemento>`,
  `res_<elemento>` y `res_<elemento>_pct`; el resto solo si no es 0. No salen `dom_elem_aleatorio` ni
  `res_elem_aleatorio` (ya repartidos en los elementos).
- `total` = suma del desglose con topes: PW ≤ 20, golpe crítico entre −10 y 100, anticipación ≤ 100,
  resistencia % ≤ 90.
- PdV = `floor((base + planos) × (1 + pct_pv/100))`; lo que suma el % va a `aptitudes`.
- `base`: PdV 50 + 10 × nivel, 6 PA, 3 PM, 6 PW (12 Xelor), 3 % crítico.
- `conjuntos` siempre 0 (los datos públicos no traen bonos de conjunto).
- `barrera` es el número de puntos (su efecto depende del nivel y no se calcula).

## `builds_validar { build }`

Solo los avisos (los mismos que `Totales.avisos`). `AvisoValidacion`:

```json
{ "gravedad": "error", "codigo": "nivel_pieza", "ranura": "LEGS",
  "texto": "Botas de nivel 200 es de nivel 200 y el personaje es de nivel 150: no te la puedes equipar." }
```

`gravedad`: `"error"` (no se puede llevar así), `"aviso"` (probable descuido), `"info"`.

| código | gravedad | cuándo |
|---|---|---|
| `nivel_pieza` | error | pieza de nivel mayor que el personaje |
| `dos_reliquias` / `dos_epicos` | error | más de un objeto RELIC / EPIC |
| `anillo_repetido` | error | los dos anillos son el mismo objeto |
| `dos_manos` | error | arma de dos manos y algo en la segunda mano (la copia que pone Wakfuli no cuenta) |
| `ranura_incorrecta` | error | la pieza no va en esa ranura según su tipo (con catálogo) |
| `ranura_repetida` | error | dos piezas en la misma ranura |
| `engarces_max` | error | más engarces de los que admite la pieza |
| `runa_nivel` | error | runa de nivel mayor que el que admite la pieza (se cuenta al máximo) |
| `runa_color` | error | la runa no es del color del engarce (el blanco vale por cualquiera) |
| `runa_desconocida` | aviso | id de runa que no está en el catálogo |
| `aptitudes_rama` | error | más puntos en una rama de los que da el nivel |
| `aptitudes_max` | error | más puntos en una aptitud que su máximo |
| `aptitud_desconocida` | aviso | clave de aptitud que no existe (no se cuenta) |
| `elementos_sin_elegir` | info | una pieza con «en N elementos» tiene menos de N elegidos |
| `sin_catalogo` | info | la pieza no está en el catálogo (se usan sus efectos en texto) |
| `sublimacion_engarces` | aviso | ninguna pieza tiene los engarces que pide una sublimación (solo si la build tiene engarces) |
| `sublimaciones_epicas` / `sublimaciones_reliquia` | error | más de una sublimación épica / de reliquia |

## `builds_danio { build, hechizo }`

Daño estimado de un hechizo. La base la pone la persona (el catálogo no trae hechizos).

`Hechizo` (todo opcional salvo `base`):

| Campo | Tipo | Qué es |
|---|---|---|
| `base` | f64 | daño base sin crítico, el de la descripción del hechizo |
| `base_critico` | f64 \| null | daño base en crítico; si falta, `base × 1,25` |
| `elemento` | string | `"fuego"`…; vacío = `editor.elemento` o, si no, el elemento con más dominio |
| `alcance` | `"mele"` \| `"distancia"` | melé (1–2 casillas) o distancia (3+) |
| `espalda` / `lado` | bool | ×1,25 y + Dominio espalda / ×1,10 |
| `berserker` | bool | estás a ≤ 50 % de PdV: + Dominio berserker |
| `zona` | bool | hechizo de zona (+ Dominio zona) en vez de objetivo único (+ Dominio objetivo único) |
| `resistencia_objetivo` | f64 | resistencia del objetivo en % (tope 90) |
| `danios_extra` | f64 | % de daños infligidos que no salen en la build (estados, pasivas…) |

Fórmula (guía de fórmulas de WakfuCalc, sin barrera, anticipación ni daño fijo):

```
normal  = floor(base         × (1 + dominios/100)                   × posición × (1 + DI/100) × (1 − res/100))
crítico = floor(base_crítico × (1 + (dominios + Dominio crítico)/100) × posición × (1 + DI/100) × (1 − res/100))
medio   = normal × (1 − p) + crítico × p      (p = golpe crítico / 100)
```

dominios = dominio del elemento (ya con el elemental) + melé o distancia + objetivo único o zona
(+ berserker, + espalda). DI = daños infligidos de la build + `danios_extra` (si baja de −50 se queda en −50).

```json
{ "build": { "…": "la misma de builds_calcular" },
  "hechizo": { "base": 50, "elemento": "fuego", "alcance": "mele", "resistencia_objetivo": 30 } }
```

```json
{ "normal": 348.0, "critico": 435.0, "medio": 351.5, "prob_critico": 0.04, "dominio": 896, "dominio_critico": 896, "danios_infligidos": 0.0,
  "pasos": [
    "Dominios: 500 de fuego + 396 de melé = 896 (en crítico, + 0 de Dominio crítico = 896).",
    "Normal: 50 × (1 + 896/100) × 1 (posición) × (1 + 0/100) (daños infligidos) × (1 − 30/100) (resistencia) = 348.",
    "Crítico: 62.5 × (1 + 896/100) × 1 × (1 + 0/100) × (1 − 30/100) = 435.",
    "Media con 4 % de crítico: 348 × 0.96 + 435 × 0.04 = 351.5."
  ] }
```

## `builds_aptitudes`

Definiciones para dibujar el editor de aptitudes (`DefAptitud[]`, en el orden de la tabla de arriba):

```json
[ { "clave": "intelecto.pct_pv", "rama": "intelecto", "nombre": "% de PdV", "efecto": "+4 % de PdV", "max": null },
  { "clave": "intelecto.res_elemental", "rama": "intelecto", "nombre": "Resistencia elemental", "efecto": "+10 Resistencia elemental", "max": 10 } ]
```

## `builds_limites_aptitudes { nivel }`

Puntos disponibles por rama a ese nivel (`usados` siempre 0). `nivel: null` = 245.

```json
{ "nivel": 245 }
```

```json
[ { "rama": "intelecto", "nombre": "Intelecto", "usados": 0, "limite": 62 }, { "rama": "fuerza", "nombre": "Fuerza", "usados": 0, "limite": 62 },
  { "rama": "agilidad", "nombre": "Agilidad", "usados": 0, "limite": 62 }, { "rama": "suerte", "nombre": "Suerte", "usados": 0, "limite": 62 },
  { "rama": "mayor", "nombre": "Mayor", "usados": 0, "limite": 5 } ]
```
