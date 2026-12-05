//! Pantalla «Lágrimas de Ogrest»: el mes de la misión «Recuperación de lágrimas», con un
//! calendario por personaje, si Ogrest está calmado, el objetivo del mes y el rendimiento de cada
//! mazmorra. Cada día marcado sale de una pasada registrada para esa misión.

use std::collections::HashMap;

use leptos::prelude::*;
use serde_json::json;
use wakfu_modelo::almacen::{MisionPasada, OgrestMes, Pasada, Personaje, TipoMision};

use crate::app::datos::datos;
use crate::comun::{dias_mes, fmt, fmt_dia, hoy, ico, lanzar, mover_mes, nombre_mes, personajes_mision, Cabecera, Emblem, Icon, IndiceMisiones, Vacio};
use crate::features::mazmorras::comun::{nueva_pasada, personajes_ordenados};
use crate::features::mazmorras::FormPasada;

/// Pasada nueva de lágrimas para ese día y esos personajes.
fn pasada_lagrimas(fecha: String, personajes: Vec<String>) -> Pasada {
    Pasada { fecha, personajes, misiones: vec![MisionPasada { tipo: TipoMision::Lagrimas, ..Default::default() }], ..nueva_pasada() }
}

#[component]
pub fn Vista() -> impl IntoView {
    let d = datos();
    let hoy_ = hoy();
    let hoy_s = StoredValue::new(hoy_.clone());
    let mes = RwSignal::new(hoy_[..7].to_string());
    let form = RwSignal::new(None::<Pasada>);

    let indice = Memo::new(move |_| {
        let equipos = d.equipos.get();
        d.pasadas.with(|p| IndiceMisiones::nuevo(p, &equipos))
    });
    let og = Memo::new(move |_| {
        let m = mes.get();
        d.ogrest.with(|l| l.iter().find(|x| x.id == m).cloned().unwrap_or_default())
    });
    let fijar = move |cambios: serde_json::Value| {
        let m = mes.get_untracked();
        let mut c = cambios;
        c["mes"] = json!(m);
        lanzar(async move {
            d.fusionar::<OgrestMes>(&m, c).await?;
            Ok(())
        });
    };
    let es_actual = move || mes.get() == hoy_s.get_value()[..7];
    let fechas = move || {
        let m = mes.get();
        (1..=dias_mes(&m)).map(|i| format!("{m}-{i:02}")).collect::<Vec<_>>()
    };
    // abre la pasada de ese día o una nueva
    let abrir = move |fecha: String, c: &Personaje| {
        let p = indice.with_untracked(|ix| ix.de(&fecha, &c.id).lagrimas.first().map(|x| x.0.clone()));
        form.set(Some(p.unwrap_or_else(|| pasada_lagrimas(fecha, vec![c.id.clone()]))));
    };

    // lágrimas por mazmorra este mes: (mazmorra, media por personaje, cobros)
    let rendimiento = Memo::new(move |_| {
        let m = mes.get();
        let equipos = d.equipos.get();
        let mut por: HashMap<String, (u32, u32)> = HashMap::new();
        d.pasadas.with(|l| {
            for r in l.iter().filter(|r| r.fecha.starts_with(&m)) {
                let Some(mid) = &r.mazmorra_id else { continue };
                for mi in r.misiones.iter().filter(|x| x.tipo == TipoMision::Lagrimas) {
                    let n = personajes_mision(mi, r, &equipos).len() as u32;
                    if n == 0 {
                        continue;
                    }
                    let e = por.entry(mid.clone()).or_default();
                    e.0 += mi.lagrimas.unwrap_or(0) * n;
                    e.1 += n;
                }
            }
        });
        let mazmorras = d.mazmorras.get();
        let mut v: Vec<(String, Option<u32>, f64, u32)> = por
            .into_iter()
            .filter_map(|(id, (suma, n))| mazmorras.iter().find(|x| x.id == id).map(|x| (x.nombre.clone(), x.nivel, f64::from(suma) / f64::from(n), n)))
            .collect();
        v.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
        v
    });

    let fichas = move || {
        let pjs = personajes_ordenados(&d);
        let fs = fechas();
        let h = hoy_s.get_value();
        let ix = indice.get();
        let total: u32 = pjs.iter().map(|c| fs.iter().map(|f| ix.de(f, &c.id).total_lagrimas()).sum::<u32>()).sum();
        let objetivo = og.with(|o| o.objetivo);
        let hoy_n = pjs.iter().filter(|c| !ix.de(&h, &c.id).lagrimas.is_empty()).count();
        let mejor = rendimiento.with(|r| r.first().cloned());
        view! {
            <div class="tiles">
                <div class="tile">
                    <small>"Lágrimas este mes"</small>
                    <b class="num" style="color:var(--wakfu)">{fmt(total)}</b>
                    {(objetivo > 0)
                        .then(|| {
                            let pct = 100.0 * f64::from(total) / f64::from(objetivo);
                            view! {
                                <div class="bar" style="margin-top:6px">
                                    <span style=format!("width:{}%", pct.min(100.0))></span>
                                </div>
                                <small>{format!("{}% de {}", pct.round(), fmt(objetivo))}</small>
                            }
                        })}
                </div>
                <div class="tile">
                    <small>"Cobradas hoy"</small>
                    <b class="num">{format!("{hoy_n} / {}", pjs.len())}</b>
                </div>
                <div class="tile">
                    <small>"Mejor mazmorra"</small>
                    <b style="font-size:16px">{mejor.as_ref().map(|m| m.0.clone()).unwrap_or("—".into())}</b>
                    {mejor.map(|m| view! { <small>{format!("{} por personaje de media", fmt(m.2))}</small> })}
                </div>
            </div>
        }
    };

    let tabla = move || {
        let pjs = personajes_ordenados(&d);
        if pjs.is_empty() {
            return view! {
                <Vacio titulo="Primero añade personajes" texto="Las lágrimas se cobran por personaje.">
                    <a class="btn primary" href="#personajes">
                        "Ir a Personajes"
                    </a>
                </Vacio>
            }
            .into_any();
        }
        let fs = fechas();
        let h = hoy_s.get_value();
        let actual = es_actual();
        let ix = indice.get();
        let filas = pjs
            .into_iter()
            .map(|c| {
                let dias = fs.iter().filter(|f| !ix.de(f, &c.id).lagrimas.is_empty()).count();
                let cantidad: u32 = fs.iter().map(|f| ix.de(f, &c.id).total_lagrimas()).sum();
                let hoy_dia = ix.de(&h, &c.id);
                let celda_hoy = actual.then(|| {
                    let (ch, hh) = (c.clone(), h.clone());
                    let n = hoy_dia.total_lagrimas();
                    let hecho = !hoy_dia.lagrimas.is_empty();
                    view! {
                        <td>
                            <button class=if hecho { "state s1" } else { "state" } on:click=move |_| abrir(hh.clone(), &ch)>
                                {if hecho {
                                    view! {
                                        <Icon d=ico::CHECK size=14 w=2.6 />
                                        {fmt(n)}
                                    }
                                        .into_any()
                                } else {
                                    "Registrar".into_any()
                                }}
                            </button>
                        </td>
                    }
                });
                let calendario = fs
                    .iter()
                    .map(|f| {
                        let dia = ix.de(f, &c.id);
                        let on = !dia.lagrimas.is_empty();
                        let n = dia.total_lagrimas();
                        let mut clase = "day".to_string();
                        if on {
                            clase.push_str(" on");
                        }
                        if *f == h {
                            clase.push_str(" today");
                        }
                        let titulo = if on { format!("{}: {n} lágrimas", fmt_dia(f)) } else { fmt_dia(f) };
                        let etiqueta = if on { format!("{}, {n} lágrimas", fmt_dia(f)) } else { format!("{}, sin registrar", fmt_dia(f)) };
                        let (ff, cc) = (f.clone(), c.clone());
                        view! { <button class=clase title=titulo aria-label=etiqueta on:click=move |_| abrir(ff.clone(), &cc)></button> }
                    })
                    .collect_view();
                view! {
                    <tr>
                        <td>
                            <div class="row-name">
                                <Emblem cls=c.clase.clone() size=30 />
                                <div>
                                    <b>{c.nombre.clone()}</b>
                                    <small>{format!("Nv. {}", c.nivel)}</small>
                                </div>
                            </div>
                        </td>
                        {celda_hoy}
                        <td class="num" style="font-weight:800">{dias}</td>
                        <td class="num" style="font-weight:800;color:var(--wakfu)">{fmt(cantidad)}</td>
                        <td>
                            <div class="cal">{calendario}</div>
                        </td>
                    </tr>
                }
            })
            .collect_view();
        view! {
            <div class="table-wrap">
                <table class="marks tears">
                    <thead>
                        <tr>
                            <th>"Personaje"</th>
                            {actual.then(|| view! { <th>"Hoy"</th> })}
                            <th>"Días"</th>
                            <th>"Lágrimas"</th>
                            <th class="cal-h">"Calendario"</th>
                        </tr>
                    </thead>
                    <tbody>{filas}</tbody>
                </table>
            </div>
        }
        .into_any()
    };

    let panel_rendimiento = move || {
        let r = rendimiento.get();
        let tope = r.first().map(|x| x.2).unwrap_or(1.0).max(1e-9);
        (!r.is_empty()).then(|| {
            let filas = r
                .into_iter()
                .map(|(nombre, nivel, media, n)| {
                    view! {
                        <div class="perf-row">
                            <div>
                                <span>
                                    {format!("{nombre}{} ", nivel.map(|n| format!(" · Nv. {n}")).unwrap_or_default())}
                                    <span class="muted">{format!("({n} {})", if n == 1 { "cobro" } else { "cobros" })}</span>
                                </span>
                                <b class="num">{fmt(media)}</b>
                            </div>
                            <div class="bar">
                                <span style=format!("background:var(--wakfu);width:{}%", 100.0 * media / tope)></span>
                            </div>
                        </div>
                    }
                })
                .collect_view();
            view! {
                <section class="panel" style="padding:16px;display:flex;flex-direction:column;gap:10px">
                    <div class="section-title">
                        <h2>"Rendimiento por mazmorra"</h2>
                        <span class="rule"></span>
                    </div>
                    {filas}
                </section>
            }
        })
    };

    let nueva = move |_| {
        let f = if es_actual() { hoy_s.get_value() } else { format!("{}-01", mes.get_untracked()) };
        form.set(Some(pasada_lagrimas(f, Vec::new())));
    };

    view! {
        <Cabecera
            kicker="Recolección"
            titulo="Lágrimas de Ogrest"
            sub="El mes completo de la misión «Recuperación de lágrimas». Cada día marcado sale de una pasada registrada para esa misión, con quién fue y cuántas lágrimas dio."
        >
            <button class="btn primary" on:click=nueva>
                <Icon d=ico::PLUS />
                "Registrar lágrimas"
            </button>
        </Cabecera>
        <div class="month-bar">
            <button class="icon-btn" aria-label="Mes anterior" on:click=move |_| mes.update(|m| *m = mover_mes(m, -1))>
                <Icon d=ico::CHEV_IZQ />
            </button>
            <h2 style="text-transform:capitalize;min-width:190px;text-align:center">{move || nombre_mes(&mes.get())}</h2>
            <button class="icon-btn" aria-label="Mes siguiente" on:click=move |_| mes.update(|m| *m = mover_mes(m, 1))>
                <Icon d=ico::CHEV />
            </button>
        </div>
        <section class=move || if og.with(|o| o.calmado) { "ogrest calm" } else { "ogrest" }>
            <div style="flex:1 1 260px;display:flex;flex-direction:column;gap:4px">
                <b style="font-family:var(--font-display);font-size:19px">
                    {move || if og.with(|o| o.calmado) { "Ogrest está calmado" } else { "Ogrest no está calmado" }}
                </b>
                <span class="muted">
                    {move || {
                        let o = og.get();
                        if o.calmado {
                            format!(
                                "Mod'Ule ofrece la misión desde {} hasta fin de mes.",
                                o.desde.as_deref().map(fmt_dia).unwrap_or("el día siguiente a llenarse la barra".into())
                            )
                        } else {
                            "Cada mes el servidor combate a Ogrest; cuando se llena la Progrest Barra, la misión aparece al día siguiente.".into()
                        }
                    }}
                </span>
            </div>
            <label class="check">
                <input
                    type="checkbox"
                    prop:checked=move || og.with(|o| o.calmado)
                    on:change=move |ev| {
                        let v = event_target_checked(&ev);
                        let desde = og.with_untracked(|o| o.desde.clone()).or_else(|| v.then(|| hoy_s.get_value()));
                        fijar(json!({ "calmado": v, "desde": desde }));
                    }
                />
                "Calmado este mes"
            </label>
            {move || {
                og.with(|o| o.calmado)
                    .then(|| {
                        view! {
                            <label class="field" style="width:170px">
                                "Desde"
                                <input
                                    type="date"
                                    prop:value=move || og.with(|o| o.desde.clone().unwrap_or_default())
                                    on:change=move |ev| {
                                        let v = event_target_value(&ev);
                                        fijar(json!({ "desde": if v.is_empty() { None } else { Some(v) } }));
                                    }
                                />
                            </label>
                        }
                    })
            }}
            <label class="field" style="width:150px">
                "Objetivo del mes"
                <input
                    type="number"
                    min="0"
                    placeholder="0"
                    prop:value=move || { og.with(|o| if o.objetivo > 0 { o.objetivo.to_string() } else { String::new() }) }
                    on:change=move |ev| fijar(json!({ "objetivo": event_target_value(&ev).trim().parse::<u32>().unwrap_or(0) }))
                />
            </label>
        </section>
        {fichas}
        {tabla}
        {panel_rendimiento}
        {move || form.get().map(|p| view! { <FormPasada inicial=p al_cerrar=move |_| form.set(None) /> })}
    }
}
