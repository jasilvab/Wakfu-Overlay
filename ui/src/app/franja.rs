//! Franja del overlay, arriba de cada pantalla de la app: si se ve sobre el juego ahora mismo y
//! atajos a lo mismo que ofrece la bandeja («Editar diseño», «solo para ver» o interactivo).
//!
//! Deja claro que la app y el overlay son una capa tuya sobre Wakfu, que solo lee sus logs.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api;
use crate::comun::{ico, Icon};

/// En qué está el overlay, según el evento `juego` del back.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Visto {
    /// aún no se sabe
    Esperando,
    EnJuego,
    Oculto,
    /// sin back (navegador / modo demostración)
    Demo,
}

impl Visto {
    fn texto(self) -> &'static str {
        match self {
            Visto::Esperando => "Comprobando…",
            Visto::EnJuego => "Visible sobre Wakfu",
            Visto::Oculto => "Oculto: Wakfu no está en primer plano",
            Visto::Demo => "Vista de demostración",
        }
    }
}

/// Manda una opción al overlay y enseña el error, si lo hay, en `error`.
fn enviar(id: &'static str, error: RwSignal<Option<String>>) {
    spawn_local(async move {
        error.set(api::overlay::menu(id).await.err());
    });
}

#[component]
pub fn FranjaOverlay() -> impl IntoView {
    let visto = RwSignal::new(if api::hay_back() { Visto::Esperando } else { Visto::Demo });
    let error = RwSignal::new(None::<String>);
    let paso = RwSignal::new(true);
    if api::hay_back() {
        // si llega un evento antes que la respuesta inicial, manda el evento (es más reciente)
        let con_evento = StoredValue::new(false);
        api::overlay::al_cambiar_paso(move |p| {
            con_evento.set_value(true);
            paso.set(p);
        });
        spawn_local(async move {
            let inicial = api::overlay::paso().await.unwrap_or(true);
            if !con_evento.get_value() {
                paso.set(inicial);
            }
        });
        spawn_local(async move {
            let j = api::overlay::en_juego().await.unwrap_or(false);
            visto.set(if j { Visto::EnJuego } else { Visto::Oculto });
        });
        api::overlay::al_cambiar_juego(move |j| visto.set(if j { Visto::EnJuego } else { Visto::Oculto }));
    }
    let sin_back = !api::hay_back();

    view! {
        <section class="franja" aria-label="Overlay">
            <span class="franja-titulo">"Overlay"</span>
            <span class="franja-estado" class:on=move || visto.get() == Visto::EnJuego>
                <span class="dot" class:off=move || visto.get() != Visto::EnJuego></span>
                {move || visto.get().texto()}
            </span>
            <span class="franja-nota muted">"Solo lee los logs: nunca toca el juego."</span>
            {move || error.get().map(|e| view! { <span class="franja-error" role="alert">{e}</span> })}
            <span class="franja-acciones">
                // «solo para ver» (lo normal): el ratón siempre va al juego y el overlay nunca se toca
                <button
                    class="btn sm"
                    class:activo=move || !paso.get()
                    aria-pressed=move || (!paso.get()).to_string()
                    disabled=sin_back
                    on:click=move |_| enviar("paso", error)
                >
                    {move || if paso.get() { "Overlay: solo para ver" } else { "Overlay: interactivo" }}
                </button>
                <button class="btn sm oro" disabled=sin_back on:click=move |_| enviar("editar", error)>
                    <Icon d=ico::EDIT size=15 w=2.0 />
                    "Editar overlay"
                </button>
            </span>
        </section>
    }
}
