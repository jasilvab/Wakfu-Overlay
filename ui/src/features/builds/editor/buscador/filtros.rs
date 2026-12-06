//! Panel de filtros del buscador: nombre, nivel (con franjas de un toque), rareza, categoría,
//! características con su mínimo y orden.

use leptos::prelude::*;
use wakfu_modelo::catalogo::RAREZAS;

use super::{franja, Filtros};
use crate::comun::rareza;
use crate::features::builds::catalogo::{cat, nombre_stat};
use crate::features::builds::editor::Borrador;

/// Características que se pueden buscar, agrupadas como en la ficha del personaje.
const GRUPOS_STATS: [(&str, &[&str]); 5] = [
    ("Principales", &["pv", "pa", "pm", "pw", "alcance", "control", "iniciativa"]),
    (
        "Dominios",
        &[
            "dom_elemental",
            "dom_fuego",
            "dom_agua",
            "dom_tierra",
            "dom_aire",
            "dom_elem_aleatorio",
            "dom_mele",
            "dom_distancia",
            "dom_objetivo_unico",
            "dom_zona",
            "dom_critico",
            "dom_espalda",
            "dom_berserker",
            "dom_cura",
        ],
    ),
    ("Crítico y daño", &["golpe_critico", "danios_infligidos", "curas_realizadas", "armadura_dada"]),
    (
        "Resistencias",
        &["res_elemental", "res_fuego", "res_agua", "res_tierra", "res_aire", "res_elem_aleatorio", "res_critica", "res_espalda"],
    ),
    (
        "Secundarias",
        &["placaje", "esquiva", "voluntad", "anticipacion", "armadura_recibida", "curas_recibidas", "sabiduria", "prospeccion"],
    ),
];

/// Rarezas en el orden en que se ofrecen.
const ORDEN_RAREZAS: [&str; 8] = ["LEGENDARY", "MYTHIC", "RELIC", "EPIC", "RARE", "UNCOMMON", "COMMON", "SOUVENIR"];

/// ¿Es el dominio o la resistencia de un elemento? (donde importa «solo el propio»)
fn de_elemento(clave: &str) -> bool {
    ["fuego", "agua", "tierra", "aire"].iter().any(|e| clave == format!("dom_{e}") || clave == format!("res_{e}"))
}

/// Las opciones agrupadas de un `<select>` de características (sin las ya elegidas, si se pide).
fn opciones_stats(quitar: Vec<String>) -> impl IntoView {
    GRUPOS_STATS
        .iter()
        .map(|(grupo, claves)| {
            let ops = claves
                .iter()
                .filter(|k| !quitar.iter().any(|q| q == *k))
                .map(|k| view! { <option value=*k>{nombre_stat(k)}</option> })
                .collect_view();
            view! { <optgroup label=*grupo>{ops}</optgroup> }
        })
        .collect_view()
}

/// Alterna un valor en una lista (lo quita si está, lo añade si no).
fn alternar<T: PartialEq + Clone + Send + Sync + 'static>(lista: RwSignal<Vec<T>>, v: T) {
    lista.update(|l| match l.iter().position(|x| *x == v) {
        Some(i) => {
            l.remove(i);
        }
        None => l.push(v),
    });
}

#[component]
pub fn Panel(f: Filtros, ranura: String) -> impl IntoView {
    let br = expect_context::<Borrador>();
    let c = cat();
    let nivel = br.nivel();

    // franjas de un toque
    let (fmin, _) = franja(nivel);
    let mut presets = vec![(format!("Mi franja · {fmin}–{nivel}"), fmin, nivel)];
    if fmin > 1 {
        let (amin, amax) = franja(fmin - 1);
        presets.push((format!("Anterior · {amin}–{amax}"), amin, amax));
    }
    presets.push((format!("Hasta mi nivel · 1–{nivel}"), 1, nivel));
    presets.push(("Todos los niveles".to_string(), 1, 245));
    let presets = presets
        .into_iter()
        .map(|(texto, min, max)| {
            let puesto = move || f.nivel_min.with(|v| v.trim() == min.to_string()) && f.nivel_max.with(|v| v.trim() == max.to_string());
            view! {
                <button
                    type="button"
                    class="chip-btn"
                    aria-pressed=move || puesto().to_string()
                    on:click=move |_| {
                        f.nivel_min.set(min.to_string());
                        f.nivel_max.set(max.to_string());
                    }
                >
                    {texto}
                </button>
            }
        })
        .collect_view();

    let rarezas = ORDEN_RAREZAS
        .iter()
        .filter(|k| RAREZAS.iter().any(|r| r.0 == **k))
        .map(|k| {
            let k = k.to_string();
            let (nombre, color) = rareza(&k);
            let clave = k.clone();
            let on = move || f.rarezas.with(|l| l.contains(&clave));
            view! {
                <button
                    type="button"
                    class="chip-btn rar"
                    style=format!("--r:{color}")
                    aria-pressed=move || on().to_string()
                    on:click=move |_| alternar(f.rarezas, k.clone())
                >
                    {nombre}
                </button>
            }
        })
        .collect_view();

    // categorías: los tipos de objeto que van en esta ranura (solo si hay más de uno)
    let ranura_c = ranura.clone();
    let categorias = move || {
        let mut tipos: Vec<_> = c.tipos.with(|l| l.iter().filter(|t| t.ranuras.contains(&ranura_c)).cloned().collect());
        if tipos.len() < 2 {
            return None;
        }
        tipos.sort_by(|a, b| a.nombre.cmp(&b.nombre));
        let chips = tipos
            .into_iter()
            .map(|t| {
                let id = t.id;
                let on = move || f.tipos.with(|l| l.contains(&id));
                view! {
                    <button type="button" class="chip-btn" aria-pressed=move || on().to_string() on:click=move |_| alternar(f.tipos, id)>
                        {t.nombre}
                    </button>
                }
            })
            .collect_view();
        Some(view! {
            <section class="busca-grupo">
                <h3>"Categoría" <small class="muted">"· ninguna = todas"</small></h3>
                <div class="chips">{chips}</div>
            </section>
        })
    };

    let elegidas = move || {
        f.stats
            .get()
            .into_iter()
            .enumerate()
            .map(|(i, (clave, min))| {
                let nombre = nombre_stat(&clave);
                view! {
                    <div class="stat-chip">
                        <span>{nombre.clone()}</span>
                        <input
                            type="text"
                            inputmode="decimal"
                            placeholder="mín."
                            aria-label=format!("Mínimo de {nombre}")
                            aria-invalid=(!min.trim().is_empty() && super::minimo(&min).is_none()).to_string()
                            prop:value=min
                            on:change=move |ev| {
                                let v = event_target_value(&ev);
                                f.stats.update(|l| {
                                    if let Some(s) = l.get_mut(i) {
                                        s.1 = v;
                                    }
                                });
                            }
                        />
                        <button
                            type="button"
                            class="icon-btn"
                            aria-label=format!("Quitar {nombre}")
                            on:click=move |_| {
                                f.stats.update(|l| {
                                    if i < l.len() {
                                        l.remove(i);
                                    }
                                });
                            }
                        >
                            "×"
                        </button>
                    </div>
                }
            })
            .collect_view()
    };
    let hay_elemento = move || f.stats.with(|l| l.iter().any(|(k, _)| de_elemento(k)));

    view! {
        <aside class="busca-filtros" aria-label="Filtros">
            <input
                class="inline-input"
                type="search"
                placeholder="Nombre de la pieza"
                aria-label="Buscar por nombre"
                prop:value=move || f.texto.get()
                on:input=move |ev| f.texto.set(event_target_value(&ev))
            />

            <section class="busca-grupo">
                <h3>"Nivel"</h3>
                <div class="busca-niveles">
                    <label>
                        "Mínimo"
                        <input type="number" min="1" max="245" prop:value=move || f.nivel_min.get() on:change=move |ev| f.nivel_min.set(event_target_value(&ev)) />
                    </label>
                    <span aria-hidden="true">"–"</span>
                    <label>
                        "Máximo"
                        <input type="number" min="1" max="245" prop:value=move || f.nivel_max.get() on:change=move |ev| f.nivel_max.set(event_target_value(&ev)) />
                    </label>
                </div>
                <div class="chips">{presets}</div>
            </section>

            <section class="busca-grupo">
                <h3>"Rareza" <small class="muted">"· ninguna = todas"</small></h3>
                <div class="chips">{rarezas}</div>
            </section>

            {categorias}

            <section class="busca-grupo">
                <h3>"Características que buscas"</h3>
                <div class="busca-stats">{elegidas}</div>
                <select
                    aria-label="Añadir una característica"
                    on:change=move |ev| {
                        f.anadir_stat(event_target_value(&ev));
                        // vuelve a «Añadir…» para poder elegir otra
                        if let Some(sel) = ev.target().and_then(|t| wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlSelectElement>(t).ok()) {
                            sel.set_value("");
                        }
                    }
                >
                    <option value="">"+ Añadir característica…"</option>
                    {move || opciones_stats(f.stats.with(|l| l.iter().map(|(k, _)| k.clone()).collect()))}
                </select>
                <Show when=hay_elemento>
                    <label class="busca-check">
                        <input type="checkbox" prop:checked=move || f.estricto.get() on:change=move |ev| f.estricto.set(event_target_checked(&ev)) />
                        "Solo el dominio o la resistencia propios del elemento (sin el elemental ni el «en N elementos»)"
                    </label>
                </Show>
            </section>

            <section class="busca-grupo">
                <h3>"Ordenar por"</h3>
                <div class="busca-orden">
                    <select aria-label="Ordenar por" on:change=move |ev| f.orden.set(event_target_value(&ev))>
                        <option value="" prop:selected=move || f.orden.with(String::is_empty)>"Nivel"</option>
                        <option value="nombre" prop:selected=move || f.orden.with(|o| o == "nombre")>"Nombre"</option>
                        {GRUPOS_STATS
                            .iter()
                            .map(|(grupo, claves)| {
                                let ops = claves
                                    .iter()
                                    .map(|k| view! { <option value=*k prop:selected=move || f.orden.with(|o| o == k)>{nombre_stat(k)}</option> })
                                    .collect_view();
                                view! { <optgroup label=*grupo>{ops}</optgroup> }
                            })
                            .collect_view()}
                    </select>
                    <button
                        type="button"
                        class="btn sm"
                        aria-label="Cambiar el sentido del orden"
                        on:click=move |_| f.descendente.update(|d| *d = !*d)
                    >
                        {move || match (f.orden.with(|o| o == "nombre"), f.descendente.get()) {
                            (true, true) => "A → Z",
                            (true, false) => "Z → A",
                            (false, true) => "↓ Mayor primero",
                            (false, false) => "↑ Menor primero",
                        }}
                    </button>
                </div>
            </section>

            <button type="button" class="btn ghost" on:click=move |_| f.limpiar(nivel)>
                "Limpiar filtros"
            </button>
        </aside>
    }
}
