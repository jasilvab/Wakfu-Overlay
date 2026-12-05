//! Módulo «Daño de monstruos»: los 5 monstruos que más daño te han hecho.

use leptos::prelude::*;

use super::edicion::Etiqueta;
use super::formato::{iniciales, miles};
use super::{estado, imagen};

#[component]
pub fn Monstruos() -> impl IntoView {
    let e = estado();
    let fichas = move || {
        let mut quienes: Vec<_> = e.vista.with(|v| {
            v.as_ref().and_then(|v| v.fight.as_ref()).map(|f| f.foes.iter().filter(|x| x.dealt > 0).cloned().collect()).unwrap_or_default()
        });
        quienes.sort_by(|a, b| b.dealt.cmp(&a.dealt));
        quienes.truncate(5);
        let n = quienes.len();
        let lista = if quienes.is_empty() {
            view! { <span class="ov-empty ov-ol">"Nadie te ha pegado todavía"</span> }.into_any()
        } else {
            quienes
                .into_iter()
                .map(|h| {
                    let cara = match &h.img {
                        Some(img) => view! { <img class="ov-chip-img" src=imagen(img, true) alt="" /> }.into_any(),
                        None => iniciales(&h.name).into_any(),
                    };
                    view! {
                        <div class="ov-chip">
                            <span class="ov-chip-mono">{cara}</span>
                            <span class="ov-chip-val ov-ol">{miles(h.dealt)}</span>
                        </div>
                    }
                })
                .collect_view()
                .into_any()
        };
        view! {
            <span class="ov-count ov-ol">{n}</span>
            {lista}
        }
    };
    view! {
        <div class="ov-tagrow">
            <Etiqueta texto="Daño de monstruos".to_string() />
        </div>
        <div class="ov-chips">{fichas}</div>
    }
}
