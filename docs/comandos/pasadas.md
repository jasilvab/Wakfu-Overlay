# Comandos de pasadas detectadas

Proponer pasadas de mazmorra a partir de los logs del juego («Mazmorras › Detectadas del log»). Back: crate `wakfu-pasadas`. Puente: `src-tauri/src/comandos/pasadas.rs`. Los documentos que se guardan son los de `docs/comandos/almacen.md` (`Pasada`, `LogVisto`, `Mazmorra`, `Personaje`).

**Solo lectura:** `pasadas_detectar` abre los logs (`wakfu.log*` y `wakfu_chat.log*`) solo para leer y los cierra enseguida. Nunca escribe nada en la carpeta del juego.

## Cómo funciona

1. **Leer** (`wakfu_pasadas::leer_hechos`):
   - de `wakfu.log`: cada combate con sus aliados (`isControlledByAI=false`, con su breed) y sus monstruos;
   - del chat (canal «Información (juego)»): misiones empezadas y completadas, botín que importa (lágrimas de Ogrest, fichas, cofres; se asigna al combate que termina entre 5 s antes y 25 s después), entregas («Has perdido 22x Lágrima de Ogrest») y subidas de nivel.
   - Los logs no traen fecha: se deduce de la fecha de modificación de cada archivo y de los pasos por medianoche. Tampoco dicen la estasis, el modo, ni de qué personaje es cada mensaje de botín o de misión.
2. **Proponer** (`wakfu_pasadas::proponer`):
   - Reconoce la mazmorra por el **cofre** del botín, por un **jefe** anotado en `Mazmorra::jefes` o por la **familia** de los monstruos (`Mazmorra::coincidencias`).
   - Junta en una pasada las **salas seguidas** del mismo equipo (mismo día, menos de 25 min entre una y otra, sin mazmorras distintas).
   - Propone misiones: **caza Modulox** si cayeron fichas o estaba el jefe de la caza del día; **lágrimas** si cayeron (repartidas por igual).
   - Avisa si ya estaba registrada (`ya_registrada`: mismo día, misma mazmorra y algún personaje en común) y si ya la revisaste (`visto`).
   - No propone los combates sin jefe, mazmorra ni botín de misión (los cuenta en `sin_proponer`).
   - Propone también la misión «Recolección de lágrimas» entregada (`tipo: "mision"`), sin combate.
3. **Decidir**: la persona revisa `propuesta.borrador` en el formulario de pasada y llama a `pasadas_confirmar`, o descarta con `pasadas_descartar`. Al confirmar, si la propuesta traía un jefe que la mazmorra elegida no tenía, **lo aprende** (lo añade a `Mazmorra::jefes`): la próxima vez se reconoce sola.

## Tipos (en `wakfu_modelo::almacen`)

**Deteccion**: `leido` ("AAAA-MM-DD HH:MM"), `combates_leidos`, `propuestas` [PropuestaPasada] (de la más reciente a la más antigua; **incluye las ya revisadas**: filtra por `visto == null` para «Pendientes»), `sin_proponer` (combates que no se proponen), `subidas_nivel` [SubidaNivel].

**PropuestaPasada**:

| campo | qué es |
|---|---|
| `clave` | id estable: `"f:<fightId del último combate>"` o `"q:<fecha>T<hora>:<misión>"`. Es el id en `logs_vistos`. |
| `tipo` | `"pasada"` o `"mision"` (lágrimas entregadas) |
| `fecha`, `inicio`, `fin` | "AAAA-MM-DD", "HH:MM", "HH:MM" |
| `personajes`, `amigos` | ids de tus personajes y amigos reconocidos por su nombre |
| `otros` | nombres de quienes estaban y no son tuyos ni amigos |
| `combates` | [CombateDetectado]: las salas |
| `mazmorra_id?`, `mazmorra?`, `nivel_mazmorra?` | mazmorra reconocida |
| `jefe?` | jefe reconocido |
| `lagrimas` | lágrimas de Ogrest que cayeron en total |
| `fichas` | [{ `objeto`, `cantidad` }] fichas Modulox |
| `caza?` | CazaDetectada: caza Modulox activa (`min?`, `max?`, `jefe?`, `en_combate`) |
| `motivos` | por qué se reconoció así (para enseñarlo como chips) |
| `misiones` | [MisionPasada] propuestas |
| `notas` | avisos en texto para la persona |
| `ya_registrada?` | id de una pasada guardada que parece esta |
| `visto?` | `"confirmada"`, `"descartada"` o `null` (pendiente) |
| `borrador` | `Pasada` lista para el formulario (sin `id`, `modo` "modulado", `estasis` null, `notas` "Detectada en el log (HH:MM–HH:MM)") |

**CombateDetectado**: `combate_id`, `fecha`, `inicio`, `fin`, `aliados` [{ `nombre`, `raza` (breed) }], `monstruos` [texto], `botin` {objeto: cantidad}, `caza?`.

**SubidaNivel**: `personaje_id`, `nombre`, `nivel_actual`, `nivel_nuevo` (solo personajes cuyo nivel en los logs es mayor que el guardado).

## Comandos

### `pasadas_detectar` (asíncrono)

Lee los logs y propone pasadas. No escribe nada.

- Argumentos: `{ "desde": null, "dir_logs": null }`
  - `desde`: "AAAA-MM-DD" opcional: solo combates y mensajes desde ese día.
  - `dir_logs`: carpeta de los logs; por defecto la del juego (`~/.config/zaap/gamesLogs/wakfu/logs`).
- Respuesta: `Deteccion`.

Ejemplo real (logs del 9 al 11 de noviembre; recortado: la segunda y tercera sala tienen la misma forma que la primera):

```json
{
  "leido": "2026-11-12 01:07",
  "combates_leidos": 8,
  "sin_proponer": 5,
  "subidas_nivel": [],
  "propuestas": [
    {
      "clave": "f:1568073288",
      "tipo": "pasada",
      "fecha": "2026-11-11", "inicio": "03:14", "fin": "03:20",
      "personajes": ["c-logolidas", "c-slumrike-tyma", "c-whereiswally"],
      "amigos": [], "otros": [],
      "combates": [
        {
          "combate_id": "1568073277", "fecha": "2026-11-11", "inicio": "03:14", "fin": "03:16",
          "aliados": [{ "nombre": "Logolidas", "raza": 9 }, { "nombre": "Slumrike-Tyma", "raza": 13 }, { "nombre": "Whereiswally", "raza": 4 }],
          "monstruos": ["Eskualo martillo", "Eskualo lancero", "Eskualindroso"],
          "botin": {}, "caza": null
        },
        { "combate_id": "1568073281", "…": "…" },
        {
          "combate_id": "1568073288", "fecha": "2026-11-11", "inicio": "03:19", "fin": "03:20",
          "aliados": ["…"],
          "monstruos": ["Eskualo Real", "Eskualo martillo", "Eskualindroso", "Eskualo lancero"],
          "botin": { "Ficha frágil": 52 }, "caza": null
        }
      ],
      "mazmorra_id": "d-eskualo-real", "mazmorra": "Mazmorra Eskualo", "nivel_mazmorra": 51,
      "jefe": "Eskualo Real",
      "lagrimas": 0,
      "fichas": [{ "objeto": "Ficha frágil", "cantidad": 52 }],
      "caza": null,
      "motivos": ["Monstruos de Mazmorra Eskualo", "Jefe Eskualo Real", "52× Ficha frágil"],
      "misiones": [{ "tipo": "modulox", "franja": null, "lagrimas": null, "mision_id": null, "personajes": null }],
      "notas": ["Cayeron fichas Modulox: suele ser la caza del día. Confirma la franja."],
      "ya_registrada": "r-eskualo-20261111",
      "visto": null,
      "borrador": {
        "id": "", "fecha": "2026-11-11", "mazmorra_id": "d-eskualo-real",
        "personajes": ["c-logolidas", "c-slumrike-tyma", "c-whereiswally"], "amigos": [], "equipo_id": null,
        "misiones": [{ "tipo": "modulox", "franja": null, "lagrimas": null, "mision_id": null, "personajes": null }],
        "modo": "modulado", "estasis": null, "estelas": 0, "resultado": "victoria",
        "notas": "Detectada en el log (03:14–03:20)"
      }
    },
    {
      "clave": "q:2026-11-09T23:49:Recolección de lágrimas",
      "tipo": "mision",
      "fecha": "2026-11-09", "inicio": "23:49", "fin": "23:49",
      "personajes": [], "amigos": [], "otros": [], "combates": [],
      "mazmorra_id": null, "mazmorra": null, "nivel_mazmorra": null, "jefe": null,
      "lagrimas": 0, "fichas": [], "caza": null,
      "motivos": ["Misión «Recolección de lágrimas» completada por 3 personajes", "Entregaron 22, 22, 22 lágrimas"],
      "misiones": [{ "tipo": "lagrimas", "franja": null, "lagrimas": 22, "mision_id": null, "personajes": null }],
      "notas": ["El log no dice qué personajes la completaron: elige los 3."],
      "ya_registrada": null, "visto": null,
      "borrador": {
        "id": "", "fecha": "2026-11-09", "mazmorra_id": null, "personajes": [], "amigos": [], "equipo_id": null,
        "misiones": [{ "tipo": "lagrimas", "franja": null, "lagrimas": 22, "mision_id": null, "personajes": null }],
        "modo": "modulado", "estasis": null, "estelas": 0, "resultado": "victoria", "notas": "Detectada en el log (23:49)"
      }
    }
  ]
}
```

Qué enseñar en cada tarjeta (como la app anterior): fecha y horas; `mazmorra` o «Mazmorra sin reconocer» (o «Recolección de lágrimas entregada» si `tipo == "mision"`); «N combates (salas)» si hay más de uno; «jefe X» o «jefe sin identificar»; los `motivos` y las `misiones` como chips; las `notas`; si `ya_registrada`, «Parece que ya la registraste» con los botones «Completar la que ya tengo» (`pasadas_completar`) y «Guardar como nueva»; si no, «Revisar y guardar»; y «Descartar». Si `visto` no es `null`: «Guardada» o «Descartada» y «Volver a pendientes» (`pasadas_reabrir`). Si hay `subidas_nivel`, el aviso «Los logs muestran subidas de nivel…» con «Actualizar niveles» (`pasadas_subir_niveles`).

Errores: `La fecha «11/11» no es válida: usa AAAA-MM-DD`, `No encuentro la carpeta de los logs del juego: …`.

### `pasadas_confirmar`

Guarda la pasada que revisó la persona y marca la propuesta como vista; si hace falta, aprende el jefe. Todo en una transacción.

- Argumentos: `{ "propuesta": PropuestaPasada, "pasada": Pasada }`
  - `propuesta`: la que devolvió `pasadas_detectar`, tal cual (se usan `clave`, `fecha` y `jefe`).
  - `pasada`: normalmente `propuesta.borrador` con lo que cambió la persona (estasis, modo, misiones…). Sin `id` se crea nueva; con el `id` de una pasada existente (lo que devuelve `pasadas_completar`) la reemplaza.
- Respuesta: `Pasada` guardada (con su `id`).
- Eventos: `datos` con `"pasadas"`, `"logs_vistos"` y, si aprendió el jefe, `"mazmorras"`.
- Error: `Elige al menos un personaje antes de guardar la pasada.` (sin personajes ni amigos).

```json
// respuesta
{
  "id": "r-mwd36dam0", "fecha": "2026-11-11", "mazmorra_id": "d-eskualo-real",
  "personajes": ["c-logolidas", "c-slumrike-tyma", "c-whereiswally"], "amigos": [], "equipo_id": null,
  "misiones": [{ "tipo": "modulox", "franja": 3, "lagrimas": null, "mision_id": null, "personajes": null }],
  "modo": "modulado", "estasis": 4, "estelas": 0, "resultado": "victoria", "notas": "Detectada en el log (03:14–03:20)"
}
// y queda en logs_vistos:
{ "id": "f:1568073288", "estado": "confirmada", "pasada_id": "r-mwd36dam0", "fecha": "2026-11-11" }
```

### `pasadas_descartar`

La propuesta no se vuelve a proponer como pendiente.

- Argumentos: `{ "clave": "f:1568073288", "fecha": "2026-11-11" }` (de la propuesta)
- Respuesta: `LogVisto` guardado: `{ "id": "f:1568073288", "estado": "descartada", "pasada_id": null, "fecha": "2026-11-11" }`
- Evento: `datos` con `"logs_vistos"`.

### `pasadas_reabrir`

«Volver a pendientes»: borra la marca de `logs_vistos`. No borra la pasada que se hubiera guardado.

- Argumentos: `{ "clave": "f:1568073288" }`
- Respuesta: `bool`: si estaba marcada.
- Evento: `datos` con `"logs_vistos"` (si estaba marcada).

### `pasadas_completar`

«Completar la que ya tengo»: devuelve la pasada ya registrada (`propuesta.ya_registrada`) con las misiones propuestas cuyo tipo aún no tenía. **No guarda**: la interfaz la abre en el formulario y la guarda con `pasadas_confirmar` (con ese `id`, así la reemplaza y marca la propuesta como confirmada).

- Argumentos: `{ "propuesta": PropuestaPasada, "pasada_id": "r-eskualo-20261111" }`
- Respuesta: `Pasada`.

```json
{
  "id": "r-eskualo-20261111", "fecha": "2026-11-11", "mazmorra_id": "d-eskualo-real",
  "personajes": ["c-logolidas", "c-slumrike-tyma", "c-whereiswally"], "amigos": [], "equipo_id": null,
  "misiones": [{ "tipo": "modulox", "franja": null, "lagrimas": null, "mision_id": null, "personajes": null }],
  "modo": "modulado", "estasis": null, "estelas": 0, "resultado": "victoria",
  "notas": "Detectado en el log (03:19). Completa la estasis y el modo."
}
```

- Error: `Esa pasada ya no existe.`

### `pasadas_subir_niveles`

«Actualizar niveles»: pone a cada personaje el nivel de los logs (solo si es mayor que el guardado).

- Argumentos: `{ "subidas": [SubidaNivel] }` (las de `Deteccion::subidas_nivel`), p. ej. `{ "subidas": [{ "personaje_id": "c-logolidas", "nombre": "Logolidas", "nivel_actual": 130, "nivel_nuevo": 131 }] }`
- Respuesta: `Vec<Personaje>`: los que cambiaron.
- Evento: `datos` con `"personajes"` (si cambió alguno).

## Uso desde Rust (back)

```rust
use wakfu_pasadas::{analizar, confirmar, descartar, completar, Contexto, Opciones};
let ctx = Contexto { mazmorras: &m, pasadas: &p, personajes: &c, amigos: &a, equipos: &e, vistos: &v };
let det = analizar(&wakfu_pasadas::carpeta_logs_por_defecto(), &ctx, &Opciones { desde: None });
let c = confirmar(&det.propuestas[0], det.propuestas[0].borrador.clone(), &m);   // pura: qué guardar
almacen.guardar_confirmacion(&c)?;                                               // lo guarda en una transacción
```
