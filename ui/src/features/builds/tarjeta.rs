//! Tarjeta de una build (estado, personaje, piezas que tienes, dónde se consiguen, totales…) y la
//! fila plegable de la biblioteca que la abre.

use leptos::prelude::*;
use serde_json::json;
use wakfu_modelo::builds::Build;
use wakfu_modelo::calculo::Totales;

use super::farmeo::PlanFarmeo;
use super::{fuente, Acciones};
use crate::app::datos::datos;
use crate::comun::{etiqueta_franja, fmt, franja_de, ico, lanzar, rareza, recurso, Emblem, Icon, ESTADOS_BUILD};
use crate::features::mazmorras::comun::personajes_ordenados;

/// (las que tienes, total) de piezas y sublimaciones.
pub fn progreso(b: &Build) -> (usize, usize) {
    let tengo = b.piezas.iter().filter(|p| p.tengo).count() + b.sublimaciones.iter().filter(|s| s.tengo).count();
    (tengo, b.piezas.len() + b.sublimaciones.len())
}

/// Imagen de un objeto (se oculta si no está descargada).
#[component]
pub fn ImagenObjeto(gfx: Option<u32>, #[prop(default = 36)] size: u32) -> impl IntoView {
    gfx.map(|g| {
        view! {
            <img
                class="obj-img"
                src=recurso(&format!("img/objetos/{g}.png"))
                width=size
                height=size
                alt=""
                loading="lazy"
                on:error=|ev| {
                    use wasm_bindgen::JsCast;
                    if let Some(el) = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) {
                        let _ = el.style().set_property("visibility", "hidden");
                    }
                }
            />
        }
    })
}

/// Fila de la biblioteca; al tocarla se despliega la tarjeta.
#[component]
pub fn FilaBuild(id: String, #[prop(into)] abierta: Signal<bool>, #[prop(into)] al_tocar: Callback<()>) -> impl IntoView {
    let d = datos();
    let id = StoredValue::new(id);
    let build = Memo::new(move |_| d.builds.with(|l| l.iter().find(|b| b.id == id.get_value()).cloned()));
    move || {
        let b = build.get()?;
        let pj = b.personaje_id.as_ref().and_then(|pid| d.personajes.with(|l| l.iter().find(|c| &c.id == pid).map(|c| c.nombre.clone())));
        let (tengo, total) = progreso(&b);
        let mut sub = vec![
            if b.clase.is_empty() { "Sin clase".to_string() } else { b.clase.clone() },
            format!("Nv. {}", b.nivel.map(|n| n.to_string()).unwrap_or("?".into())),
            pj.map(|n| format!("para {n}")).unwrap_or("sin personaje".into()),
        ];
        if let Some(a) = b.autor.as_ref().filter(|a| !a.is_empty()) {
            sub.push(format!("de {a}"));
        }
        let estado = if b.estado.is_empty() { "Objetivo".to_string() } else { b.estado.clone() };
        let inicial = b.nombre.chars().next().map(|c| c.to_string()).unwrap_or("?".into());
        Some(view! {
            <div class=move || if abierta.get() { "brow-wrap open" } else { "brow-wrap" }>
                <button class="brow" aria-expanded=move || abierta.get().to_string() on:click=move |_| al_tocar.run(())>
                    {if b.clase.is_empty() {
                        view! { <span class="avatar" style="width:34px;height:34px">{inicial}</span> }.into_any()
                    } else {
                        view! { <Emblem cls=b.clase.clone() size=34 /> }.into_any()
                    }}
                    <span class="brow-main">
                        <b>{b.nombre.clone()}</b>
                        <small>{sub.join(" · ")}</small>
                    </span>
                    {(total > 0)
                        .then(|| {
                            view! {
                                <span class="brow-prog">
                                    <span class="num">{format!("{tengo}/{total}")}</span>
                                    <span class="bar">
                                        <span style=format!("width:{}%", 100 * tengo / total)></span>
                                    </span>
                                </span>
                            }
                        })}
                    <span class={if estado == "Completa" { "chip good" } else { "chip" }}>{estado.clone()}</span>
                    <span class="brow-chev" aria-hidden="true">
                        <Icon d=ico::CHEV size=14 w=2.6 />
                    </span>
                </button>
                {move || abierta.get().then(|| view! { <TarjetaBuild id=id.get_value() /> })}
            </div>
        })
    }
}

/// Las características principales calculadas (PdV, PA, PM, PW, crítico y el mejor dominio).
fn resumen_totales(t: &Totales) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = ["pv", "pa", "pm", "pw", "golpe_critico"]
        .iter()
        .filter_map(|k| t.stat(k))
        .map(|s| (s.nombre.clone(), if s.pct { format!("{} %", fmt(s.total)) } else { fmt(s.total) }))
        .collect();
    if let Some(s) = ["dom_fuego", "dom_agua", "dom_tierra", "dom_aire"].iter().filter_map(|k| t.stat(k)).max_by_key(|s| s.total) {
        v.push((s.nombre.clone(), fmt(s.total)));
    }
    for k in ["dom_mele", "dom_distancia", "dom_critico", "dom_espalda"] {
        if let Some(s) = t.stat(k).filter(|s| s.total > 0) {
            v.push((s.nombre.clone(), fmt(s.total)));
        }
    }
    v
}

#[component]
pub fn TarjetaBuild(id: String) -> impl IntoView {
    let d = datos();
    let acciones = expect_context::<Acciones>();
    let id = StoredValue::new(id);
    let build = Memo::new(move |_| d.builds.with(|l| l.iter().find(|b| b.id == id.get_value()).cloned()));
    let ver_efectos = RwSignal::new(false);
    let ver_farmeo = RwSignal::new(false);
    let totales = RwSignal::new(None::<Totales>);

    // totales calculados (como en el editor), cuando cambia la build
    Effect::new(move |_| {
        let Some(b) = build.get() else { return };
        leptos::task::spawn_local(async move {
            if let Ok(t) = fuente::calcular(&b).await {
                let _ = totales.try_set(Some(t));
            }
        });
    });

    let actualizar = move |cambios: serde_json::Value| {
        let bid = id.get_value();
        lanzar(async move {
            d.actualizar::<Build>(&bid, cambios).await?;
            Ok(())
        });
    };
    let alternar = move |indice: usize, sublimacion: bool, tengo: bool| {
        let bid = id.get_value();
        lanzar(async move {
            d.pieza_tengo(&bid, indice, sublimacion, tengo).await?;
            Ok(())
        });
    };

    move || {
        let b = build.get()?;
        let pj = b.personaje_id.as_ref().and_then(|pid| d.personajes.with(|l| l.iter().find(|c| &c.id == pid).cloned()));
        let (tengo, total) = progreso(&b);
        let fr = franja_de(b.nivel);
        let be = b.clone();
        let estado = if b.estado.is_empty() { "Objetivo".to_string() } else { b.estado.clone() };
        let pid = b.personaje_id.clone().unwrap_or_default();
        let otra_clase = pj.as_ref().filter(|c| !b.clase.is_empty() && !c.clase.is_empty() && c.clase != b.clase).map(|c| (c.nombre.clone(), c.clase.clone()));

        let piezas = (!b.piezas.is_empty()).then(|| {
            let items = b
                .piezas
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    let (nr, cr) = rareza(&p.rareza);
                    let t = p.tengo;
                    let efectos = p.efectos.join(" · ");
                    view! {
                        <button
                            class=if t { "item have" } else { "item" }
                            style=format!("--r:{cr}")
                            aria-pressed=t.to_string()
                            title=if t { "La tienes. Toca para desmarcar." } else { "Toca cuando la consigas." }
                            on:click=move |_| alternar(i, false, !t)
                        >
                            <span class="item-top">
                                <ImagenObjeto gfx=p.gfx size=28 />
                                <small>{if p.ranura_nombre.is_empty() { wakfu_modelo::catalogo::ranura_nombre(&p.ranura) } else { p.ranura_nombre.clone() }}</small>
                                {t.then(|| view! { <span class="item-ok"><Icon d=ico::CHECK size=12 w=3.0 /></span> })}
                            </span>
                            <b>{p.nombre.clone()}</b>
                            <small style="color:var(--r)">{format!("{nr}{}", p.nivel.map(|n| format!(" · Nv. {n}")).unwrap_or_default())}</small>
                            {move || ver_efectos.get().then(|| view! { <span class="item-fx">{efectos.clone()}</span> })}
                        </button>
                    }
                })
                .collect_view();
            view! {
                <div>
                    <div style="display:flex;align-items:center;gap:8px;margin-bottom:8px;flex-wrap:wrap">
                        <b style="flex:1">"Equipo"</b>
                        <span class="muted" style="font-size:12px">"Toca una pieza cuando la tengas"</span>
                        <button class="btn sm ghost" on:click=move |_| ver_efectos.update(|x| *x = !*x)>
                            {move || if ver_efectos.get() { "Ocultar efectos" } else { "Ver efectos" }}
                        </button>
                    </div>
                    <div class="items">{items}</div>
                </div>
            }
        });
        let sublis = (!b.sublimaciones.is_empty()).then(|| {
            let l = b
                .sublimaciones
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let (_, cr) = rareza(&s.rareza);
                    let t = s.tengo;
                    view! {
                        <button class=if t { "subli have" } else { "subli" } style=format!("--r:{cr}") aria-pressed=t.to_string() on:click=move |_| alternar(i, true, !t)>
                            {t.then(|| view! { <Icon d=ico::CHECK size=12 w=3.0 /> })}
                            {s.nombre.clone()}
                        </button>
                    }
                })
                .collect_view();
            view! {
                <div>
                    <b style="display:block;margin-bottom:8px">"Sublimaciones"</b>
                    <div style="display:flex;flex-wrap:wrap;gap:6px">{l}</div>
                </div>
            }
        });
        let bf = b.clone();
        let farmeo = (total > 0).then(|| {
            view! {
                <div>
                    <div style="display:flex;align-items:center;gap:8px;margin-bottom:8px">
                        <b style="flex:1">"Dónde conseguir cada pieza"</b>
                        <button class="btn sm" aria-expanded=move || ver_farmeo.get().to_string() on:click=move |_| ver_farmeo.update(|x| *x = !*x)>
                            {move || if ver_farmeo.get() { "Ocultar" } else { "Ver por mazmorra" }}
                        </button>
                    </div>
                    {move || ver_farmeo.get().then(|| view! { <PlanFarmeo builds=vec![bf.clone()] /> })}
                </div>
            }
        });
        let calculados = move || {
            totales.get().filter(|_| !b.piezas.is_empty()).map(|t| {
                let celdas = resumen_totales(&t)
                    .into_iter()
                    .map(|(k, v)| {
                        view! {
                            <div>
                                <small>{k}</small>
                                <b class="num">{v}</b>
                            </div>
                        }
                    })
                    .collect_view();
                view! {
                    <div>
                        <b style="display:block;margin-bottom:8px">
                            "Características calculadas "
                            <span class="muted" style="font-weight:600;font-size:12px">
                                {format!("(nivel {}, con base, aptitudes y runas)", t.nivel)}
                            </span>
                        </b>
                        <div class="statgrid totals">{celdas}</div>
                    </div>
                }
            })
        };
        let wakfuli = (!b.totales_wakfuli.is_empty()).then(|| {
            let celdas = b
                .totales_wakfuli
                .iter()
                .take(16)
                .map(|t| {
                    view! {
                        <div>
                            <small>{t.nombre.clone()}</small>
                            <b class="num">{fmt(t.valor)}</b>
                        </div>
                    }
                })
                .collect_view();
            view! {
                <div>
                    <b style="display:block;margin-bottom:8px">
                        "Estadísticas del equipo según Wakfuli "
                        <span class="muted" style="font-weight:600;font-size:12px">"(solo objetos, sin aptitudes ni base)"</span>
                    </b>
                    <div class="statgrid totals">{celdas}</div>
                </div>
            }
        });
        let objetivos = (!b.objetivos.is_empty()).then(|| {
            let celdas = b
                .objetivos
                .iter()
                .map(|s| {
                    view! {
                        <div>
                            <small>{s.nombre.clone()}</small>
                            <b>{s.valor.clone()}</b>
                        </div>
                    }
                })
                .collect_view();
            view! {
                <div>
                    <b style="display:block;margin-bottom:8px">"Objetivos propios"</b>
                    <div class="statgrid">{celdas}</div>
                </div>
            }
        });

        Some(view! {
            <article class="card build">
                <div class="card-head">
                    {(!b.clase.is_empty()).then(|| view! { <Emblem cls=b.clase.clone() size=40 /> })}
                    <div style="flex:1;min-width:0">
                        <h3>{b.nombre.clone()}</h3>
                        <div style="display:flex;flex-wrap:wrap;gap:6px;margin-top:5px;align-items:center">
                            {(b.origen.as_deref() == Some("wakfuli")).then(|| view! { <span class="chip" style="color:var(--wakfu)">"Wakfuli"</span> })}
                            {(b.origen.as_deref() == Some("editor")).then(|| view! { <span class="chip" style="color:var(--gold)">"Editor"</span> })}
                            {(!b.clase.is_empty() || b.nivel.is_some())
                                .then(|| {
                                    view! {
                                        <span class="chip">
                                            {format!(
                                                "{} · Nv. {}",
                                                if b.clase.is_empty() { "Sin clase" } else { &b.clase },
                                                b.nivel.map(|n| n.to_string()).unwrap_or("?".into()),
                                            )}
                                        </span>
                                    }
                                })}
                            {fr.map(|_| view! { <span class="chip outline">{format!("Franja {}", etiqueta_franja(fr).trim_start_matches("Nv. "))}</span> })}
                            {b.autor.clone().filter(|a| !a.is_empty()).map(|a| view! { <span class="muted" style="font-size:12px">{format!("de {a}")}</span> })}
                            {(!b.url.is_empty())
                                .then(|| {
                                    view! {
                                        <a href=b.url.clone() target="_blank" rel="noopener" style="font-size:12.5px">
                                            "Abrir en la página"
                                        </a>
                                    }
                                })}
                        </div>
                    </div>
                    <select class="status-select" aria-label="Estado de la build" on:change=move |ev| actualizar(json!({ "estado": event_target_value(&ev) }))>
                        {ESTADOS_BUILD
                            .iter()
                            .map(|s| {
                                view! {
                                    <option value=*s selected=*s == estado>
                                        {*s}
                                    </option>
                                }
                            })
                            .collect_view()}
                    </select>
                    <button class="btn sm" aria-label=format!("Editar {}", b.nombre) on:click=move |_| acciones.editar.run(be.clone())>
                        <Icon d=ico::EDIT />
                        "Editar"
                    </button>
                </div>
                <div style="display:flex;align-items:center;gap:10px;flex-wrap:wrap">
                    <span class="muted" style="font-weight:700;font-size:12.5px">"Personaje"</span>
                    <select
                        class="status-select"
                        aria-label="Personaje de la build"
                        on:change=move |ev| {
                            let v = event_target_value(&ev);
                            actualizar(json!({ "personaje_id": if v.is_empty() { None } else { Some(v) } }));
                        }
                    >
                        <option value="" selected=pid.is_empty()>
                            "Ninguno"
                        </option>
                        {personajes_ordenados(&d)
                            .into_iter()
                            .map(|c| {
                                let sel = c.id == pid;
                                view! {
                                    <option value=c.id.clone() selected=sel>
                                        {format!("{} · {} {}", c.nombre, c.clase, c.nivel)}
                                    </option>
                                }
                            })
                            .collect_view()}
                    </select>
                    {otra_clase.map(|(n, c)| view! { <span class="err-text" style="margin:0">{format!("Esta build es de {}; {n} es {c}.", b.clase)}</span> })}
                </div>
                {(total > 0)
                    .then(|| {
                        view! {
                            <div>
                                <div style="display:flex;justify-content:space-between;font-weight:800;font-size:13px;margin-bottom:6px">
                                    <span>"Conseguido"</span>
                                    <span class="num">{format!("{tengo} / {total}")}</span>
                                </div>
                                <div class="bar">
                                    <span style=format!("width:{}%", 100 * tengo / total)></span>
                                </div>
                            </div>
                        }
                    })}
                {piezas}
                {sublis}
                {farmeo}
                {calculados}
                {wakfuli}
                {objetivos}
                {(!b.notas.is_empty()).then(|| view! { <p class="muted" style="margin:0">{b.notas.clone()}</p> })}
            </article>
        })
    }
}
