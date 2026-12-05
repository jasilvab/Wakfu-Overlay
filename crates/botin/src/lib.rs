//! Botín: detecta «[Información (juego)] Has recogido Nx <Objeto> .» en wakfu.log y lo compara
//! con las builds para avisar cuando cae algo que buscas.
//!
//! Reglas (design/contratos-builds.md, punto 3):
//! - El nombre del objeto se compara sin tildes ni mayúsculas con `piezas[].nombre` y
//!   `sublimaciones[].nombre` de las builds activas ([`Build::activa`]: no están «Completa»).
//! - Si alguna build lo busca (`tengo == false`) → [`TipoAviso::Necesitas`].
//! - Si no, pero alguna build ya lo tiene → [`TipoAviso::Repetido`] (puedes destruirlo para
//!   conseguir recursos para engarces).
//! - Si ninguna build lo lleva → nada.
//! - El log no dice la rareza: cada [`AvisoBuild`] dice la rareza que busca esa build.
//!
//! Solo líneas NUEVAS: el detector no sabe qué estaba ya escrito en los logs. Eso lo decide quien
//! llama: `wakfu_logs` marca como viejo todo lo que había en cada archivo al abrir el programa
//! (`Batch::viejas`), y `wakfu_combate::Core::poll_lineas` solo devuelve en `info_nuevas` las
//! líneas escritas después. El hilo lector de la app pasa solo esas.
//!
//! Con héroes (varios personajes en un cliente) la misma línea se repite con la misma hora y el
//! mismo texto: el detector no repite el aviso (misma hora, objeto y cantidad en una ventana corta).

use std::collections::VecDeque;
use std::sync::LazyLock;

use chrono::{DateTime, Local};
use regex::Regex;
use unicode_normalization::UnicodeNormalization;
use wakfu_logs::{date_line, es_canal_info, split_channel, split_line};
use wakfu_modelo::botin::{Aviso, AvisoBuild, TipoAviso};
use wakfu_modelo::builds::Build;

static RE_RECOGIDO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:Has recogido|Vous avez ramassé|You have picked up|Você coletou) (\d+)x (.+?)\s*\.?$").expect("RE_RECOGIDO")
});

/// Dos líneas iguales con horas que se separan menos que esto son la misma recogida (héroes).
pub const VENTANA_DUPLICADOS_SECS: i64 = 2;
/// Texto de la ranura en los avisos de sublimaciones.
pub const RANURA_SUBLIMACION: &str = "Sublimación";

/// Nombre para comparar: sin tildes, en minúsculas, con los espacios juntos y el apóstrofo recto.
pub fn normalizar(nombre: &str) -> String {
    let sin_tildes: String =
        nombre.nfkd().filter(|c| !unicode_normalization::char::is_combining_mark(*c)).collect::<String>().to_lowercase().replace('’', "'");
    sin_tildes.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Una línea «Has recogido Nx Objeto .».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recogida<'a> {
    /// hora tal como sale en el log ("03:19:45")
    pub hora: &'a str,
    pub cantidad: u32,
    pub objeto: &'a str,
}

/// Si la línea es una recogida del canal `[Información (juego)]`, sus datos.
pub fn recogida(linea: &str) -> Option<Recogida<'_>> {
    let (hora, msg) = split_line(linea)?;
    let (canal, texto) = split_channel(msg)?;
    if !es_canal_info(canal) {
        return None;
    }
    let c = RE_RECOGIDO.captures(texto)?;
    let cantidad = c.get(1)?.as_str().parse().ok()?;
    let objeto = c.get(2)?.as_str().trim();
    (!objeto.is_empty()).then_some(Recogida { hora, cantidad, objeto })
}

/// Detector de avisos. Uno para toda la app (lleva la memoria de duplicados).
#[derive(Debug, Default)]
pub struct Detector {
    /// últimas recogidas que dieron aviso: (segundos unix, objeto normalizado, cantidad)
    recientes: VecDeque<(i64, String, u32)>,
    contador: u64,
}

impl Detector {
    pub fn new() -> Self {
        Detector::default()
    }

    /// ¿Merece la pena pedir las builds para esta línea? (es una recogida)
    pub fn parece_botin(linea: &str) -> bool {
        recogida(linea).is_some()
    }

    /// Mira una línea nueva de wakfu.log. `referencia` es la fecha de modificación del archivo
    /// (con ella se pone fecha a la hora de la línea). `personajes` son pares (id, nombre) para
    /// poner el nombre del personaje de cada build.
    pub fn linea(&mut self, linea: &str, referencia: DateTime<Local>, builds: &[Build], personajes: &[(String, String)]) -> Option<Aviso> {
        let r = recogida(linea)?;
        let clave = normalizar(r.objeto);
        let afectadas = buscar(&clave, builds, personajes);
        if afectadas.is_empty() {
            return None;
        }
        let cuando = date_line(r.hora, referencia).unwrap_or(referencia);
        let ts = cuando.timestamp();
        // héroes: la misma línea repetida no da otro aviso
        self.recientes.retain(|(t, _, _)| (ts - t).abs() <= 60);
        if self.recientes.iter().any(|(t, o, n)| (ts - t).abs() < VENTANA_DUPLICADOS_SECS && *o == clave && *n == r.cantidad) {
            return None;
        }
        self.recientes.push_back((ts, clave, r.cantidad));
        while self.recientes.len() > 64 {
            self.recientes.pop_front();
        }

        let tipo = if afectadas.iter().any(|b| !b.tengo) { TipoAviso::Necesitas } else { TipoAviso::Repetido };
        self.contador += 1;
        Some(Aviso {
            id: format!("a-{}-{}", Local::now().timestamp_millis(), self.contador),
            ts,
            hora: cuando.format("%H:%M:%S").to_string(),
            objeto: r.objeto.to_string(),
            cantidad: r.cantidad,
            tipo,
            builds: afectadas,
            visto: false,
        })
    }
}

/// Builds activas que llevan el objeto (nombre ya normalizado). Primero las que lo buscan.
fn buscar(clave: &str, builds: &[Build], personajes: &[(String, String)]) -> Vec<AvisoBuild> {
    let mut out = Vec::new();
    for b in builds.iter().filter(|b| b.activa()) {
        let personaje = b.personaje_id.as_ref().and_then(|id| personajes.iter().find(|(pid, _)| pid == id)).map(|(_, nombre)| nombre.clone());
        for (indice, p) in b.piezas.iter().enumerate() {
            if !p.nombre.is_empty() && normalizar(&p.nombre) == clave {
                out.push(AvisoBuild {
                    build_id: b.id.clone(),
                    build: b.nombre.clone(),
                    personaje: personaje.clone(),
                    ranura: if p.ranura_nombre.is_empty() { p.ranura.clone() } else { p.ranura_nombre.clone() },
                    rareza: p.rareza.clone(),
                    tengo: p.tengo,
                    indice,
                    sublimacion: false,
                });
            }
        }
        for (indice, s) in b.sublimaciones.iter().enumerate() {
            if !s.nombre.is_empty() && normalizar(&s.nombre) == clave {
                out.push(AvisoBuild {
                    build_id: b.id.clone(),
                    build: b.nombre.clone(),
                    personaje: personaje.clone(),
                    ranura: RANURA_SUBLIMACION.to_string(),
                    rareza: s.rareza.clone(),
                    tengo: s.tengo,
                    indice,
                    sublimacion: true,
                });
            }
        }
    }
    out.sort_by_key(|a| a.tengo); // estable: las que lo buscan primero, en el orden de las builds
    out
}
