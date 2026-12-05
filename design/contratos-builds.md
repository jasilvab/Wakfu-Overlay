# Contratos entre las piezas del sistema de builds

Tres piezas se construyen a la vez y se hablan solo a través de estos formatos. Si una pieza necesita
cambiar un formato, que lo añada (campos opcionales nuevos), sin quitar ni renombrar lo que hay.

Regla número uno del proyecto (siempre): el programa **solo lee** los logs del juego y nunca escribe
nada en la carpeta del juego ni toca su proceso o ventanas. Todo lo propio va a
`~/.config/wakfu-overlay/` o al proyecto.

## 1. Catálogo de objetos: `data/objetos/catalogo.json` (lo genera `tools/datos_objetos.py`)

Sale de los datos públicos del juego (`https://wakfu.cdn.ankama.com/gamedata/config.json` → versión →
`<version>/items.json`, `actions.json`, `equipmentItemTypes.json`, `itemTypes.json`, `itemProperties.json`, …).
La app lo pide en `wo://localhost/data/objetos/catalogo.json` (Windows: `http://wo.localhost/data/...`).
JSON compacto (sin sangría). Claves cortas para que pese poco:

```jsonc
{
  "version": "1.93.1.62",
  "generado": "2026-11-12",
  "rarezas": { "0": "COMMON", "1": "UNCOMMON", "2": "RARE", "3": "MYTHIC", "4": "LEGENDARY", "5": "RELIC", "6": "SOUVENIR", "7": "EPIC" },
  // ranuras del personaje, en el orden en que se dibujan
  "ranuras": [ { "k": "HEAD", "es": "Casco" }, { "k": "NECK", "es": "Amuleto" }, … , { "k": "LEFT_HAND", "es": "Anillo izq." }, { "k": "RIGHT_HAND", "es": "Anillo der." }, … ],
  // tipo de objeto → nombre y ranuras donde se puede poner; "dosManos": ocupa también SECOND_WEAPON
  "tipos": { "119": { "es": "Botas", "ranuras": ["LEGS"] }, "…": { "es": "Espada de dos manos", "ranuras": ["FIRST_WEAPON"], "dosManos": true } },
  // características que aparecen en los efectos, con su nombre en español y si es porcentaje
  "stats": { "pv": { "es": "PdV", "pct": false }, "pa": { "es": "PA", "pct": false }, "dom_fuego": { "es": "Dominio de fuego", "pct": false }, "golpe_critico": { "es": "Golpe crítico", "pct": true }, "…": {} },
  "items": [
    {
      "id": 26393,              // id del objeto en el juego
      "n": "Botas de mimut",    // nombre en español
      "lvl": 50,                // nivel
      "r": 3,                   // rareza (clave de "rarezas")
      "t": 119,                 // tipo (clave de "tipos")
      "g": 1191234,             // gfxId: imagen en wo://localhost/img/objetos/<g>.png
      "set": 412,               // opcional: id del conjunto
      // efectos ya calculados al nivel del objeto: [stat, valor] o, para dominios/resistencias
      // en elementos a elegir, [stat, valor, nº de elementos] con stat "dom_elem_aleatorio"/"res_elem_aleatorio"
      "fx": [["pv", 120], ["dom_fuego", 40], ["dom_elem_aleatorio", 60, 2]],
      "txt": ["…"]              // opcional: efectos que no son una característica (texto en español)
    }
  ],
  // opcional, si los datos del juego lo permiten
  "sublimaciones": [ { "id": 0, "n": "…", "r": 4, "g": 0, "engarces": "RRG", "txt": "…" } ],
  "runas": [ { "id": 0, "n": "…", "stat": "dom_fuego", "color": "R", "valores": [ /* por nivel de runa */ ] } ],
  "conjuntos": { "412": { "n": "Conjunto de mimut", "items": [26393, …] } }
}
```

## 2. Builds: colección `builds` de la app (`~/.config/wakfu-overlay/datos/builds.json`)

Archivo: `{ "<id de build>": { …documento… } }`. Lo escribe la app (y solo la app). El overlay en Rust lo **lee**
para saber qué objetos buscas. Campos que ya existen (no cambiar su significado):

```jsonc
{
  "name": "Ocra fuego 140",
  "cls": "Ocra", "level": 140, "charId": "c-logolidas" /* o null */, "status": "Objetivo" /* "En progreso" | "Completa" */,
  "url": "", "notes": "", "order": 0, "stats": [ { "k": "Dominio", "v": "1200" } ],
  "source": "wakfuli" /* si vino de Wakfuli */,
  "items": [
    {
      "slot": "LEGS", "slotName": "Botas",
      "name": "Botas de mimut",           // nombre en español, tal como sale en el juego
      "level": 50, "rarity": "MYTHIC",    // clave de RARITY de la app (COMMON…EPIC)
      "have": false,                      // ¿ya lo tienes?
      "effects": ["…"], "link": "", "src": { /* cómo se consigue, de Wakfuli */ },
      // nuevos (editor de builds), opcionales:
      "id": 26393, "g": 1191234,
      "elems": ["fuego", "agua"],         // elementos elegidos para dominios/resistencias aleatorios
      "engarces": [ { "color": "R", "runa": 0, "nivel": 10 } ]
    }
  ],
  "sublimations": [ { "name": "…", "rarity": "LEGENDARY", "have": false, "id": 0 } ],
  // nuevos, opcionales (editor de builds):
  "editor": { "aptitudes": { /* puntos por rama y característica */ }, "version": 1 }
}
```

Un objeto **se busca** cuando está en `items` (o `sublimations`) de alguna build con `have: false`
y la build no está en estado `"Completa"`.

## 3. Avisos de botín (Rust → interfaces)

El overlay lee en cada `wakfu.log` las líneas `[Información (juego)] Has recogido 1x Botas de mimut .`
(solo las nuevas: nunca lo que ya estaba escrito al abrir el programa) y las compara, sin tildes ni
mayúsculas, con los nombres de las builds. El log no dice la rareza.

- Si alguna build lo busca (`have: false`) → aviso `"necesitas"`.
- Si no, pero alguna build ya lo tiene (`have: true`) → aviso `"repetido"`: ya lo tienes, puedes
  destruirlo para conseguir recursos para engarces.
- Si ninguna build lo lleva → nada.

Formato de un aviso:

```jsonc
{
  "id": "a-1731391234567-3",      // único
  "ts": 1731391234,               // segundos unix (fecha deducida del log)
  "hora": "03:19:45",
  "objeto": "Botas de mimut", "cantidad": 1,
  "tipo": "necesitas",            // o "repetido"
  "builds": [ { "id": "b-…", "nombre": "Ocra fuego 140", "personaje": "Logolidas" /* o null */, "ranura": "Botas", "rareza": "MYTHIC", "have": false, "indice": 4, "lista": "items" /* o "sublimations" */ } ],
  "visto": false
}
```

- Comando `avisos` → los últimos 50 (más nuevo primero). Comando `aviso_visto { id }` → lo marca visto.
  Comando `avisos_limpiar` → marca todos vistos.
- Evento `aviso` (a todas las ventanas) con el aviso nuevo como carga.
- Se guardan en `~/.config/wakfu-overlay/avisos.json` (lo escribe solo Rust).
- El overlay los enseña sobre el juego un rato; la app los lista y deja marcar la pieza como conseguida
  (eso lo hace la app con su propia base de datos: `have: true` en esa build).

## Rutas `wo://`

- `img/...`, `fonts/...` → `assets/` (ya existe)
- `app/...` → `app/` (ya existe; la página de la app y, si hace falta, archivos .js/.css a su lado)
- `data/...` → `data/` (nuevo, solo `.json`)
