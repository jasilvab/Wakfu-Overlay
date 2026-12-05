//! Módulo «Enemigos» (anclado a la derecha): una ficha por monstruo con su parte del daño recibido
//! y la tarjeta grande del elegido (por defecto el jefe).

use leptos::prelude::*;
use wakfu_modelo::combate::Foe;

use super::formato::{iniciales, miles, pct};
use super::{estado, imagen};

/// El enemigo de la tarjeta grande: el elegido, si no el jefe, el de la caza o el primero.
fn elegido(foes: &[Foe], nombre: Option<&str>, jefe_caza: Option<&str>) -> Option<usize> {
    if foes.is_empty() {
        return None;
    }
    foes.iter()
        .position(|x| Some(x.name.as_str()) == nombre)
        .or_else(|| foes.iter().position(|x| x.boss))
        .or_else(|| jefe_caza.and_then(|j| foes.iter().position(|x| x.name == j)))
        .or(Some(0))
}

fn cara(img: &Option<String>, nombre: &str, clase: &'static str) -> AnyView {
    match img {
        Some(img) => view! { <img class=clase src=imagen(img, true) alt="" /> }.into_any(),
        None => view! { <span class="ov-mono">{iniciales(nombre)}</span> }.into_any(),
    }
}

#[component]
pub fn Enemigos() -> impl IntoView {
    let e = estado();
    move || {
        let (foes, jefe_caza) = e.vista.with(|v| {
            let v = v.as_ref();
            (
                v.and_then(|v| v.fight.as_ref()).map(|f| f.foes.clone()).unwrap_or_default(),
                v.and_then(|v| v.hunt.as_ref()).and_then(|h| h.boss.clone()),
            )
        });
        let nombre = e.enemigo.get();
        let Some(sel) = elegido(&foes, nombre.as_deref(), jefe_caza.as_deref()) else {
            return view! { <div class="ov-empty ov-ol">"Sin enemigos todavía"</div> }.into_any();
        };
        let tope = foes.iter().map(|x| x.received).max().filter(|&m| m != 0).unwrap_or(1);
        let total = foes.iter().map(|x| x.received).sum::<i64>();
        let fichas = foes
            .iter()
            .enumerate()
            .map(|(i, x)| {
                let n = x.name.clone();
                let ancho = (100.0 * x.received as f64 / tope as f64).max(6.0);
                view! {
                    <button
                        class={if i == sel { "ov-foe ov-foe-on" } else { "ov-foe" }}
                        data-tip=x.name.clone()
                        on:click=move |_| e.enemigo.set(Some(n.clone()))
                    >
                        {cara(&x.img, &x.name, "ov-foe-img")}
                        <span class="ov-foe-val">{format!("{}%", pct(x.received, total))}</span>
                        <span class="ov-hp" style=format!("width:calc({ancho}% - 4px)")></span>
                    </button>
                }
            })
            .collect_view();
        let s = &foes[sel];
        view! {
            <div class="ov-foes">
                {fichas}
                <div class="ov-boss">
                    <div>
                        <div class="ov-boss-name ov-ol">{s.name.clone()}</div>
                        <div class="ov-boss-sub">{format!("Recibió {} · hizo {}", miles(s.received), miles(s.dealt))}</div>
                    </div>
                    <span class="ov-boss-mono">{cara(&s.img, &s.name, "ov-boss-img")}</span>
                </div>
            </div>
        }
        .into_any()
    }
}
