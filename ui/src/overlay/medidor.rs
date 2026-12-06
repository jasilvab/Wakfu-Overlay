//! Módulo «Medidor»: pestañas daño/curas/armadura/tanqueo, medallas, caras de clase y detalle por
//! personaje (por turno y fuentes).

use leptos::prelude::*;
use wakfu_modelo::combate::{Row, TABS};

use super::edicion::Etiqueta;
use super::formato::{aclarar, color_nombre, iniciales, miles, pct};
use super::{estado, imagen, Estado};

/// palabra de cada pestaña para «Nadie tiene … en este combate»
const PALABRAS: [&str; 4] = ["daño", "curas", "armadura", "daño recibido"];

/// Cara redonda: clase (imagen con el color de la clase), monstruo o iniciales.
fn emblema(r: &Row) -> AnyView {
    let color = r.color.clone().unwrap_or_else(|| color_nombre(&r.actor).to_string());
    match (&r.img, r.breed) {
        (Some(img), Some(_)) => view! {
            <span class="ov-emb" style=format!("background:{color}")>
                <img class="ov-emb-img" src=imagen(img, false) alt="" />
            </span>
        }
        .into_any(),
        (Some(img), None) => view! {
            <span class="ov-emb" style="background:#1B3F49">
                <img class="ov-emb-mob" src=imagen(img, true) alt="" />
            </span>
        }
        .into_any(),
        _ => view! { <span class="ov-emb" style=format!("background:{color}")>{iniciales(&r.actor)}</span> }.into_any(),
    }
}

fn fila(e: Estado, i: usize, r: Row, total: i64, nombres: bool, abierto: bool) -> impl IntoView {
    let color = r.color.clone().unwrap_or_else(|| color_nombre(&r.actor).to_string());
    let puesto = if i < 3 {
        view! { <span class=format!("ov-medal ov-m{}", i + 1)>{i + 1}</span> }.into_any()
    } else {
        view! { <span class="ov-rk ov-ol">{format!("{}°", i + 1)}</span> }.into_any()
    };
    let quien = nombres.then(|| view! { <span class="ov-who ov-ol">{format!("{} · {}%", r.actor, pct(r.total, total))}</span> });
    let actor = r.actor.clone();
    let alternar = move |_| {
        let a = actor.clone();
        e.abierto.update(|ab| *ab = if ab.as_deref() == Some(a.as_str()) { None } else { Some(a) });
    };
    let detalle = abierto.then(|| {
        let cabeza = if r.turns > 0 {
            let por_turno = (r.total as f64 / r.turns as f64).floor() as i64;
            format!("{} por turno · {} turno{}", miles(por_turno), r.turns, if r.turns != 1 { "s" } else { "" })
        } else {
            r.class.clone().unwrap_or_else(|| "Detalle".into())
        };
        let fuentes = r
            .sources
            .iter()
            .map(|(k, v)| {
                view! {
                    <div class="ov-d-row">
                        <span class="ov-d-name">{k.clone()}</span>
                        <span>{miles(*v)}</span>
                        <span class="ov-d-pct">{format!("{}%", pct(*v, r.total))}</span>
                    </div>
                }
            })
            .collect_view();
        view! {
            <div class="ov-detail">
                <div class="ov-d-head">{cabeza}</div>
                {fuentes}
            </div>
        }
    });
    view! {
        <div>
            <button class="ov-row" on:click=alternar>
                {emblema(&r)}
                {puesto}
                <span class="ov-val ov-ol" style=format!("color:{}", aclarar(&color, 0.45))>
                    {miles(r.total)}
                </span>
                {quien}
            </button>
            {detalle}
        </div>
    }
}

#[component]
pub fn Medidor() -> impl IntoView {
    let e = estado();
    let poner = move |i: usize| {
        e.pestana.set(i % TABS.len());
        e.abierto.set(None);
    };
    let puntos = (0..TABS.len())
        .map(|i| {
            view! {
                <button
                    class=move || if e.pestana.get() == i { "ov-tdot ov-tdot-on" } else { "ov-tdot" }
                    aria-label=TABS[i].1
                    on:click=move |_| poner(i)
                ></button>
            }
        })
        .collect_view();
    let titulo = Signal::derive(move || TABS[e.pestana.get() % TABS.len()].1.to_string());
    let filas = move || {
        let t = e.pestana.get() % TABS.len();
        let nombres = e.opciones.with(|o| o.nombres);
        let abierto = e.abierto.get();
        let (hay_combate, filas) = e.vista.with(|v| match v.as_ref().and_then(|v| v.fight.as_ref()) {
            Some(f) => (true, f.tabs.get(t).cloned().unwrap_or_default()),
            None => (false, Vec::new()),
        });
        if filas.is_empty() {
            let texto = if hay_combate { format!("Nadie tiene {} en este combate", PALABRAS[t]) } else { "Esperando combate…".into() };
            return view! { <div class="ov-empty ov-ol">{texto}</div> }.into_any();
        }
        let total = filas.iter().map(|r| r.total).sum::<i64>();
        filas
            .into_iter()
            .enumerate()
            .map(|(i, r)| {
                let abierto = abierto.as_deref() == Some(r.actor.as_str());
                fila(e, i, r, total, nombres, abierto)
            })
            .collect_view()
            .into_any()
    };
    view! {
        <div class="ov-tagrow">
            <Etiqueta texto=titulo />
            <button class="ov-arrow" aria-label="Pestaña anterior" on:click=move |_| poner(e.pestana.get_untracked() + TABS.len() - 1)>
                "‹"
            </button>
            <div class="ov-tdots">{puntos}</div>
            <button class="ov-arrow" aria-label="Pestaña siguiente" on:click=move |_| poner(e.pestana.get_untracked() + 1)>
                "›"
            </button>
        </div>
        <div class="ov-rows">{filas}</div>
    }
}
