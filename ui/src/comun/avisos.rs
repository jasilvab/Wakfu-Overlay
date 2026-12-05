//! Aviso flotante abajo (toast): «No se pudo guardar…». Uno a la vez; se va solo a los 4,5 s.

use std::future::Future;
use std::time::Duration;

use leptos::prelude::*;

#[derive(Clone, Debug, PartialEq)]
struct Aviso {
    texto: String,
    error: bool,
    n: u32,
}

thread_local! {
    static AVISO: RwSignal<Option<Aviso>> = RwSignal::new(None);
}

fn poner(texto: String, error: bool) {
    let senal = AVISO.with(|s| *s);
    let n = senal.get_untracked().map(|a| a.n + 1).unwrap_or(1);
    senal.set(Some(Aviso { texto, error, n }));
    set_timeout(
        move || {
            if senal.get_untracked().is_some_and(|a| a.n == n) {
                senal.set(None);
            }
        },
        Duration::from_millis(4500),
    );
}

/// Enseña un aviso normal.
pub fn avisar(texto: impl Into<String>) {
    poner(texto.into(), false);
}

/// Enseña un aviso de error (borde rojo).
pub fn avisar_error(texto: impl Into<String>) {
    poner(texto.into(), true);
}

/// Lanza una tarea (p. ej. guardar) y, si falla, enseña su error con [`avisar_error`].
pub fn lanzar<T: 'static>(tarea: impl Future<Output = Result<T, String>> + 'static) {
    leptos::task::spawn_local(async move {
        if let Err(e) = tarea.await {
            avisar_error(e);
        }
    });
}

/// Donde se pinta el aviso (una vez, en el marco de la app).
#[component]
pub fn ZonaAvisos() -> impl IntoView {
    let senal = AVISO.with(|s| *s);
    move || {
        senal.get().map(|a| {
            view! {
                <div class="toast" class:err=a.error role="status">
                    {a.texto}
                </div>
            }
        })
    }
}
