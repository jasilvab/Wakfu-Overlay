//! «¿Quiénes la hicieron?» del formulario de pasada: equipos de un toque, personajes por cuenta,
//! amigos y «Guardar como equipo».

use leptos::prelude::*;
use wakfu_modelo::almacen::{Equipo, Pasada, PREFIJO_AMIGO};

use super::comun::{equipo_de, personajes_ordenados};
use crate::app::datos::datos;
use crate::comun::{ico, lanzar, por_orden, Emblem, Icon};

#[component]
pub fn SelectorPersonajes(f: RwSignal<Pasada>) -> impl IntoView {
    let d = datos();
    let nombre_equipo = RwSignal::new(None::<String>);
    let nombrando = Memo::new(move |_| nombre_equipo.with(Option::is_some));
    let n = Memo::new(move |_| f.with(|p| p.personajes.len() + p.amigos.len()));
    let actual = Memo::new(move |_| {
        if n.get() == 0 {
            return None;
        }
        f.with(|p| d.equipos.with(|e| equipo_de(&p.personajes, &p.amigos, e).cloned()))
    });

    let guardar_equipo = move || {
        let nombre = nombre_equipo.get_untracked().unwrap_or_default().trim().to_string();
        if nombre.is_empty() {
            return;
        }
        let (pjs, amigos) = f.with_untracked(|p| (p.personajes.clone(), p.amigos.clone()));
        let miembros = pjs.into_iter().chain(amigos.into_iter().map(|a| format!("{PREFIJO_AMIGO}{a}"))).collect();
        let e = Equipo { nombre, miembros, orden: js_sys::Date::now(), ..Default::default() };
        lanzar(async move {
            d.guardar(e).await?;
            nombre_equipo.set(None);
            Ok(())
        });
    };

    let equipos = move || {
        let mut l = d.equipos.get();
        l.sort_by(por_orden);
        (!l.is_empty()).then(|| {
            view! {
                <div class="team-row">
                    <span class="muted" style="font-weight:700">
                        "Equipos"
                    </span>
                    {l
                        .into_iter()
                        .map(|g| {
                            let id = g.id.clone();
                            let (pjs, amigos) = (g.personajes(), g.amigos());
                            view! {
                                <button
                                    type="button"
                                    class="chip-btn"
                                    aria-pressed=move || actual.with(|a| a.as_ref().is_some_and(|a| a.id == id)).to_string()
                                    on:click=move |_| {
                                        f.update(|p| {
                                            p.personajes = pjs.clone();
                                            p.amigos = amigos.clone();
                                        })
                                    }
                                >
                                    {g.nombre.clone()}
                                </button>
                            }
                        })
                        .collect_view()}
                    {move || {
                        (n.get() > 0)
                            .then(|| {
                                view! {
                                    <button
                                        type="button"
                                        class="chip-btn ghost"
                                        on:click=move |_| {
                                            f.update(|p| {
                                                p.personajes.clear();
                                                p.amigos.clear();
                                            })
                                        }
                                    >
                                        "Quitar todos"
                                    </button>
                                }
                            })
                    }}
                </div>
            }
        })
    };

    let cuentas = move || {
        let pjs = personajes_ordenados(&d);
        let mut cuentas: Vec<u32> = pjs.iter().map(|c| c.cuenta.max(1)).collect();
        cuentas.dedup();
        cuentas
            .into_iter()
            .map(|cuenta| {
                let botones = pjs
                    .iter()
                    .filter(|c| c.cuenta.max(1) == cuenta)
                    .map(|c| {
                        let (id, id2) = (c.id.clone(), c.id.clone());
                        view! {
                            <button
                                type="button"
                                aria-pressed=move || f.with(|p| p.personajes.contains(&id)).to_string()
                                on:click=move |_| {
                                    f.update(|p| {
                                        if let Some(i) = p.personajes.iter().position(|x| *x == id2) {
                                            p.personajes.remove(i);
                                        } else {
                                            p.personajes.push(id2.clone());
                                        }
                                    })
                                }
                            >
                                <Emblem cls=c.clase.clone() size=26 round=true />
                                {c.nombre.clone()}
                                <small class="muted">{c.nivel}</small>
                            </button>
                        }
                    })
                    .collect_view();
                view! {
                    <div class="pick-block">
                        <small>{format!("Cuenta {cuenta}")}</small>
                        <div class="member-pick">{botones}</div>
                    </div>
                }
            })
            .collect_view()
    };

    let amigos = move || {
        let mut l = d.amigos.get();
        l.sort_by(por_orden);
        (!l.is_empty()).then(|| {
            let botones = l
                .into_iter()
                .map(|a| {
                    let (id, id2) = (a.id.clone(), a.id.clone());
                    let cara = match &a.clase {
                        Some(c) => view! { <Emblem cls=c.clone() size=26 round=true /> }.into_any(),
                        None => view! { <span class="avatar">{a.nombre.chars().next().map(String::from)}</span> }.into_any(),
                    };
                    view! {
                        <button
                            type="button"
                            aria-pressed=move || f.with(|p| p.amigos.contains(&id)).to_string()
                            on:click=move |_| {
                                f.update(|p| {
                                    if let Some(i) = p.amigos.iter().position(|x| *x == id2) {
                                        p.amigos.remove(i);
                                    } else {
                                        p.amigos.push(id2.clone());
                                    }
                                })
                            }
                        >
                            {cara}
                            {a.nombre.clone()}
                        </button>
                    }
                })
                .collect_view();
            view! {
                <div class="pick-block">
                    <small>"Amigos"</small>
                    <div class="member-pick">{botones}</div>
                </div>
            }
        })
    };

    let estado = move || {
        let n = n.get();
        let mut t = if n == 0 {
            "Elige al menos un personaje".to_string()
        } else {
            format!("{n}{}", if n == 1 { " personaje" } else { " en el grupo" })
        };
        if n > 6 {
            t.push_str(" · en Wakfu el máximo es 6");
        }
        if let Some(e) = actual.get() {
            t.push_str(&format!(" · equipo «{}»", e.nombre));
        }
        view! {
            <span class={if n > 6 { "err-text" } else { "muted" }} style="font-weight:700">
                {t}
            </span>
        }
    };

    let guardar_como = move || {
        (actual.get().is_none() && n.get() > 1).then(|| {
            if !nombrando.get() {
                view! {
                    <button type="button" class="btn sm ghost" on:click=move |_| nombre_equipo.set(Some(String::new()))>
                        <Icon d=ico::PLUS />
                        "Guardar como equipo"
                    </button>
                }
                .into_any()
            } else {
                view! {
                    <span class="team-name">
                        <input
                            class="inline-input"
                            aria-label="Nombre del equipo"
                            placeholder="Nombre del equipo"
                            prop:value=move || nombre_equipo.get().unwrap_or_default()
                            on:input=move |ev| nombre_equipo.set(Some(event_target_value(&ev)))
                            on:keydown=move |ev| {
                                if ev.key() == "Enter" {
                                    ev.prevent_default();
                                    guardar_equipo();
                                }
                            }
                        />
                        <button type="button" class="btn sm" on:click=move |_| guardar_equipo()>
                            "Guardar"
                        </button>
                    </span>
                }
                .into_any()
            }
        })
    };

    view! {
        <div class="field">
            "¿Quiénes la hicieron?"
            {equipos}
            {cuentas}
            {amigos}
            <div class="team-foot">{estado}{guardar_como}</div>
        </div>
    }
}
