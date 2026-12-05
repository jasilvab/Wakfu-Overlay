//! «Por personaje»: sus builds, el rendimiento real según los combates guardados y sus combos.

use std::collections::HashMap;

use leptos::prelude::*;
use wakfu_modelo::almacen::{Combo, Personaje};

use super::tarjeta::TarjetaBuild;
use super::{build_nueva, Acciones, Formulario};
use crate::app::datos::datos;
use crate::comun::{color_clase, fmt, ico, por_orden, Emblem, Icon, Vacio};
use crate::features::mazmorras::comun::personajes_ordenados;

#[component]
pub fn PorPersonaje(#[prop(into)] personaje: Signal<Option<Personaje>>, #[prop(into)] elegir: Callback<String>) -> impl IntoView {
    let d = datos();
    let acciones = expect_context::<Acciones>();

    move || {
        let Some(ch) = personaje.get() else {
            return view! {
                <Vacio titulo="Primero añade personajes" texto="Las builds, los combos y el rendimiento se guardan por personaje.">
                    <a class="btn primary" href="#personajes">
                        "Ir a Personajes"
                    </a>
                </Vacio>
            }
            .into_any();
        };
        let selector = personajes_ordenados(&d)
            .into_iter()
            .map(|c| {
                let marcado = c.id == ch.id;
                let id = c.id.clone();
                view! {
                    <button class="pick" style=format!("--c:{}", color_clase(&c.clase)) aria-pressed=marcado.to_string() on:click=move |_| elegir.run(id.clone())>
                        <Emblem cls=c.clase.clone() size=28 />
                        {c.nombre.clone()}
                    </button>
                }
            })
            .collect_view();

        let mut builds = d.builds.with(|l| l.iter().filter(|b| b.personaje_id.as_deref() == Some(ch.id.as_str())).cloned().collect::<Vec<_>>());
        builds.sort_by(por_orden);
        let ch2 = ch.clone();
        let ch3 = ch.clone();
        let lista_builds = if builds.is_empty() {
            view! {
                <Vacio
                    titulo=format!("Sin builds para {}", ch.nombre)
                    texto="Crea una con el editor, impórtala de Wakfuli o asigna a este personaje una build de la biblioteca."
                >
                    <div style="display:flex;gap:8px;flex-wrap:wrap;justify-content:center">
                        <button class="btn" on:click=move |_| acciones.editar.run(build_nueva(Some(&ch2)))>
                            "Nueva build"
                        </button>
                        <button class="btn primary" on:click=move |_| acciones.abrir.run(Formulario::Importar(Some(ch3.id.clone())))>
                            "Importar de Wakfuli"
                        </button>
                    </div>
                </Vacio>
            }
            .into_any()
        } else {
            view! {
                <div style="display:flex;flex-direction:column;gap:14px">
                    {builds.into_iter().map(|b| view! { <TarjetaBuild id=b.id /> }).collect_view()}
                </div>
            }
            .into_any()
        };

        // rendimiento: daño medio por combate guardado y los hechizos que más daño hicieron
        let (total, n, hechizos) = d.combates.with(|l| {
            let mut total = 0i64;
            let mut n = 0u32;
            let mut h: HashMap<String, i64> = HashMap::new();
            for f in l {
                if let Some(r) = f.pestanas.dano.iter().find(|r| r.nombre == ch.nombre) {
                    total += r.valor;
                    n += 1;
                    for s in &r.hechizos {
                        *h.entry(s.0.clone()).or_default() += s.1;
                    }
                }
            }
            let mut v: Vec<(String, i64)> = h.into_iter().collect();
            v.sort_by(|a, b| b.1.cmp(&a.1));
            v.truncate(5);
            (total, n, v)
        });
        let color = color_clase(&ch.clase);
        let tope = hechizos.first().map(|x| x.1).unwrap_or(1).max(1);
        let rendimiento = if n == 0 {
            view! {
                <p class="muted" style="margin:0">
                    {format!("Sin combates guardados de {} todavía. Guarda combates desde la pantalla Combates.", ch.nombre)}
                </p>
            }
            .into_any()
        } else {
            view! {
                <div style="display:flex;gap:26px;flex-wrap:wrap">
                    <div>
                        <div class="big num" style=format!("color:{color}")>{fmt(total as f64 / f64::from(n))}</div>
                        <small class="muted">"daño medio por combate"</small>
                    </div>
                    <div>
                        <div class="big num">{n}</div>
                        <small class="muted">"combates"</small>
                    </div>
                </div>
                {hechizos
                    .into_iter()
                    .map(|(s, v)| {
                        view! {
                            <div class="perf-row">
                                <div>
                                    <span>{s}</span>
                                    <b class="num">{fmt(v)}</b>
                                </div>
                                <div class="bar">
                                    <span style=format!("background:{color};width:{}%", 100 * v / tope)></span>
                                </div>
                            </div>
                        }
                    })
                    .collect_view()}
            }
            .into_any()
        };

        let mut combos: Vec<Combo> = d.combos.with(|l| l.iter().filter(|k| k.personaje_id.as_deref() == Some(ch.id.as_str())).cloned().collect());
        combos.sort_by(por_orden);
        let nk = combos.len();
        let pid = ch.id.clone();
        let lista_combos = combos
            .into_iter()
            .map(|k| {
                let ke = k.clone();
                let pasos = k.pasos.len();
                view! {
                    <div style="background:var(--ink-1);border-radius:12px;padding:12px;display:flex;flex-direction:column;gap:9px">
                        <div class="card-head">
                            <div>
                                <b>{k.nombre.clone()}</b>
                                {(k.origen == "log").then(|| view! { <span class="chip" style="margin-left:6px;font-size:10.5px">"del log"</span> })}
                            </div>
                            <button class="icon-btn" aria-label=format!("Editar {}", k.nombre) on:click=move |_| acciones.abrir.run(Formulario::Combo(ke.clone()))>
                                <Icon d=ico::EDIT />
                            </button>
                        </div>
                        <div class="steps">
                            {k.pasos
                                .iter()
                                .enumerate()
                                .map(|(i, s)| {
                                    view! {
                                        <span class="step">
                                            <i>{i + 1}</i>
                                            {s.clone()}
                                        </span>
                                        {(i + 1 < pasos)
                                            .then(|| {
                                                view! {
                                                    <span class="arrow">
                                                        <Icon d=ico::CHEV size=12 w=2.6 />
                                                    </span>
                                                }
                                            })}
                                    }
                                })
                                .collect_view()}
                        </div>
                        {(!k.notas.is_empty()).then(|| view! { <span class="muted">{k.notas.clone()}</span> })}
                    </div>
                }
            })
            .collect_view();

        view! {
            <div class="picker">{selector}</div>
            {lista_builds}
            <div class="cols3">
                <section class="card">
                    <div class="card-head">
                        <div>
                            <h3>"Rendimiento real"</h3>
                            <span class="muted">"Según los combates guardados"</span>
                        </div>
                    </div>
                    {rendimiento}
                </section>
                <section class="card">
                    <div class="card-head">
                        <div>
                            <h3>"Combos"</h3>
                            <span class="muted">{format!("{nk} guardados")}</span>
                        </div>
                        <button
                            class="btn sm primary"
                            on:click=move |_| {
                                acciones.abrir.run(Formulario::Combo(Combo { personaje_id: Some(pid.clone()), origen: "manual".into(), ..Default::default() }))
                            }
                        >
                            <Icon d=ico::PLUS />
                            "Nuevo"
                        </button>
                    </div>
                    {(nk == 0).then(|| view! { <p class="muted" style="margin:0">"Guarda la secuencia de hechizos que te funciona."</p> })}
                    {lista_combos}
                </section>
            </div>
        }
        .into_any()
    }
}
