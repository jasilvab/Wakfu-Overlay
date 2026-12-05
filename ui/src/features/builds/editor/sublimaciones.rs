//! Sublimaciones de la build: las que lleva (con «la tengo») y añadir del catálogo.

use leptos::prelude::*;
use wakfu_modelo::builds::Sublimacion;

use super::Borrador;
use crate::comun::{ico, norm, rareza, Icon};
use crate::features::builds::catalogo::{cat, css_color};

/// Los engarces que pide una sublimación, como gemas de color.
fn gemas(patron: &str) -> impl IntoView {
    patron
        .chars()
        .map(|ch| view! { <span class="socket-gem sm" style=format!("background:{}", css_color(&ch.to_string()))></span> })
        .collect_view()
}

#[component]
pub fn Sublimaciones() -> impl IntoView {
    let br = expect_context::<Borrador>();
    let b = br.b;
    let c = cat();
    let texto = RwSignal::new(String::new());

    let actuales = move || {
        let l = b.with(|x| x.sublimaciones.clone());
        if l.is_empty() {
            return view! { <p class="muted" style="margin:0">"Sin sublimaciones."</p> }.into_any();
        }
        l.into_iter()
            .enumerate()
            .map(|(i, s)| {
                let (nr, cr) = rareza(&s.rareza);
                let info = c.sublimacion(s.id, &s.nombre);
                let tipo = info.as_ref().map(|x| if x.epica { "épica" } else if x.reliquia { "reliquia" } else { "" }).unwrap_or("");
                let patron = info.as_ref().map(|x| x.engarces.clone()).unwrap_or_default();
                let t = s.tengo;
                view! {
                    <div class="sub-row" style=format!("--r:{cr}")>
                        <span class="rdot"></span>
                        <span style="flex:1;min-width:0">
                            <b>{s.nombre.clone()}</b>
                            <small class="muted">{[nr, tipo].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ")}</small>
                        </span>
                        <span style="display:inline-flex;gap:3px">{gemas(&patron)}</span>
                        <label class="check">
                            <input
                                type="checkbox"
                                prop:checked=t
                                on:change=move |ev| {
                                    let v = event_target_checked(&ev);
                                    b.update(|x| if let Some(s) = x.sublimaciones.get_mut(i) { s.tengo = v })
                                }
                            />
                            "La tengo"
                        </label>
                        <button
                            type="button"
                            class="icon-btn"
                            aria-label="Quitar"
                            on:click=move |_| {
                                b.update(|x| {
                                    if i < x.sublimaciones.len() {
                                        x.sublimaciones.remove(i);
                                    }
                                })
                            }
                        >
                            <Icon d=ico::X />
                        </button>
                    </div>
                }
            })
            .collect_view()
            .into_any()
    };

    let sugerencias = move || {
        let q = norm(&texto.get());
        if q.is_empty() {
            return None;
        }
        let ya: Vec<u32> = b.with(|x| x.sublimaciones.iter().filter_map(|s| s.id).collect());
        let l: Vec<_> = c.sublimaciones.with(|l| l.iter().filter(|s| norm(&s.nombre).contains(&q) && !ya.contains(&s.id)).take(12).cloned().collect());
        Some(if l.is_empty() {
            view! { <p class="muted" style="margin:0">"Ninguna sublimación con ese nombre."</p> }.into_any()
        } else {
            l.into_iter()
                .map(|s| {
                    let (nr, cr) = rareza(&s.rareza);
                    let nueva = Sublimacion { nombre: s.nombre.clone(), rareza: s.rareza.clone(), tengo: false, id: Some(s.id), obtencion: None };
                    let tipo = if s.epica { " · épica" } else if s.reliquia { " · reliquia" } else { "" };
                    view! {
                        <button
                            type="button"
                            class="res-item"
                            style=format!("--r:{cr}")
                            on:click=move |_| {
                                b.update(|x| x.sublimaciones.push(nueva.clone()));
                                texto.set(String::new());
                            }
                        >
                            <span style="flex:1;min-width:0">
                                <b style="color:var(--r)">{s.nombre.clone()}</b>
                                <small>{format!("{nr}{tipo}")}</small>
                            </span>
                            <span style="display:inline-flex;gap:3px">{gemas(&s.engarces)}</span>
                        </button>
                    }
                })
                .collect_view()
                .into_any()
        })
    };

    view! {
        <section class="card">
            <div class="card-head">
                <div>
                    <h3>"Sublimaciones"</h3>
                    <span class="muted">"Una épica y una de reliquia como mucho. Los datos públicos no traen sus efectos, solo los engarces que piden."</span>
                </div>
            </div>
            {actuales}
            {move || {
                c.hay()
                    .then(|| {
                        view! {
                            <input
                                class="inline-input"
                                type="search"
                                placeholder="Añadir sublimación: escribe su nombre"
                                aria-label="Buscar sublimación"
                                prop:value=move || texto.get()
                                on:input=move |ev| texto.set(event_target_value(&ev))
                            />
                            <div class="res-list">{sugerencias}</div>
                        }
                    })
            }}
        </section>
    }
}
