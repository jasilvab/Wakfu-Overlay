//! Pestaña «Detectadas del log»: el back lee los logs del juego (solo lectura) y propone pasadas;
//! aquí se revisan y se guardan (`pasadas_confirmar`), se descartan o se vuelven a pendientes.
//! El reconocimiento de mazmorra, jefe y misiones lo hace el back: aquí solo se enseña.

use leptos::prelude::*;
use wakfu_modelo::almacen::{Deteccion, EstadoVisto, PropuestaPasada, SubidaNivel, TipoPropuesta};

use super::comun::{clase_chip, etiqueta_mision, MiniEquipo};
use super::Formulario;
use crate::app::datos::datos;
use crate::comun::{fmt_dia, lanzar};

thread_local! {
    /// Lo último leído (se conserva al cambiar de pantalla).
    static DETECCION: RwSignal<Option<Deteccion>> = RwSignal::new(None);
}

#[component]
pub fn Detectadas(abrir: Callback<Formulario>) -> impl IntoView {
    let d = datos();
    let deteccion = DETECCION.with(|s| *s);
    let leyendo = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let desde = RwSignal::new(String::new());
    let todas = RwSignal::new(false);

    let leer = move || {
        if leyendo.get_untracked() {
            return;
        }
        leyendo.set(true);
        error.set(None);
        let desde = Some(desde.get_untracked()).filter(|s| !s.is_empty());
        leptos::task::spawn_local(async move {
            match d.detectar(desde).await {
                Ok(det) => deteccion.set(Some(det)),
                Err(e) => error.set(Some(e)),
            }
            leyendo.set(false);
        });
    };
    if deteccion.get_untracked().is_none() {
        leer();
    }

    // estado de cada propuesta: el de logs_vistos, siempre al día
    let visto = move |clave: &str| d.logs_vistos.with(|l| l.iter().find(|v| v.id == clave).map(|v| v.estado));

    let subidas = move || {
        let det = deteccion.get()?;
        let pjs = d.personajes.get();
        let ups: Vec<SubidaNivel> = det
            .subidas_nivel
            .into_iter()
            .filter(|s| pjs.iter().find(|c| c.id == s.personaje_id).is_some_and(|c| s.nivel_nuevo > c.nivel))
            .collect();
        if ups.is_empty() {
            return None;
        }
        let texto = ups
            .iter()
            .map(|u| {
                let actual = pjs.iter().find(|c| c.id == u.personaje_id).map(|c| c.nivel.to_string()).unwrap_or("?".into());
                format!("{} {actual} → {}", u.nombre, u.nivel_nuevo)
            })
            .collect::<Vec<_>>()
            .join(", ");
        Some(view! {
            <div class="warn-box" style="flex-direction:row;align-items:center;flex-wrap:wrap;gap:10px;color:var(--fg)">
                <span style="flex:1 1 260px">{format!("Los logs muestran subidas de nivel: {texto}.")}</span>
                <button
                    class="btn sm primary"
                    on:click=move |_| {
                        let ups = ups.clone();
                        lanzar(async move { d.subir_niveles(ups).await })
                    }
                >
                    "Actualizar niveles"
                </button>
            </div>
        })
    };

    let filtros = move || {
        let det = deteccion.get()?;
        let total = det.propuestas.len();
        let pendientes = det.propuestas.iter().filter(|p| visto(&p.clave).is_none()).count();
        let botones = [(false, format!("Pendientes ({pendientes})")), (true, format!("Todas ({total})"))]
            .into_iter()
            .map(|(k, l)| view! { <button aria-pressed=move || (todas.get() == k).to_string() on:click=move |_| todas.set(k)>{l}</button> })
            .collect_view();
        let sin = if det.sin_proponer > 0 {
            format!("{} combates sin jefe, mazmorra ni botín de misión no se proponen. ", det.sin_proponer)
        } else {
            String::new()
        };
        Some(view! {
            <div class="filters">
                <div class="seg">{botones}</div>
                <span class="muted" style="font-size:12.5px;font-weight:600">
                    {format!("{sin}La estasis y el modo no salen en el log: revísalos al guardar.")}
                </span>
            </div>
        })
    };

    let lista = move || {
        let det = deteccion.get()?;
        let mostrar_todas = todas.get();
        let pasadas = d.pasadas.get();
        let mazmorras = d.mazmorras.get();
        let misiones = d.misiones.get();
        let lista: Vec<PropuestaPasada> = det.propuestas.iter().filter(|p| mostrar_todas || visto(&p.clave).is_none()).cloned().collect();
        if lista.is_empty() {
            let texto = if det.propuestas.is_empty() { "No encontré pasadas en estos logs." } else { "Ya revisaste todas las pasadas detectadas." };
            return Some(view! { <p class="muted" style="margin:0">{texto}</p> }.into_any());
        }
        let tarjetas = lista
            .into_iter()
            .map(|p| {
                let st = visto(&p.clave);
                let dup = if st.is_none() { p.ya_registrada.as_ref().and_then(|id| pasadas.iter().find(|r| &r.id == id)).cloned() } else { None };
                let titulo = if p.tipo == TipoPropuesta::Mision {
                    "Recolección de lágrimas entregada".to_string()
                } else {
                    p.mazmorra.clone().unwrap_or("Mazmorra sin reconocer".into())
                };
                let nivel = p.nivel_mazmorra.filter(|_| p.tipo == TipoPropuesta::Pasada && p.mazmorra.is_some());
                let mut sub = String::new();
                if p.combates.len() > 1 {
                    sub.push_str(&format!("{} combates (salas) · ", p.combates.len()));
                }
                match &p.jefe {
                    Some(j) => sub.push_str(&format!("jefe {j}")),
                    None if p.tipo == TipoPropuesta::Pasada => sub.push_str("jefe sin identificar"),
                    None => {}
                }
                let horas = if p.fin != p.inicio { format!("{} · {}–{}", fmt_dia(&p.fecha), p.inicio, p.fin) } else { format!("{} · {}", fmt_dia(&p.fecha), p.inicio) };
                let chips = p
                    .motivos
                    .iter()
                    .map(|w| view! { <span class="chip outline">{w.clone()}</span> }.into_any())
                    .chain(p.misiones.iter().map(|m| {
                        view! { <span class=clase_chip(m.tipo)>{format!("Propuesta: {}", etiqueta_mision(m, &misiones))}</span> }.into_any()
                    }))
                    .collect_view();
                let notas = (!p.notas.is_empty()).then(|| view! { <span class="muted" style="font-size:12.5px">{p.notas.join(" ")}</span> });
                let aviso_dup = dup.as_ref().map(|r| {
                    let m = r.mazmorra_id.as_ref().and_then(|id| mazmorras.iter().find(|m| &m.id == id)).map(|m| m.nombre.clone());
                    view! {
                        <span class="farm-hint">
                            {format!("Parece que ya la registraste ({}, {}).", m.unwrap_or("sin mazmorra".into()), fmt_dia(&r.fecha))}
                        </span>
                    }
                });
                let estado = st.map(|s| {
                    let ok = s == EstadoVisto::Confirmada;
                    view! { <span class={if ok { "chip good" } else { "chip" }}>{if ok { "Guardada" } else { "Descartada" }}</span> }
                });
                let pr = StoredValue::new(p.clone());
                let revisar = move |_| {
                    let p = pr.get_value();
                    abrir.run(Formulario::Pasada(p.borrador.clone(), Some(p)));
                };
                let acciones = if st.is_none() {
                    let principal = match dup {
                        Some(r) => {
                            let rid = r.id.clone();
                            view! {
                                <button
                                    class="btn sm primary"
                                    on:click=move |_| {
                                        let p = pr.get_value();
                                        let rid = rid.clone();
                                        lanzar(async move {
                                            let pasada = d.completar(&p, &rid).await?;
                                            abrir.run(Formulario::Pasada(pasada, Some(p)));
                                            Ok(())
                                        })
                                    }
                                >
                                    "Completar la que ya tengo"
                                </button>
                                <button class="btn sm" on:click=revisar>
                                    "Guardar como nueva"
                                </button>
                            }
                            .into_any()
                        }
                        None => view! {
                            <button class="btn sm primary" on:click=revisar>
                                "Revisar y guardar"
                            </button>
                        }
                        .into_any(),
                    };
                    view! {
                        <div style="display:flex;gap:8px;flex-wrap:wrap">
                            {principal}
                            <button
                                class="btn sm ghost"
                                on:click=move |_| {
                                    let p = pr.get_value();
                                    lanzar(async move { d.descartar(&p.clave, &p.fecha).await })
                                }
                            >
                                "Descartar"
                            </button>
                        </div>
                    }
                    .into_any()
                } else {
                    view! {
                        <button
                            class="btn sm ghost"
                            style="align-self:flex-start"
                            on:click=move |_| {
                                let p = pr.get_value();
                                lanzar(async move { d.reabrir(&p.clave).await })
                            }
                        >
                            "Volver a pendientes"
                        </button>
                    }
                    .into_any()
                };
                view! {
                    <article class="det-card" class:done=st.is_some()>
                        <div class="det-head">
                            <span class="muted num" style="font-weight:800;min-width:96px">
                                {horas}
                            </span>
                            <span style="flex:1 1 200px;min-width:0">
                                <b>{titulo}{nivel.map(|n| view! { " " <span class="muted">{format!("· {n}")}</span> })}</b>
                                <small class="muted" style="display:block">
                                    {sub}
                                </small>
                            </span>
                            <MiniEquipo ids=p.personajes.clone() />
                            {estado}
                        </div>
                        <div class="team-row">{chips}</div>
                        {notas}
                        {aviso_dup}
                        {acciones}
                    </article>
                }
            })
            .collect_view();
        Some(view! { <div class="runs">{tarjetas}</div> }.into_any())
    };

    view! {
        <section class="panel mission-panel">
            <div class="section-title">
                <h2>"Leer los logs"</h2>
                <span class="rule"></span>
                {move || {
                    deteccion
                        .get()
                        .map(|det| {
                            view! {
                                <span class="muted" style="font-weight:700;font-size:12.5px">
                                    {format!("Leído: {} · {} combates", det.leido, det.combates_leidos)}
                                </span>
                            }
                        })
                }}
            </div>
            <p class="muted" style="margin:0">
                "La app lee los logs del juego (wakfu.log y el chat) solo para mirar: nunca escribe nada en la carpeta del juego. Propone las pasadas que encuentra y tú decides cuáles guardar."
            </p>
            <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap">
                <button class="btn sm primary" disabled=move || leyendo.get() on:click=move |_| leer()>
                    {move || {
                        if leyendo.get() {
                            "Leyendo…"
                        } else if deteccion.with(Option::is_some) {
                            "Volver a leer"
                        } else {
                            "Leer los logs"
                        }
                    }}
                </button>
                <label class="inline-num">
                    "Desde"
                    <input
                        class="inline-input"
                        type="date"
                        style="width:160px"
                        aria-label="Leer solo desde este día"
                        prop:value=move || desde.get()
                        on:input=move |ev| desde.set(event_target_value(&ev))
                    />
                </label>
            </div>
            {move || error.get().map(|e| view! { <p class="err-text">{e}</p> })}
        </section>
        {subidas}
        {filtros}
        {lista}
    }
}
