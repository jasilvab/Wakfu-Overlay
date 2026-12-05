//! Puntos de aptitud por rama (Intelecto, Fuerza, Agilidad, Suerte y Mayor), con lo usado y el
//! límite al nivel de la build.

use leptos::prelude::*;
use wakfu_modelo::calculo::{DefAptitud, RamaAptitudes};

use super::Borrador;
use crate::comun::{avisar_error, ico, Icon};
use crate::features::builds::fuente;

const RAMAS: [(&str, &str); 5] = [("intelecto", "Intelecto"), ("fuerza", "Fuerza"), ("agilidad", "Agilidad"), ("suerte", "Suerte"), ("mayor", "Mayor")];

#[component]
pub fn Aptitudes() -> impl IntoView {
    let br = expect_context::<Borrador>();
    let b = br.b;
    let defs = RwSignal::new(Vec::<DefAptitud>::new());
    let limites = RwSignal::new(Vec::<RamaAptitudes>::new());
    leptos::task::spawn_local(async move {
        match fuente::aptitudes().await {
            Ok(l) => {
                let _ = defs.try_set(l);
            }
            Err(e) => avisar_error(e),
        }
    });
    // límites si el cálculo aún no los dio (cambian con el nivel)
    Effect::new(move |_| {
        let n = b.with(|x| x.nivel);
        leptos::task::spawn_local(async move {
            if let Ok(l) = fuente::limites(n).await {
                let _ = limites.try_set(l);
            }
        });
    });

    let puntos = move |clave: &str| b.with(|x| x.editor.as_ref().and_then(|e| e.aptitudes.get(clave).copied()).unwrap_or(0));
    let poner = move |clave: String, v: u32| {
        b.update(|x| {
            let e = x.editor.get_or_insert_with(Default::default);
            if v == 0 {
                e.aptitudes.remove(&clave);
            } else {
                e.aptitudes.insert(clave, v);
            }
        })
    };
    let rama_info = move |rama: &str| -> (u32, u32) {
        let usados: u32 = b.with(|x| {
            x.editor.as_ref().map(|e| e.aptitudes.iter().filter(|(k, _)| k.split('.').next() == Some(rama)).map(|(_, v)| *v).sum()).unwrap_or(0)
        });
        let limite = br
            .totales
            .with(|t| t.as_ref().and_then(|t| t.aptitudes.iter().find(|r| r.rama == rama).map(|r| r.limite)))
            .or_else(|| limites.with(|l| l.iter().find(|r| r.rama == rama).map(|r| r.limite)))
            .unwrap_or(0);
        (usados, limite)
    };

    let ramas = move || {
        let defs = defs.get();
        if defs.is_empty() {
            return view! { <p class="muted" style="margin:0">"Cargando aptitudes…"</p> }.into_any();
        }
        RAMAS
            .iter()
            .map(|(rama, nombre)| {
                let lista: Vec<DefAptitud> = defs.iter().filter(|d| d.rama == *rama).cloned().collect();
                let rama_s = rama.to_string();
                let filas = lista
                    .into_iter()
                    .map(|a| {
                        let clave = StoredValue::new(a.clave.clone());
                        let rama2 = StoredValue::new(rama_s.clone());
                        let tope = a.max;
                        let rama3 = rama_s.clone();
                        let maximo = move || {
                            let (usados, limite) = rama2.with_value(|r| rama_info(r));
                            let libre = limite.saturating_sub(usados) + puntos(&clave.get_value());
                            tope.map(|m| m.min(libre)).unwrap_or(libre)
                        };
                        let tope_texto = a.max.map(|m| format!(" · máx. {m}")).unwrap_or_default();
                        let _ = rama3;
                        view! {
                            <div class="apt-row" class:on=move || { puntos(&clave.get_value()) > 0 }>
                                <span style="flex:1;min-width:0">
                                    <b>{a.nombre.clone()}</b>
                                    <small class="muted">{format!("{}{tope_texto}", a.efecto)}</small>
                                </span>
                                <button
                                    type="button"
                                    class="icon-btn"
                                    aria-label=format!("Quitar un punto de {}", a.nombre)
                                    disabled=move || puntos(&clave.get_value()) == 0
                                    on:click=move |_| poner(clave.get_value(), puntos(&clave.get_value()).saturating_sub(1))
                                >
                                    <Icon d="M5 12h14" />
                                </button>
                                <input
                                    class="apt-num num"
                                    type="number"
                                    min="0"
                                    aria-label=format!("Puntos en {}", a.nombre)
                                    prop:value=move || puntos(&clave.get_value()).to_string()
                                    on:change=move |ev| {
                                        let v = event_target_value(&ev).trim().parse::<u32>().unwrap_or(0);
                                        poner(clave.get_value(), v.min(maximo()))
                                    }
                                />
                                <button
                                    type="button"
                                    class="icon-btn"
                                    aria-label=format!("Añadir un punto a {}", a.nombre)
                                    disabled=move || { puntos(&clave.get_value()) >= maximo() }
                                    on:click=move |_| poner(clave.get_value(), puntos(&clave.get_value()) + 1)
                                >
                                    <Icon d=ico::PLUS />
                                </button>
                            </div>
                        }
                    })
                    .collect_view();
                let r2 = rama.to_string();
                view! {
                    <div class="apt-branch">
                        <div class="apt-head">
                            <b>{*nombre}</b>
                            {move || {
                                let (u, l) = rama_info(&r2);
                                view! { <span class={if u > l { "chip err-text num" } else { "chip num" }}>{format!("{u} / {l}")}</span> }
                            }}
                        </div>
                        {filas}
                    </div>
                }
            })
            .collect_view()
            .into_any()
    };

    view! {
        <section class="card">
            <div class="card-head">
                <div>
                    <h3>"Aptitudes"</h3>
                    <span class="muted">"Puntos por rama según el nivel de la build."</span>
                </div>
                <button
                    type="button"
                    class="btn sm ghost"
                    on:click=move |_| {
                        b.update(|x| {
                            if let Some(e) = x.editor.as_mut() {
                                e.aptitudes.clear();
                            }
                        })
                    }
                >
                    "Reiniciar"
                </button>
            </div>
            <div class="apt-grid">{ramas}</div>
        </section>
    }
}
