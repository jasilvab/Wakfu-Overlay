# Comandos de combate

Back: `crates/combate` (parser, historial, vista, caza Modulox) sobre `crates/logs` (lectura en solo lectura).
Puente: `src-tauri/src/comandos/combate.rs`. Tipos: `wakfu_modelo::combate`.

Todos los comandos llevan `#[tauri::command(rename_all = "snake_case")]`: los argumentos van en snake_case.

## `combate_vista`

La vista del combate que se ve: la usan el overlay y la pantalla de combates.

- **Argumentos**: `{ req: ViewReq }`
- **Respuesta**: `Result<View, String>` (el error solo sale si algo interno falla).

```rust
// wakfu_modelo::combate
pub struct ViewReq {
    pub equipo: Option<String>,   // clave de View.teams[].key; None = automático
    pub combate: Option<u64>,     // FightView.id fijado; None = seguir el último
    pub actual: Option<u64>,      // combate que se está viendo (para no saltar de cliente)
    pub solo_aliados: bool,       // por defecto true; la app y el overlay mandan siempre true (sin equipo conocido, fuera la IA y los nombres de monstruo)
}

pub struct View {
    pub version: u64,             // la misma del evento `cambio`
    pub teams: Vec<TeamOpt>,      // equipos para elegir (cuentas de cuentas.json o grupos de personajes)
    pub team: Option<String>,     // equipo elegido, si la clave pedida existe
    pub ids: Vec<u64>,            // ids de los combates de la lista, del más antiguo al más nuevo
    pub following: bool,          // true si sigue el último (no hay uno fijado)
    pub fight: Option<FightView>,
    pub hunt: Option<Hunt>,       // caza Modulox de los personajes del combate (o del equipo)
    pub reading: String,          // "leyendo wakfu.log, wakfu.log.1" | "no encuentro wakfu.log"
    pub clients: usize,           // clientes del juego con líneas en los últimos 2 minutos
}

pub struct TeamOpt { pub key: String, pub label: String, pub names: Vec<String>, pub live: bool }

pub struct FightView {
    pub id: u64, pub n: usize, pub total: usize,   // n = posición 1…total en `ids`
    pub ended: bool, pub elapsed: i64,             // segundos
    pub fight_id: Option<String>, pub clients: u32,
    pub allies: Vec<String>,
    pub tabs: Vec<Vec<Row>>,                       // en el orden de TABS: Daño, Curas, Armadura, Tanqueo
    pub foes: Vec<Foe>,                            // hasta 6 monstruos, por daño recibido
}

pub struct Row {
    pub actor: String, pub total: i64,
    pub breed: Option<i32>, pub class: Option<String>, pub color: Option<String>,
    pub img: Option<String>,                       // relativa a assets/: "img/clases/9.png"
    pub turns: u32,
    pub sources: Vec<(String, i64)>,               // 5 hechizos con más valor
}

pub struct Foe { pub name: String, pub img: Option<String>, pub boss: bool, pub received: i64, pub dealt: i64 }

pub struct Hunt { pub min: Option<u32>, pub max: Option<u32>, pub boss: Option<String>, pub tokens: u64, pub at: i64 }
```

Las imágenes (`Row.img`, `Foe.img`) se piden con el esquema `wo://` (ver `overlay.md`):
`wo://localhost/<img>` (en Windows `http://wo.localhost/<img>`); `?trim` recorta el borde transparente.

Ejemplo (JS, desde la interfaz):

```js
const vista = await __TAURI__.core.invoke("combate_vista", {
  req: { equipo: null, combate: null, actual: vistaAnterior?.fight?.id ?? null, solo_aliados: true },
});
```

JSON de respuesta (recortado):

```json
{
  "version": 12,
  "teams": [{ "key": "Logolidas|Slumtank", "label": "Logolidas +1", "names": ["Logolidas", "Slumtank"], "live": true }],
  "team": null, "ids": [3, 7], "following": true,
  "fight": {
    "id": 7, "n": 2, "total": 2, "ended": false, "elapsed": 95, "fight_id": "77", "clients": 1,
    "allies": ["Logolidas", "Slumtank"],
    "tabs": [[{ "actor": "Logolidas", "total": 12500, "breed": 9, "class": "Ocra", "color": "#5DAF6B",
                "img": "img/clases/9.png", "turns": 4, "sources": [["Flecha explosiva", 8000]] }], [], [], []],
    "foes": [{ "name": "Jalató", "img": "img/monstruos/1300035.png", "boss": false, "received": 12500, "dealt": 300 }]
  },
  "hunt": { "min": 96, "max": 110, "boss": null, "tokens": 4, "at": 1731391234 },
  "reading": "leyendo wakfu.log", "clients": 1
}
```

## Eventos

| Evento | Carga | Cuándo |
|---|---|---|
| `cambio` | `u64` (versión) | entraron líneas nuevas en los logs o cambió la caza: vuelve a pedir `combate_vista` |

## Notas

- Los combates solo viven en memoria (se reconstruyen leyendo los logs al abrir el programa).
- La caza Modulox se guarda en `~/.config/wakfu-overlay/cazas.json` y las cuentas se leen de
  `~/.config/wakfu-overlay/cuentas.json` (opcional: `{ "Cuenta 1": ["Personaje", …] }`).
- Sin ventana: `wakfu-tools resumen [--log RUTA] [--todos] [--vista]` imprime los combates
  (`--vista` imprime el JSON de `combate_vista`).
