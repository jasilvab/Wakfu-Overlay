//! Pantalla «Misiones» (de hoy): la caza Modulox por franjas, la recuperación de lágrimas y tus
//! misiones propias. Lo hecho sale de las pasadas registradas para esa misión; las propias también
//! se pueden marcar a mano.

mod formulario;

use leptos::prelude::*;
use serde_json::json;
use wakfu_modelo::almacen::{Diario, Mision, MisionPasada, Pasada, Personaje, Semanal, TipoMision, FRANJAS_MODULOX};

use crate::app::datos::datos;
use crate::comun::{
    fmt, fmt_dia, franja_modulox, hoy, ico, lanzar, orden_mazmorra, personajes_mision, por_orden, semana_iso, Cabecera, Emblem, Icon, IndiceMisiones,
};
use crate::features::mazmorras::comun::{nueva_pasada, personajes_ordenados};
use crate::features::mazmorras::FormPasada;
use formulario::FormMision;

/// Qué formulario está abierto.
#[derive(Clone)]
enum Formulario {
    Mision(Mision),
    Pasada(Pasada),
}

/// Nombre de una frecuencia para la persona.
pub fn nombre_frecuencia(f: &str) -> &'static str {
    match f {
        "semanal" => "Semanal",
        "unica" => "Una vez",
        _ => "Diaria",
    }
}

/// Pasada nueva de hoy para una misión.
fn pasada_mision(personajes: Vec<String>, mazmorra: Option<String>, m: MisionPasada) -> Pasada {
    Pasada { personajes, mazmorra_id: mazmorra, misiones: vec![m], ..nueva_pasada() }
}

#[component]
pub fn Vista() -> impl IntoView {
    let d = datos();
    let form = RwSignal::new(None::<Formulario>);
    let todas_franjas = RwSignal::new(false);
    let abrir = move |p: Pasada| form.set(Some(Formulario::Pasada(p)));

    let hoy_ = hoy();
    let semana = semana_iso(&hoy_);
    let hoy_s = StoredValue::new(hoy_.clone());
    let semana_s = StoredValue::new(semana.clone());

    let indice = Memo::new(move |_| {
        let equipos = d.equipos.get();
        d.pasadas.with(|p| IndiceMisiones::nuevo(p, &equipos))
    });
    let diario = Memo::new(move |_| d.diario.with(|l| l.iter().find(|x| x.id == hoy_s.get_value()).cloned().unwrap_or_default()));
    let semanal = Memo::new(move |_| d.semanal.with(|l| l.iter().find(|x| x.id == semana_s.get_value()).cloned().unwrap_or_default()));
    let jefe = move |f: usize| diario.with(|x| x.jefe_modulox.get(&format!("b{f}")).cloned().unwrap_or_default());
    let fijar_jefe = move |f: usize, id: String| {
        let (h, s) = (hoy_s.get_value(), semana_s.get_value());
        lanzar(async move {
            d.fusionar::<Diario>(&h, json!({ "fecha": h, "semana": s, "jefe_modulox": { format!("b{f}"): id } })).await?;
            Ok(())
        });
    };

    let fichas = move || {
        let pjs = personajes_ordenados(&d);
        let h = hoy_s.get_value();
        let s = semana_s.get_value();
        indice.with(|ix| {
            let hoy_n: usize = pjs.iter().map(|c| ix.de(&h, &c.id).modulox.len() * 2).sum();
            let semana_n: usize = ix.dias().filter(|(f, _)| semana_iso(f) == s).map(|(_, m)| m.values().map(|x| x.modulox.len() * 2).sum::<usize>()).sum();
            let lag = pjs.iter().filter(|c| !ix.de(&h, &c.id).lagrimas.is_empty()).count();
            view! {
                <div class="tiles">
                    <div class="tile">
                        <small>"Fichas Modulox hoy"</small>
                        <b class="num" style="color:var(--wakfu)">{hoy_n}</b>
                    </div>
                    <div class="tile">
                        <small>"Fichas esta semana"</small>
                        <b class="num">{semana_n}</b>
                    </div>
                    <div class="tile">
                        <small>"Lágrimas cobradas hoy"</small>
                        <b class="num">{format!("{lag} / {}", pjs.len())}</b>
                    </div>
                </div>
            }
        })
    };

    let cabeza_columna = |c: &Personaje, nivel: bool| {
        view! {
            <th>
                <div class="col-head">
                    <Emblem cls=c.clase.clone() size=26 />
                    <span>{c.nombre.clone()}</span>
                    {nivel.then(|| view! { <small class="muted">{c.nivel}</small> })}
                </div>
            </th>
        }
    };

    // ───────── caza Modulox ─────────
    let modulox = move || {
        let pjs = personajes_ordenados(&d);
        if pjs.is_empty() {
            return view! { <p class="muted">"Añade personajes para ver sus franjas."</p> }.into_any();
        }
        let h = hoy_s.get_value();
        let ix = indice.get();
        let niveles: Vec<u32> = pjs.iter().map(|c| c.nivel).collect();
        let (min, max) = (niveles.iter().copied().min().unwrap_or(0), niveles.iter().copied().max().unwrap_or(0));
        let todas = todas_franjas.get();
        let franjas: Vec<usize> = (0..FRANJAS_MODULOX.len())
            .filter(|&i| {
                let (a, b) = FRANJAS_MODULOX[i];
                a <= max && (todas || b + 30 >= min || !jefe(i).is_empty() || pjs.iter().any(|c| ix.de(&h, &c.id).modulox.contains_key(&i)))
            })
            .rev()
            .collect();
        let mut mazmorras = d.mazmorras.get();
        mazmorras.sort_by(orden_mazmorra);
        let filas = franjas
            .into_iter()
            .map(|fi| {
                let (a, b) = FRANJAS_MODULOX[fi];
                let actual = jefe(fi);
                let opciones = mazmorras
                    .iter()
                    .filter(|m| m.nivel.and_then(franja_modulox) == Some(fi))
                    .map(|m| {
                        let sel = m.id == actual;
                        view! {
                            <option value=m.id.clone() selected=sel>
                                {format!("{} ({})", m.nombre, m.nivel.unwrap_or(0))}
                            </option>
                        }
                    })
                    .collect_view();
                let celdas = pjs
                    .iter()
                    .map(|c| {
                        let hecha = ix.de(&h, &c.id).modulox.get(&fi).cloned();
                        match hecha {
                            Some(p) => {
                                let titulo = p.mazmorra_id.as_ref().and_then(|id| mazmorras.iter().find(|m| &m.id == id)).map(|m| m.nombre.clone()).unwrap_or_default();
                                view! {
                                    <td>
                                        <button
                                            class="mark on"
                                            title=titulo
                                            aria-label=format!("Caza {a}–{b} de {}: hecha. Abrir la pasada", c.nombre)
                                            on:click=move |_| abrir(p.clone())
                                        >
                                            <Icon d=ico::CHECK w=3.0 />
                                        </button>
                                    </td>
                                }
                                .into_any()
                            }
                            None if c.nivel >= a => {
                                let cid = c.id.clone();
                                view! {
                                    <td>
                                        <button
                                            class="mark"
                                            aria-label=format!("Registrar caza {a}–{b} de {}", c.nombre)
                                            on:click=move |_| {
                                                let j = jefe(fi);
                                                abrir(
                                                    pasada_mision(
                                                        vec![cid.clone()],
                                                        (!j.is_empty()).then_some(j),
                                                        MisionPasada { tipo: TipoMision::Modulox, franja: Some(fi as u32), ..Default::default() },
                                                    ),
                                                )
                                            }
                                        >
                                            <Icon d=ico::PLUS w=2.6 />
                                        </button>
                                    </td>
                                }
                                .into_any()
                            }
                            None => view! {
                                <td>
                                    <span class="locked" title=format!("Desde nivel {a}")>
                                        "—"
                                    </span>
                                </td>
                            }
                            .into_any(),
                        }
                    })
                    .collect_view();
                view! {
                    <tr>
                        <td>
                            <div class="row-name">
                                <span class="lvl-pill num">{a}</span>
                                <div style="flex:1;min-width:0">
                                    <b>{format!("Nv. {a}–{b}")}</b>
                                    <select
                                        class="mini-select"
                                        aria-label=format!("Jefe de hoy, franja {a}–{b}")
                                        on:change=move |ev| fijar_jefe(fi, event_target_value(&ev))
                                    >
                                        <option value="" selected=actual.is_empty()>
                                            "Jefe de hoy…"
                                        </option>
                                        {opciones}
                                    </select>
                                </div>
                            </div>
                        </td>
                        {celdas}
                    </tr>
                }
            })
            .collect_view();
        let pie = pjs.iter().map(|c| view! { <td class="num">{ix.de(&h, &c.id).modulox.len() * 2}</td> }).collect_view();
        view! {
            <div class="table-wrap">
                <table class="marks">
                    <thead>
                        <tr>
                            <th>"Franja"</th>
                            {pjs.iter().map(|c| cabeza_columna(c, true)).collect_view()}
                        </tr>
                    </thead>
                    <tbody>{filas}</tbody>
                    <tfoot>
                        <tr>
                            <td>"Fichas hoy"</td>
                            {pie}
                        </tr>
                    </tfoot>
                </table>
            </div>
            <button class="btn sm ghost" style="align-self:flex-start" on:click=move |_| todas_franjas.update(|x| *x = !*x)>
                {move || {
                    if todas_franjas.get() {
                        "Ver solo las franjas cercanas".to_string()
                    } else {
                        format!("Ver todas las franjas ({})", FRANJAS_MODULOX.len())
                    }
                }}
            </button>
        }
        .into_any()
    };

    // ───────── lágrimas ─────────
    let ogrest = Memo::new(move |_| {
        let mes = hoy_s.get_value()[..7].to_string();
        d.ogrest.with(|l| l.iter().find(|x| x.id == mes).cloned().unwrap_or_default())
    });
    let nueva_lagrimas = move |pjs: Vec<String>| {
        abrir(pasada_mision(pjs, None, MisionPasada { tipo: TipoMision::Lagrimas, ..Default::default() }));
    };
    let lagrimas = move || {
        let og = ogrest.get();
        let pjs = personajes_ordenados(&d);
        let h = hoy_s.get_value();
        let ix = indice.get();
        let texto = if og.calmado {
            format!(
                "Ogrest está calmado este mes{}: Mod'Ule da la misión hasta fin de mes. Las lágrimas se cobran en el primer jefe que vences en modulado después de aceptarla.",
                og.desde.as_deref().map(|f| format!(" desde el {}", fmt_dia(f))).unwrap_or_default()
            )
        } else {
            "Este mes no está marcado que Ogrest esté calmado. La misión solo aparece cuando el servidor lo calma; márcalo en ".to_string()
        };
        let chips = pjs
            .into_iter()
            .map(|c| {
                let dia = ix.de(&h, &c.id);
                match dia.lagrimas.first().map(|x| x.0.clone()) {
                    Some(p) => {
                        let n = dia.total_lagrimas();
                        view! {
                            <button class="tear-chip done" on:click=move |_| abrir(p.clone())>
                                <Emblem cls=c.clase.clone() size=24 round=true />
                                <span>{c.nombre.clone()}</span>
                                <b class="num">{fmt(n)}</b>
                                <Icon d=ico::CHECK size=13 w=3.0 />
                            </button>
                        }
                        .into_any()
                    }
                    None => {
                        let cid = c.id.clone();
                        view! {
                            <button class="tear-chip" on:click=move |_| nueva_lagrimas(vec![cid.clone()])>
                                <Emblem cls=c.clase.clone() size=24 round=true />
                                <span>{c.nombre.clone()}</span>
                                <small>"pendiente"</small>
                            </button>
                        }
                        .into_any()
                    }
                }
            })
            .collect_view();
        view! {
            <p class="muted" style="margin:0">
                {texto}
                {(!og.calmado)
                    .then(|| {
                        view! {
                            <a href="#lagrimas">"Lágrimas"</a>
                            "."
                        }
                    })}
            </p>
            <div class="tear-chips">{chips}</div>
        }
    };

    // ───────── misiones propias ─────────
    let hecha_en_pasada = move |q: &Mision, cid: &str| -> Option<Pasada> {
        let (h, s) = (hoy_s.get_value(), semana_s.get_value());
        let equipos = d.equipos.get();
        d.pasadas.with(|l| {
            l.iter()
                .find(|r| {
                    r.misiones.iter().any(|m| {
                        m.tipo == TipoMision::Propia && m.mision_id.as_deref() == Some(&q.id) && personajes_mision(m, r, &equipos).iter().any(|c| c == cid)
                    }) && match q.frecuencia.as_str() {
                        "unica" => true,
                        "semanal" => semana_iso(&r.fecha) == s,
                        _ => r.fecha == h,
                    }
                })
                .cloned()
        })
    };
    let marcada = move |q: &Mision, cid: &str| -> bool {
        match q.frecuencia.as_str() {
            "unica" => q.hecha.get(cid).copied().unwrap_or(false),
            "semanal" => semanal.with(|s| s.propias.get(&q.id).and_then(|m| m.get(cid)).copied().unwrap_or(false)),
            _ => diario.with(|x| x.propias.get(&q.id).and_then(|m| m.get(cid)).copied().unwrap_or(false)),
        }
    };
    let alternar = move |q: Mision, cid: String| {
        let v = !marcada(&q, &cid);
        let (h, s) = (hoy_s.get_value(), semana_s.get_value());
        lanzar(async move {
            match q.frecuencia.as_str() {
                "unica" => {
                    d.actualizar::<Mision>(&q.id, json!({ "hecha": { cid: v } })).await?;
                }
                "semanal" => {
                    d.fusionar::<Semanal>(&s, json!({ "semana": s, "propias": { q.id: { cid: v } } })).await?;
                }
                _ => {
                    d.fusionar::<Diario>(&h, json!({ "fecha": h, "semana": s, "propias": { q.id: { cid: v } } })).await?;
                }
            }
            Ok(())
        });
    };
    let propias = move || {
        let mut qs = d.misiones.get();
        qs.sort_by(por_orden);
        if qs.is_empty() {
            return view! {
                <p class="muted" style="margin:0">
                    "Añade misiones diarias, semanales o de una sola vez. Puedes marcarlas a mano o elegirlas al registrar una pasada."
                </p>
            }
            .into_any();
        }
        let pjs = personajes_ordenados(&d);
        let filas = qs
            .into_iter()
            .map(|q| {
                let sub = format!("{}{}", nombre_frecuencia(&q.frecuencia), if q.notas.is_empty() { String::new() } else { format!(" · {}", q.notas) });
                let qe = q.clone();
                let celdas = pjs
                    .iter()
                    .map(|c| {
                        let pasada = hecha_en_pasada(&q, &c.id);
                        let on = pasada.is_some() || marcada(&q, &c.id);
                        let (qc, cid) = (q.clone(), c.id.clone());
                        view! {
                            <td>
                                <button
                                    class=if on { "mark on" } else { "mark" }
                                    aria-pressed=on.to_string()
                                    title=if pasada.is_some() { "Hecha en una pasada" } else { "" }
                                    aria-label=format!("{} — {}", q.nombre, c.nombre)
                                    on:click=move |_| match pasada.clone() {
                                        Some(p) => abrir(p),
                                        None => alternar(qc.clone(), cid.clone()),
                                    }
                                >
                                    <Icon d=ico::CHECK w=3.0 />
                                </button>
                            </td>
                        }
                    })
                    .collect_view();
                view! {
                    <tr>
                        <td>
                            <div class="row-name">
                                <div style="flex:1;min-width:0">
                                    <b>{q.nombre.clone()}</b>
                                    <small>{sub}</small>
                                </div>
                                <button
                                    class="icon-btn"
                                    aria-label=format!("Editar {}", q.nombre)
                                    on:click=move |_| form.set(Some(Formulario::Mision(qe.clone())))
                                >
                                    <Icon d=ico::EDIT />
                                </button>
                            </div>
                        </td>
                        {celdas}
                    </tr>
                }
            })
            .collect_view();
        view! {
            <div class="table-wrap">
                <table class="marks">
                    <thead>
                        <tr>
                            <th>"Misión"</th>
                            {pjs.iter().map(|c| cabeza_columna(c, false)).collect_view()}
                        </tr>
                    </thead>
                    <tbody>{filas}</tbody>
                </table>
            </div>
        }
        .into_any()
    };

    view! {
        <Cabecera
            kicker=format!("Hoy · {}", fmt_dia(&hoy_))
            titulo="Misiones"
            sub="Las dos misiones de Mod'Ule por separado: la caza Modulox de cada franja y la recuperación de lágrimas. Se marcan con las pasadas que registras, solo cuando tú indicas para qué misión contó."
        >
            <button class="btn" on:click=move |_| form.set(Some(Formulario::Mision(Mision { frecuencia: "diaria".into(), ..Default::default() })))>
                <Icon d=ico::PLUS />
                "Misión propia"
            </button>
        </Cabecera>
        {fichas}
        <section class="panel mission-panel">
            <div class="section-title">
                <h2>"Caza Modulox · por franjas"</h2>
                <span class="rule"></span>
                <button
                    class="btn sm primary"
                    on:click=move |_| abrir(pasada_mision(Vec::new(), None, MisionPasada { tipo: TipoMision::Modulox, ..Default::default() }))
                >
                    <Icon d=ico::PLUS />
                    "Registrar caza"
                </button>
            </div>
            <p class="muted" style="margin:0">
                "Mod'Ule da una caza por franja de 15 niveles («Caza de los jefes, 96 a 110») con un jefe concreto cada día. Se puede cazar en cualquier franja desde su nivel mínimo y cada caza da 2 fichas. Anota el jefe de hoy en su franja y toca la casilla de quien la cace."
            </p>
            {modulox}
        </section>
        <section class=move || if ogrest.with(|o| o.calmado) { "panel mission-panel calm" } else { "panel mission-panel" }>
            <div class="section-title">
                <h2>"Recuperación de lágrimas"</h2>
                <span class="rule"></span>
                <button class="btn sm primary" on:click=move |_| nueva_lagrimas(Vec::new())>
                    <Icon d=ico::PLUS />
                    "Registrar lágrimas"
                </button>
            </div>
            {lagrimas}
            <a href="#lagrimas" style="font-size:12.5px;font-weight:700">
                "Ver el mes completo en Lágrimas"
            </a>
        </section>
        <section class="panel mission-panel">
            <div class="section-title">
                <h2>"Tus misiones"</h2>
                <span class="rule"></span>
            </div>
            {propias}
        </section>
        {move || {
            let cerrar = move |_| form.set(None);
            form.get()
                .map(|f| match f {
                    Formulario::Mision(q) => view! { <FormMision inicial=q al_cerrar=cerrar /> }.into_any(),
                    Formulario::Pasada(p) => view! { <FormPasada inicial=p al_cerrar=cerrar /> }.into_any(),
                })
        }}
    }
}
