//! Comandos de «botin» (ver docs/comandos/botin.md).

use wakfu_modelo::botin::Aviso;

use super::{llamar, llamar0};

/// `botin_avisos`: los últimos 50 avisos, el más nuevo primero.
#[allow(dead_code)] // lo usa la pantalla de avisos de la app
pub async fn avisos() -> Result<Vec<Aviso>, String> {
    llamar0("botin_avisos").await
}

/// `botin_visto`: marca un aviso como visto.
pub async fn visto(id: &str) -> Result<(), String> {
    llamar("botin_visto", &serde_json::json!({ "id": id })).await
}

/// `botin_vistos`: marca todos los avisos como vistos.
#[allow(dead_code)] // lo usa la pantalla de avisos de la app
pub async fn vistos() -> Result<(), String> {
    llamar0("botin_vistos").await
}

/// Evento `aviso`: cae un objeto que alguna build lleva.
pub fn al_avisar(f: impl FnMut(Aviso) + 'static) {
    super::escuchar("aviso", f);
}

/// Evento `datos` con `"avisos"`: hay que volver a pedir [`avisos`].
#[allow(dead_code)] // lo usa la pantalla de avisos de la app
pub fn al_cambiar_avisos(mut f: impl FnMut() + 'static) {
    super::escuchar("datos", move |coleccion: String| {
        if coleccion == "avisos" {
            f();
        }
    });
}
