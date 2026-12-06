//! Ventana modal, botón de borrar en dos pasos, campo con etiqueta, cabecera de pantalla, hueco vacío
//! y opciones de un `<select>`.

use std::time::Duration;

use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use super::iconos::{ico, Icon};

/// Ventana modal con cabecera (título y cerrar), cuerpo (`children`) y pie (`pie`).
///
/// - `al_cerrar`: al pulsar fuera, la ✕ o Escape;
/// - `al_enviar`: si está, la ventana es un `<form>`: Intro o un botón `type="submit"` del pie lo llaman
///   (ya sin recargar la página);
/// - al abrirse pone el foco en el primer campo.
///
/// ```ignore
/// <Modal titulo="Editar build" al_cerrar=cerrar al_enviar=guardar
///     pie=move || view! { <span class="spacer"></span><button class="btn primary" type="submit">"Guardar"</button> }>
///     <Campo etiqueta="Nombre"><input .../></Campo>
/// </Modal>
/// ```
#[component]
pub fn Modal(
    #[prop(into)] titulo: Signal<String>,
    #[prop(into)] al_cerrar: Callback<()>,
    #[prop(optional, into)] al_enviar: Option<Callback<()>>,
    #[prop(optional, into)] pie: Option<ViewFnOnce>,
    /// diálogo ancho (para buscadores con filtros y resultados lado a lado)
    #[prop(optional)]
    ancho: bool,
    children: Children,
) -> impl IntoView {
    let caja = NodeRef::<html::Div>::new();
    caja.on_load(|el| {
        request_animation_frame(move || {
            if let Ok(Some(campo)) = el.query_selector("input, select, textarea") {
                if let Ok(campo) = campo.dyn_into::<web_sys::HtmlElement>() {
                    let _ = campo.focus();
                }
            }
        });
    });
    let cabecera = view! {
        <div class="dialog-head">
            <h2>{move || titulo.get()}</h2>
            <button type="button" class="icon-btn" aria-label="Cerrar" on:click=move |_| al_cerrar.run(())>
                <Icon d=ico::X />
            </button>
        </div>
        <div class="dialog-body">{children()}</div>
        <div class="dialog-foot">{pie.map(|p| p.run())}</div>
    };
    let contenido = match al_enviar {
        Some(enviar) => view! {
            <form
                class="dialog-form"
                on:submit=move |ev| {
                    ev.prevent_default();
                    enviar.run(());
                }
            >
                {cabecera}
            </form>
        }
        .into_any(),
        None => cabecera.into_any(),
    };
    view! {
        <div
            class="scrim"
            on:click=move |ev| {
                if ev.target() == ev.current_target() {
                    al_cerrar.run(());
                }
            }
            on:keydown=move |ev| {
                if ev.key() == "Escape" {
                    al_cerrar.run(());
                }
            }
        >
            <div class="dialog" class:ancho=ancho role="dialog" aria-modal="true" aria-label=move || titulo.get() node_ref=caja>
                {contenido}
            </div>
        </div>
    }
}

/// Botón de borrar en dos pulsaciones: la primera lo arma («Pulsa otra vez para borrar», 4 s) y la
/// segunda llama a `al_confirmar`.
#[component]
pub fn BotonBorrar(#[prop(into)] al_confirmar: Callback<()>, #[prop(default = "Borrar")] etiqueta: &'static str) -> impl IntoView {
    let armado = RwSignal::new(false);
    let vez = RwSignal::new(0u32);
    let pulsar = move |_| {
        if armado.get_untracked() {
            armado.set(false);
            al_confirmar.run(());
        } else {
            armado.set(true);
            let n = vez.get_untracked() + 1;
            vez.set(n);
            set_timeout(
                move || {
                    if vez.try_get_untracked() == Some(n) {
                        armado.try_set(false);
                    }
                },
                Duration::from_secs(4),
            );
        }
    };
    view! {
        <button type="button" class="btn danger" class:armed=move || armado.get() on:click=pulsar>
            {move || if armado.get() { "Pulsa otra vez para borrar" } else { etiqueta }}
        </button>
    }
}

/// Campo de formulario con su etiqueta encima: `<Campo etiqueta="Nivel"><input …/></Campo>`.
#[component]
pub fn Campo(#[prop(into)] etiqueta: String, children: Children) -> impl IntoView {
    view! { <label class="field">{etiqueta}{children()}</label> }
}

/// Cabecera de una pantalla: antetítulo (`kicker`), título, texto y, a la derecha, las acciones (`children`).
#[component]
pub fn Cabecera(
    #[prop(into)] kicker: Signal<String>,
    #[prop(into)] titulo: String,
    #[prop(optional, into)] sub: Option<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <header class="head">
            <div>
                <span class="kicker">{move || kicker.get()}</span>
                <h1>{titulo}</h1>
                {sub.map(|s| view! { <p>{s}</p> })}
            </div>
            {children.map(|c| c())}
        </header>
    }
}

/// Hueco vacío con título, explicación y, debajo, una acción opcional (`children`).
#[component]
pub fn Vacio(#[prop(into)] titulo: String, #[prop(into)] texto: String, #[prop(optional)] children: Option<Children>) -> impl IntoView {
    view! {
        <div class="empty">
            <h3>{titulo}</h3>
            <p style="margin:0;max-width:46ch">{texto}</p>
            {children.map(|c| c())}
        </div>
    }
}

/// Las `<option>` de un `<select>` con la elegida marcada (reactiva). Va dentro del `<select>`:
///
/// ```ignore
/// <select on:change=move |ev| fijar(event_target_value(&ev))>
///     <Opciones lista=vec![("".into(), "Ninguno".into()), …] actual=Signal::derive(move || valor.get())/>
/// </select>
/// ```
#[component]
pub fn Opciones(lista: Vec<(String, String)>, #[prop(into)] actual: Signal<String>) -> impl IntoView {
    lista
        .into_iter()
        .map(|(valor, texto)| {
            let v = valor.clone();
            view! {
                <option value=valor prop:selected=move || actual.with(|a| *a == v)>
                    {texto}
                </option>
            }
        })
        .collect_view()
}
