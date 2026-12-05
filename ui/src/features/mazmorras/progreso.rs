//! Pestaña «Progreso por personaje»: tabla de mazmorras × personajes con la estasis más alta.

use leptos::prelude::*;
use wakfu_modelo::almacen::{Mazmorra, Pasada, FRANJAS_MODULOX};

use super::comun::{nueva_pasada, personajes_ordenados};
use super::farmeo::piezas_que_faltan;
use super::Formulario;
use crate::app::datos::datos;
use crate::comun::{
    etiqueta_franja, fmt_dia, franja_de, franja_modulox, ico, norm, orden_mazmorra, personajes_pasada, Emblem, Icon, InsigniaEstasis,
    Opciones, COLOR_TRAMO,
};

fn grupo(m: &Mazmorra) -> String {
    match m.tipo.as_str() {
        "mision" | "evento" => m.tipo.clone(),
        _ => franja_de(m.nivel).map(|i| i.to_string()).unwrap_or("-1".into()),
    }
}

fn nombre_grupo(k: &str) -> String {
    match k {
        "mision" => "Mazmorras de misión".into(),
        "evento" => "Mazmorras de evento".into(),
        k => etiqueta_franja(k.parse::<usize>().ok()),
    }
}

/// Lo mejor de un personaje en una mazmorra.
struct Mejor {
    modulado: Option<u32>,
    normal: Option<u32>,
    n: usize,
    sin_estasis: bool,
}

#[component]
pub fn Progreso(abrir: Callback<Formulario>) -> impl IntoView {
    let d = datos();
    let busca = RwSignal::new(String::new());
    let franja = RwSignal::new("all".to_string());
    let solo_hechas = RwSignal::new(false);

    let grupos = Memo::new(move |_| {
        let mut l = d.mazmorras.get();
        l.sort_by(orden_mazmorra);
        let mut ks: Vec<String> = Vec::new();
        for m in &l {
            let k = grupo(m);
            if !ks.contains(&k) {
                ks.push(k);
            }
        }
        let mut opciones = vec![("all".to_string(), "Todas las franjas".to_string())];
        opciones.extend(ks.into_iter().map(|k| (k.clone(), nombre_grupo(&k))));
        opciones
    });

    let tabla = move || {
        let pjs = personajes_ordenados(&d);
        let equipos = d.equipos.get();
        let mut pasadas: Vec<Pasada> = d.pasadas.get();
        pasadas.sort_by(|a, b| b.fecha.cmp(&a.fecha));
        let quien: Vec<Vec<String>> = pasadas.iter().map(|p| personajes_pasada(p, &equipos)).collect();
        let mut mazmorras = d.mazmorras.get();
        mazmorras.sort_by(orden_mazmorra);
        let faltan = d.builds.with(|b| piezas_que_faltan(b, &mazmorras));
        let q = norm(&busca.get());
        let fr = franja.get();
        let solo = solo_hechas.get();
        let filtradas: Vec<&Mazmorra> = mazmorras
            .iter()
            .filter(|m| fr == "all" || grupo(m) == fr)
            .filter(|m| !solo || pasadas.iter().any(|p| p.mazmorra_id.as_deref() == Some(&m.id)))
            .filter(|m| {
                q.is_empty()
                    || std::iter::once(&m.nombre).chain(m.nombre_fr.iter()).chain(m.jefes.iter()).chain(m.jefe_antiguo.iter()).any(|x| norm(x).contains(&q))
            })
            .collect();
        let ncol = pjs.len() + 2;
        let mejor = |mid: &str, cid: &str| -> Mejor {
            let rs: Vec<&Pasada> = pasadas
                .iter()
                .zip(&quien)
                .filter(|(p, q)| p.mazmorra_id.as_deref() == Some(mid) && q.iter().any(|c| c == cid) && p.resultado != "derrota")
                .map(|(p, _)| p)
                .collect();
            let maximo = |modulado: bool| rs.iter().filter(|r| (r.modo == "modulado") == modulado).map(|r| r.estasis.unwrap_or(0)).max();
            Mejor { modulado: maximo(true), normal: maximo(false), n: rs.len(), sin_estasis: !rs.is_empty() && rs.iter().all(|r| r.estasis.is_none()) }
        };
        let insignia = |s: u32, normal: bool| {
            let s = (s > 0).then_some(s);
            view! { <InsigniaEstasis s=s normal=normal /> }
        };

        let cabecera = pjs
            .iter()
            .map(|c| {
                view! {
                    <th>
                        <div class="col-head">
                            <Emblem cls=c.clase.clone() size=26 />
                            <span>{c.nombre.clone()}</span>
                        </div>
                    </th>
                }
            })
            .collect_view();

        let mut filas = Vec::new();
        if filtradas.is_empty() {
            filas.push(
                view! {
                    <tr>
                        <td colspan=ncol class="muted" style="padding:18px">
                            "Ninguna mazmorra coincide con esos filtros."
                        </td>
                    </tr>
                }
                .into_any(),
            );
        }
        for (i, m) in filtradas.iter().enumerate() {
            if i == 0 || grupo(filtradas[i - 1]) != grupo(m) {
                filas.push(
                    view! {
                        <tr class="tier-row">
                            <td colspan=ncol>{nombre_grupo(&grupo(m))}</td>
                        </tr>
                    }
                    .into_any(),
                );
            }
            let ultima = pasadas.iter().find(|p| p.mazmorra_id.as_deref() == Some(&m.id)).map(|p| fmt_dia(&p.fecha));
            let mut detalles: Vec<String> = Vec::new();
            if !m.jefes.is_empty() {
                detalles.push(format!("jefe {}", m.jefes.join(", ")));
            }
            if let Some(fr) = m.nombre_fr.as_ref().filter(|fr| **fr != m.nombre) {
                detalles.push(fr.clone());
            }
            if let Some(b) = m.nivel.and_then(franja_modulox) {
                detalles.push(format!("Modulox {}–{}", FRANJAS_MODULOX[b].0, FRANJAS_MODULOX[b].1));
            }
            if m.estelas {
                detalles.push("estelas".into());
            }
            let detalle = if detalles.is_empty() { "—".to_string() } else { detalles.join(" · ") };
            let falta = faltan.get(&m.id).copied().unwrap_or(0);
            let me = (*m).clone();
            let celdas = pjs
                .iter()
                .map(|c| {
                    let b = mejor(&m.id, &c.id);
                    let contenido = if b.n == 0 {
                        "—".into_any()
                    } else if b.sin_estasis {
                        view! { <span class="muted">"Hecha · S?"</span> }.into_any()
                    } else if let Some(mo) = b.modulado {
                        let extra = b.normal.filter(|n| *n > mo).map(|n| insignia(n, true));
                        view! { {insignia(mo, false)}{extra.map(|e| view! { " " {e} })} }.into_any()
                    } else {
                        insignia(b.normal.unwrap_or(0), true).into_any()
                    };
                    let (mid, cid) = (m.id.clone(), c.id.clone());
                    view! {
                        <td>
                            <button
                                class="state cellbtn"
                                aria-label=format!("Registrar {} con {}", m.nombre, c.nombre)
                                on:click=move |_| {
                                    abrir
                                        .run(
                                            Formulario::Pasada(
                                                Pasada { mazmorra_id: Some(mid.clone()), personajes: vec![cid.clone()], ..nueva_pasada() },
                                                None,
                                            ),
                                        )
                                }
                            >
                                {contenido}
                            </button>
                        </td>
                    }
                })
                .collect_view();
            filas.push(
                view! {
                    <tr>
                        <td>
                            <div class="row-name">
                                <span class="lvl-pill num">{m.nivel.map(|n| n.to_string()).unwrap_or("?".into())}</span>
                                <div style="flex:1;min-width:0">
                                    <b>{m.nombre.clone()}</b>
                                    <small>
                                        {detalle}
                                        {(falta > 0)
                                            .then(|| {
                                                view! {
                                                    " · "
                                                    <span class="drops">
                                                        {format!("{falta} {} de tus builds", if falta == 1 { "pieza" } else { "piezas" })}
                                                    </span>
                                                }
                                            })}
                                    </small>
                                </div>
                                <button
                                    class="icon-btn"
                                    aria-label=format!("Editar {}", m.nombre)
                                    on:click=move |_| abrir.run(Formulario::Mazmorra(me.clone()))
                                >
                                    <Icon d=ico::EDIT />
                                </button>
                            </div>
                        </td>
                        {celdas}
                        <td class="muted" style="font-weight:700;white-space:nowrap">
                            {ultima.unwrap_or("—".into())}
                        </td>
                    </tr>
                }
                .into_any(),
            );
        }
        view! {
            <div class="table-wrap">
                <table class="marks">
                    <thead>
                        <tr>
                            <th>"Mazmorra"</th>
                            {cabecera}
                            <th>"Última vez"</th>
                        </tr>
                    </thead>
                    <tbody>{filas}</tbody>
                </table>
            </div>
        }
    };

    view! {
        <div class="filters">
            <input
                class="inline-input"
                type="search"
                aria-label="Buscar mazmorra"
                placeholder="Buscar por nombre, nombre en francés o jefe"
                prop:value=move || busca.get()
                on:input=move |ev| busca.set(event_target_value(&ev))
            />
            <select class="status-select" aria-label="Franja de nivel" on:change=move |ev| franja.set(event_target_value(&ev))>
                {move || view! { <Opciones lista=grupos.get() actual=franja /> }}
            </select>
            <label class="check" style="min-height:40px">
                <input type="checkbox" prop:checked=move || solo_hechas.get() on:change=move |ev| solo_hechas.set(event_target_checked(&ev)) />
                "Solo las que he hecho"
            </label>
        </div>
        <div class="legend">
            {COLOR_TRAMO
                .iter()
                .map(|(t, c)| {
                    view! {
                        <span>
                            <i style=format!("background:{c};border-color:{c}")></i>
                            {*t}
                        </span>
                    }
                })
                .collect_view()}
            <span>"N = modo normal · toca una casilla para registrar una pasada con ese personaje"</span>
        </div>
        {tabla}
    }
}
