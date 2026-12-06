# Comandos de Wakfuli (`wakfuli_*`)

Importar una build pública de [Wakfuli](https://wakfuli.com) a partir de su enlace.
Archivo: `src-tauri/src/comandos/wakfuli.rs`. Lógica: `crates/wakfuli` (`wakfu_wakfuli`).

**Una sola petición GET** a la API pública que usa la propia página de Wakfuli
(`https://api.wakfuli.com/api/v2/builds/<uuid>`), y **solo cuando la persona lo pide** (botón
«Importar»). Sus términos prohíben el scraping masivo: nunca se recorren listados ni se repite la
petición en bucle. La interfaz no debe llamarlo automáticamente (ni al escribir el enlace).

| Comando | Argumentos | Respuesta |
|---|---|---|
| `wakfuli_importar` | `enlace: String` | `Result<Build, String>` |

Es `async` (la petición va en un hilo aparte; tarda como mucho 15 s). No emite eventos.

## `wakfuli_importar { enlace }`

Devuelve la build convertida al formato de la app (`wakfu_modelo::builds::Build`) **sin guardarla**:
para guardarla, la interfaz la manda a `almacen_*` (asignándole personaje, estado, etc.).

```json
{ "enlace": "https://wakfuli.com/es/builder/d7d273b2-86d2-44d8-a00b-ba93d48407a4/items" }
```

Vale cualquier texto que contenga el uuid de la build (mayúsculas o minúsculas).

Respuesta (recortada; build real «kana v2»):

```jsonc
{
  "id": "", "nombre": "kana v2", "clase": "Anutrof", "nivel": 245, "personaje_id": null, "estado": "Objetivo",
  "url": "https://wakfuli.com/es/builder/d7d273b2-86d2-44d8-a00b-ba93d48407a4/items", "notas": "", "orden": 0.0, "objetivos": [],
  "origen": "wakfuli", "uuid": "d7d273b2-86d2-44d8-a00b-ba93d48407a4", "autor": "Kanails", "version": "1.93.1.5367.336",
  "piezas": [
    { "ranura": "HEAD", "ranura_nombre": "Casco", "nombre": "Anteojos de Richard", "nivel": 245, "rareza": "EPIC", "tengo": false,
      "efectos": ["1 PA", "1 PW", "914 PdV", "100 Placaje", "100 Esquiva", "350 Dominio en 2 elementos", "330 Dominio de melé", "1% de golpe crítico", "45 Resistencia elemental"],
      "enlace": "https://www.wakfu.com/es/mmorpg/enciclopedia/armaduras/32107",
      "obtencion": { "how": ["dominant_monsters", "boss"], "mobs": { "boss": ["…"] }, "frag": [] },
      "id": 32107, "gfx": 13432107, "elementos": ["fuego", "agua"], "engarces": [] }
    // … una por ranura; el arma de dos manos sale una sola vez (Wakfuli la repite en SECOND_WEAPON)
  ],
  "sublimaciones": [
    { "nombre": "Congelación III", "rareza": "LEGENDARY", "tengo": false, "id": 31650, "obtencion": { "how": [], "mobs": {}, "frag": [] } }
    // … incluidas la épica y la de reliquia
  ],
  "totales_wakfuli": [ { "nombre": "PdV", "valor": 6964.0 }, { "nombre": "…", "valor": 0 } ],
  "editor": { "aptitudes": { "intelecto.pct_pv": 52, "intelecto.res_elemental": 10, "fuerza.dom_mele": 40, "mayor.pa": 1, "…": 0 },
              "elemento": "fuego", "opciones": {} }
}
```

Qué hace la conversión (porta el importador de la versión Python anterior y `parseWakfuli` de la app HTML antigua):

- `clase`: la de Wakfuli en español (`enutrof` → `Anutrof`, `ecaflip` → `Zurcarák`, `iop` → `Yopuka`, `cra` → `Ocra`,
  `sacrier` → `Sacrógrito`, `rogue` → `Tymador`, `masqueraider` → `Zobal`, `ouginak` → `Uginak`,
  `foggernaut` → `Steamer`, `eliotrope` → `Selatrop`, `huppermage` → `Hipermago`…).
- `rareza`: la del juego (`COMMON`…`EPIC`); `MYTHICAL` → `MYTHIC`, `MEMORY` → `SOUVENIR`.
- `ranura_nombre`: «Casco», «Amuleto», «Coraza», «Anillo izq.», «Anillo der.», «Botas», «Capa», «Hombreras»,
  «Cinturón», «Arma», «Segunda mano», «Emblema», «Mascota», «Traje», «Montura» (y «Aura», «Carrera» de Wakfuli).
- `efectos`: los textos de Wakfuli sin espacios sobrantes (se quitan los que traen plantillas `{…}`).
- `obtencion`: `{ "how": [métodos], "mobs": { método: [monstruos sin repetir] }, "frag": [{ "name", "qty" }] }`.
- `id` y `gfx` de cada pieza: los trae Wakfuli; si faltan y hay catálogo, se buscan por nombre + nivel + rareza
  (y el `id` de las sublimaciones por nombre).
- `elementos`: para las piezas con «en N elementos», los N primeros del orden de elementos de la build en Wakfuli.
- `editor.aptitudes`: los puntos de aptitud de Wakfuli con las claves de `builds_aptitudes` (la correspondencia
  de ids de Wakfuli se dedujo de builds reales; dos mayores nuevos de Wakfuli sin equivalente no se importan).
  `editor.elemento`: el primer elemento de la build en Wakfuli.
- `totales_wakfuli`: suma de los valores de los efectos por etiqueta, de mayor a menor valor absoluto.
- `estado`: `"Objetivo"`; `tengo`: `false` en todas.
- No se importan las runas (Wakfuli las identifica con un id propio sin correspondencia publicada).

## Errores (texto para la persona)

- `"No encuentro el identificador de la build en ese enlace. Debe parecerse a https://wakfuli.com/builder/0dd86739-207f-40c7-b701-4c2e4e9d94fa"`
- `"Wakfuli dice que esa build no existe o no es pública."` (403/404)
- `"No pude conectar con Wakfuli: …"`
- `"No reconozco los datos de la build: …"`
