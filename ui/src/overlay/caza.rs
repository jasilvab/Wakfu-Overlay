//! Módulo «Caza Modulox»: franja de niveles, jefe y fichas de la caza del día.

use leptos::prelude::*;

use super::estado;

#[component]
pub fn Caza() -> impl IntoView {
    let e = estado();
    move || {
        let caza = e.vista.with(|v| v.as_ref().and_then(|v| v.hunt.clone()));
        match caza {
            None => view! {
                <div class="ov-caza">
                    <span class="ov-caza-s ov-ol" style="color:#BFD3CF">
                        "Sin caza Modulox hoy"
                    </span>
                </div>
            }
            .into_any(),
            Some(h) => {
                let franja = match h.min.filter(|&m| m > 0) {
                    Some(min) => format!("{min}–{}", h.max.map(|m| m.to_string()).unwrap_or_else(|| "?".into())),
                    None => "—".into(),
                };
                let extra: Vec<String> =
                    [h.boss.clone().filter(|b| !b.is_empty()), (h.tokens > 0).then(|| format!("{} fichas", h.tokens))].into_iter().flatten().collect();
                view! {
                    <div class="ov-caza">
                        <span class="ov-caza-k ov-ol">"FRANJA"</span>
                        <span class="ov-caza-v ov-ol">{franja}</span>
                        <span class="ov-caza-s ov-ol">{extra.join(" · ")}</span>
                    </div>
                }
                .into_any()
            }
        }
    }
}
