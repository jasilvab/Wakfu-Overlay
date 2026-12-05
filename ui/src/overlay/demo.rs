//! Datos de ejemplo para ver el overlay en un navegador normal (sin el back):
//! `index.html?vista=overlay&demo=1[&editar=1][&assets=http://localhost:PUERTO/]`.

use wakfu_modelo::botin::Aviso;
use wakfu_modelo::combate::View;

/// ¿Modo demostración? (solo fuera de la app de escritorio)
pub fn activo() -> bool {
    !crate::api::hay_back() && super::parametro("demo").is_some_and(|v| v != "0")
}

/// Una vista de combate realista (forma de `combate_vista`).
pub const VISTA: &str = r##"{
  "version": 42,
  "teams": [
    { "key": "Logolidas|Slumtank|Florecilla|Brasas", "label": "Logolidas +3", "names": ["Logolidas", "Slumtank", "Florecilla", "Brasas"], "live": true },
    { "key": "Kaelith", "label": "Kaelith", "names": ["Kaelith"], "live": false }
  ],
  "team": null,
  "ids": [3, 7, 9],
  "following": true,
  "fight": {
    "id": 9, "n": 3, "total": 3, "ended": false, "elapsed": 207, "fight_id": "1931", "clients": 1,
    "allies": ["Logolidas", "Slumtank", "Florecilla", "Brasas"],
    "tabs": [
      [
        { "actor": "Logolidas", "total": 184520, "breed": 9, "class": "Ocra", "color": "#5DAF6B", "img": "img/clases/9.png", "turns": 6,
          "sources": [["Flecha explosiva", 72400], ["Flecha ardiente", 51800], ["Flecha de dispersión", 31220], ["Lluvia de flechas", 19100], ["Baliza", 10000]] },
        { "actor": "Brasas", "total": 131870, "breed": 8, "class": "Yopuka", "color": "#E04B3A", "img": "img/clases/8.png", "turns": 6,
          "sources": [["Espada celeste", 60110], ["Ira de Yopuka", 41300], ["Salto", 18460], ["Espada del juicio", 12000]] },
        { "actor": "Slumtank", "total": 64210, "breed": 11, "class": "Sacrógrito", "color": "#B5332B", "img": "img/clases/11.png", "turns": 5,
          "sources": [["Látigo", 30100], ["Castigo", 22110], ["Asalto", 12000]] },
        { "actor": "Florecilla", "total": 18430, "breed": 7, "class": "Aniripsa", "color": "#E36FA8", "img": "img/clases/7.png", "turns": 6,
          "sources": [["Palabra prohibida", 18430]] }
      ],
      [
        { "actor": "Florecilla", "total": 96300, "breed": 7, "class": "Aniripsa", "color": "#E36FA8", "img": "img/clases/7.png", "turns": 6,
          "sources": [["Palabra reconstituyente", 52100], ["Palabra de regeneración", 30200], ["Marca regeneradora", 14000]] },
        { "actor": "Slumtank", "total": 21040, "breed": 11, "class": "Sacrógrito", "color": "#B5332B", "img": "img/clases/11.png", "turns": 5,
          "sources": [["Transposición", 21040]] }
      ],
      [
        { "actor": "Slumtank", "total": 48900, "breed": 11, "class": "Sacrógrito", "color": "#B5332B", "img": "img/clases/11.png", "turns": 5,
          "sources": [["Sacrificio", 30000], ["Coagulación", 18900]] },
        { "actor": "Logolidas", "total": 12300, "breed": 9, "class": "Ocra", "color": "#5DAF6B", "img": "img/clases/9.png", "turns": 6,
          "sources": [["Arco de guardia", 12300]] }
      ],
      [
        { "actor": "Slumtank", "total": 152800, "breed": 11, "class": "Sacrógrito", "color": "#B5332B", "img": "img/clases/11.png", "turns": 5,
          "sources": [["Nogord, el Alado", 101200], ["Kaníbola lug", 30600], ["Feramona", 21000]] },
        { "actor": "Brasas", "total": 40120, "breed": 8, "class": "Yopuka", "color": "#E04B3A", "img": "img/clases/8.png", "turns": 6,
          "sources": [["Nogord, el Alado", 40120]] },
        { "actor": "Logolidas", "total": 9800, "breed": 9, "class": "Ocra", "color": "#5DAF6B", "img": "img/clases/9.png", "turns": 6,
          "sources": [["Kokolériko", 9800]] }
      ]
    ],
    "foes": [
      { "name": "Nogord, el Alado", "img": "img/monstruos/143603433.png", "boss": true, "received": 251300, "dealt": 141320 },
      { "name": "Kaníbola lug", "img": "img/monstruos/179403855.png", "boss": false, "received": 70210, "dealt": 30600 },
      { "name": "Feramona", "img": "img/monstruos/179403861.png", "boss": false, "received": 48800, "dealt": 21000 },
      { "name": "Kokolériko", "img": "img/monstruos/179403859.png", "boss": false, "received": 28720, "dealt": 9800 },
      { "name": "Ekoko", "img": "img/monstruos/179404354.png", "boss": false, "received": 0, "dealt": 0 }
    ]
  },
  "hunt": { "min": 186, "max": 200, "boss": "Nogord, el Alado", "tokens": 4, "at": 1794000000 },
  "reading": "leyendo wakfu.log",
  "clients": 1
}"##;

/// Dos avisos de ejemplo (forma del evento `aviso`).
pub const AVISOS: &str = r##"[
  { "id": "demo-1", "ts": 1794000000, "hora": "21:14:05", "objeto": "Botas de mimut", "cantidad": 1, "tipo": "necesitas",
    "builds": [
      { "build_id": "b-1", "build": "Ocra fuego 140", "personaje": "Logolidas", "ranura": "Botas", "rareza": "MYTHIC", "tengo": false, "indice": 4, "sublimacion": false },
      { "build_id": "b-2", "build": "Yopuka tanque 140", "personaje": "Brasas", "ranura": "Botas", "rareza": "LEGENDARY", "tengo": false, "indice": 4, "sublimacion": false }
    ], "visto": false },
  { "id": "demo-2", "ts": 1794000020, "hora": "21:14:25", "objeto": "Capa de Nogord", "cantidad": 1, "tipo": "repetido",
    "builds": [
      { "build_id": "b-1", "build": "Ocra fuego 140", "personaje": "Logolidas", "ranura": "Capa", "rareza": "LEGENDARY", "tengo": true, "indice": 6, "sublimacion": false }
    ], "visto": false }
]"##;

pub fn vista() -> View {
    serde_json::from_str(VISTA).unwrap_or_else(|err| {
        super::avisar_error(format!("demo: {err}"));
        View::default()
    })
}

pub fn avisos() -> Vec<Aviso> {
    serde_json::from_str(AVISOS).unwrap_or_default()
}

/// Tarjeta de muestra del modo edición (para colocar el módulo de avisos).
pub fn ejemplo() -> Aviso {
    let mut a: Aviso = avisos().into_iter().next().unwrap_or_else(|| Aviso {
        id: String::new(),
        ts: 0,
        hora: String::new(),
        objeto: "Botas de mimut".into(),
        cantidad: 1,
        tipo: wakfu_modelo::botin::TipoAviso::Necesitas,
        builds: Vec::new(),
        visto: false,
    });
    a.id = "ejemplo".into();
    a.builds.truncate(1);
    a
}
