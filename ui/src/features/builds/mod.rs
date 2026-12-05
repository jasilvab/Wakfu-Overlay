//! Pantalla «Builds y combos».
//!
//! - **Biblioteca**: todas las builds por franja de nivel y nombre, con filtros y el plan de farmeo.
//! - **Por personaje**: sus builds, el rendimiento real (combates guardados) y sus combos.
//! - **Editor** (a pantalla completa): piezas del catálogo del juego, engarces y runas,
//!   sublimaciones, aptitudes, totales calculados, avisos y daño estimado.
//! - **Importar de Wakfuli**: una sola petición, solo al pulsar «Importar».

pub mod catalogo;
mod combos;
pub mod demo;
mod editor;
mod farmeo;
pub mod fuente;
mod importar;
mod personaje;
mod tarjeta;

use leptos::prelude::*;
use wakfu_modelo::almacen::Combo;
use wakfu_modelo::builds::Build;

use crate::app::datos::datos;
use crate::comun::{etiqueta_franja, franja_de, ico, norm, Cabecera, Icon, Vacio, ESTADOS_BUILD};
use crate::features::mazmorras::comun::personajes_ordenados;
use combos::FormCombo;
use editor::Editor;
use farmeo::PlanFarmeo;
use importar::FormImportar;
use tarjeta::FilaBuild;

/// Qué ventana está abierta.
#[derive(Clone)]
pub enum Formulario {
    Importar(Option<String>),
    Combo(Combo),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Modo {
    Biblioteca,
    Personaje,
}

/// Build nueva para el editor (con el personaje, su clase y su nivel si se da).
pub fn build_nueva(personaje: Option<&wakfu_modelo::almacen::Personaje>) -> Build {
    Build {
        nombre: String::new(),
        clase: personaje.map(|c| c.clase.clone()).unwrap_or_default(),
        nivel: personaje.map(|c| c.nivel),
        personaje_id: personaje.map(|c| c.id.clone()),
        estado: "Objetivo".into(),
        origen: Some("editor".into()),
        ..Default::default()
    }
}

/// Lo que comparten las partes de la pantalla para abrir el editor y las ventanas.
#[derive(Clone, Copy)]
pub struct Acciones {
    pub editar: Callback<Build>,
    pub abrir: Callback<Formulario>,
}

#[component]
pub fn Vista() -> impl IntoView {
    let d = datos();
    let modo = RwSignal::new(Modo::Biblioteca);
    let elegido = RwSignal::new(None::<String>);
    let editando = RwSignal::new(None::<Build>);
    let form = RwSignal::new(None::<Formulario>);
    let acciones = Acciones { editar: Callback::new(move |b| editando.set(Some(b))), abrir: Callback::new(move |f| form.set(Some(f))) };
    provide_context(acciones);

    // personaje que se ve en «Por personaje»
    let personaje = Memo::new(move |_| {
        let l = personajes_ordenados(&d);
        let sel = elegido.get();
        sel.and_then(|id| l.iter().find(|c| c.id == id).cloned()).or_else(|| l.first().cloned())
    });
    let para_personaje = move || (modo.get() == Modo::Personaje).then(|| personaje.get()).flatten();

    let lista = move || {
        if let Some(b) = editando.get() {
            return view! { <Editor inicial=b al_cerrar=move |_| editando.set(None) /> }.into_any();
        }
        let pestanas = [(Modo::Biblioteca, "Biblioteca"), (Modo::Personaje, "Por personaje")]
            .into_iter()
            .map(|(k, l)| {
                view! {
                    <button role="tab" aria-pressed=move || (modo.get() == k).to_string() on:click=move |_| modo.set(k)>
                        {l}
                    </button>
                }
            })
            .collect_view();
        view! {
            <Cabecera
                kicker="Equipo"
                titulo="Builds y combos"
                sub="Tu biblioteca de builds ordenada por franja de nivel y nombre, con lo que te falta y en qué mazmorra se farmea cada pieza. Crea las tuyas con el catálogo del juego o impórtalas de Wakfuli."
            >
                <div style="display:flex;gap:8px;flex-wrap:wrap">
                    <button class="btn" on:click=move |_| editando.set(Some(build_nueva(para_personaje().as_ref())))>
                        <Icon d=ico::PLUS />
                        "Nueva build"
                    </button>
                    <button class="btn primary" on:click=move |_| form.set(Some(Formulario::Importar(para_personaje().map(|c| c.id))))>
                        <Icon d=ico::LINK />
                        "Importar de Wakfuli"
                    </button>
                </div>
            </Cabecera>
            <div class="seg" role="tablist" style="align-self:flex-start">
                {pestanas}
            </div>
            {move || match modo.get() {
                Modo::Biblioteca => view! { <Biblioteca /> }.into_any(),
                Modo::Personaje => view! { <personaje::PorPersonaje personaje=personaje elegir=move |id| elegido.set(Some(id)) /> }.into_any(),
            }}
        }
        .into_any()
    };

    view! {
        {lista}
        {move || {
            let cerrar = move |_| form.set(None);
            form.get()
                .map(|f| match f {
                    Formulario::Importar(pid) => view! { <FormImportar personaje=pid al_cerrar=cerrar /> }.into_any(),
                    Formulario::Combo(k) => view! { <FormCombo inicial=k al_cerrar=cerrar /> }.into_any(),
                })
        }}
    }
}

/// La biblioteca: filtros, builds por franja de nivel y el plan de farmeo de las que no están completas.
#[component]
fn Biblioteca() -> impl IntoView {
    let d = datos();
    let texto = RwSignal::new(String::new());
    let franja = RwSignal::new("todas".to_string());
    let clase = RwSignal::new(String::new());
    let estado = RwSignal::new(String::new());
    let abierta = RwSignal::new(None::<String>);

    let filtradas = Memo::new(move |_| {
        let q = norm(&texto.get());
        let (fr, cl, st) = (franja.get(), clase.get(), estado.get());
        d.builds.with(|l| {
            l.iter()
                .filter(|b| q.is_empty() || norm(&b.nombre).contains(&q) || b.autor.as_deref().is_some_and(|a| norm(a).contains(&q)))
                .filter(|b| fr == "todas" || franja_de(b.nivel).map(|i| i.to_string()).unwrap_or("-1".into()) == fr)
                .filter(|b| cl.is_empty() || b.clase == cl)
                .filter(|b| st.is_empty() || (if b.estado.is_empty() { "Objetivo" } else { b.estado.as_str() }) == st)
                .cloned()
                .collect::<Vec<_>>()
        })
    });

    let filtros = move || {
        let todas = d.builds.get();
        let mut cuenta: Vec<(Option<usize>, usize)> = Vec::new();
        for b in &todas {
            let f = franja_de(b.nivel);
            match cuenta.iter_mut().find(|x| x.0 == f) {
                Some(x) => x.1 += 1,
                None => cuenta.push((f, 1)),
            }
        }
        cuenta.sort_by(|a, b| b.0.map(|x| x as i64).unwrap_or(-1).cmp(&a.0.map(|x| x as i64).unwrap_or(-1)));
        let mut clases: Vec<String> = todas.iter().map(|b| b.clase.clone()).filter(|c| !c.is_empty()).collect();
        clases.sort();
        clases.dedup();
        let fr_actual = franja.get_untracked();
        let cl_actual = clase.get_untracked();
        let st_actual = estado.get_untracked();
        view! {
            <div class="filters">
                <input
                    class="inline-input"
                    type="search"
                    aria-label="Buscar build por nombre"
                    placeholder="Buscar por nombre o autor"
                    prop:value=move || texto.get()
                    on:input=move |ev| texto.set(event_target_value(&ev))
                />
                <select class="status-select" aria-label="Franja de nivel" on:change=move |ev| franja.set(event_target_value(&ev))>
                    <option value="todas" selected=fr_actual == "todas">
                        {format!("Todas las franjas ({})", todas.len())}
                    </option>
                    {cuenta
                        .into_iter()
                        .map(|(f, n)| {
                            let v = f.map(|i| i.to_string()).unwrap_or("-1".into());
                            let sel = v == fr_actual;
                            view! {
                                <option value=v selected=sel>
                                    {format!("{} ({n})", etiqueta_franja(f))}
                                </option>
                            }
                        })
                        .collect_view()}
                </select>
                <select class="status-select" aria-label="Clase" on:change=move |ev| clase.set(event_target_value(&ev))>
                    <option value="" selected=cl_actual.is_empty()>
                        "Todas las clases"
                    </option>
                    {clases
                        .into_iter()
                        .map(|c| {
                            let sel = c == cl_actual;
                            view! {
                                <option value=c.clone() selected=sel>
                                    {c.clone()}
                                </option>
                            }
                        })
                        .collect_view()}
                </select>
                <select class="status-select" aria-label="Estado" on:change=move |ev| estado.set(event_target_value(&ev))>
                    <option value="" selected=st_actual.is_empty()>
                        "Cualquier estado"
                    </option>
                    {ESTADOS_BUILD
                        .iter()
                        .map(|s| {
                            view! {
                                <option value=*s selected=*s == st_actual>
                                    {*s}
                                </option>
                            }
                        })
                        .collect_view()}
                </select>
            </div>
        }
    };

    let grupos = move || {
        let mut l = filtradas.get();
        if l.is_empty() {
            return view! { <p class="muted" style="margin:0">"Ninguna build coincide con esos filtros."</p> }.into_any();
        }
        l.sort_by(|a, b| {
            let fa = franja_de(a.nivel).map(|x| x as i64).unwrap_or(-1);
            let fb = franja_de(b.nivel).map(|x| x as i64).unwrap_or(-1);
            fb.cmp(&fa).then_with(|| crate::comun::comparar_texto(&a.nombre, &b.nombre))
        });
        let mut por: Vec<(Option<usize>, Vec<Build>)> = Vec::new();
        for b in l {
            let f = franja_de(b.nivel);
            match por.iter_mut().find(|x| x.0 == f) {
                Some(x) => x.1.push(b),
                None => por.push((f, vec![b])),
            }
        }
        por.into_iter()
            .map(|(f, lista)| {
                let n = lista.len();
                view! {
                    <section class="fr-group">
                        <div class="section-title">
                            <h2>{etiqueta_franja(f)}</h2>
                            <span class="rule"></span>
                            <span class="muted num" style="font-weight:700">
                                {format!("{n} {}", if n == 1 { "build" } else { "builds" })}
                            </span>
                        </div>
                        {lista
                            .into_iter()
                            .map(|b| {
                                let id = b.id.clone();
                                let id2 = b.id.clone();
                                view! {
                                    <FilaBuild
                                        id=b.id.clone()
                                        abierta=Signal::derive(move || abierta.get().as_deref() == Some(id.as_str()))
                                        al_tocar=move |_| abierta.update(|a| *a = if a.as_deref() == Some(id2.as_str()) { None } else { Some(id2.clone()) })
                                    />
                                }
                            })
                            .collect_view()}
                    </section>
                }
            })
            .collect_view()
            .into_any()
    };

    let plan = move || {
        let pendientes: Vec<Build> = filtradas.get().into_iter().filter(|b| b.activa()).collect();
        let n = pendientes.len();
        (n > 0).then(|| {
            view! {
                <section class="card">
                    <div class="card-head">
                        <div>
                            <h3>"Plan de farmeo"</h3>
                            <span class="muted">
                                {format!(
                                    "Lo que te falta de las {n} {} sin completar de esta lista, agrupado por mazmorra.",
                                    if n == 1 { "build" } else { "builds" },
                                )}
                            </span>
                        </div>
                    </div>
                    <PlanFarmeo builds=pendientes con_build={n > 1} />
                </section>
            }
        })
    };

    move || {
        if d.builds.with(Vec::is_empty) {
            return view! {
                <Vacio
                    titulo="La biblioteca está vacía"
                    texto="Crea una build con «Nueva build» (usa el catálogo del juego) o busca en Wakfuli una de tu clase y nivel e impórtala con su enlace."
                />
            }
            .into_any();
        }
        view! {
            {filtros}
            {grupos}
            {plan}
        }
        .into_any()
    }
}
