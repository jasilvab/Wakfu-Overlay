//! Editor de builds a pantalla completa. Trabaja sobre un borrador ([`Borrador`]) y solo guarda al
//! pulsar «Guardar». Cada cambio recalcula los totales con el back (`builds_calcular`).
//!
//! - [`piezas`]: las 15 ranuras, la pieza elegida con sus efectos, elementos y engarces.
//! - [`buscador`]: elegir una pieza del catálogo para una ranura.
//! - [`sublimaciones`], [`aptitudes`], [`totales`] (características y avisos) y [`danio`].

mod aptitudes;
mod buscador;
mod danio;
mod piezas;
mod sublimaciones;
mod totales;

use leptos::prelude::*;
use wakfu_modelo::builds::{Build, StatObjetivo};
use wakfu_modelo::calculo::Totales;
use wakfu_modelo::catalogo::ELEMENTOS;

use super::catalogo::{cat, ORDEN_DESCARGA};
use super::fuente;
use crate::app::datos::datos;
use crate::comun::{ico, lanzar, BotonBorrar, Campo, Emblem, Icon, Opciones, ESTADOS_BUILD, NOMBRES_CLASES};
use crate::features::mazmorras::comun::personajes_ordenados;

/// El borrador de la build y sus totales calculados.
#[derive(Clone, Copy)]
pub struct Borrador {
    pub b: RwSignal<Build>,
    pub totales: RwSignal<Option<Totales>>,
    /// ranura elegida en la rejilla de piezas
    pub ranura: RwSignal<Option<String>>,
    /// ranura para la que está abierto el buscador
    pub buscando: RwSignal<Option<String>>,
}

impl Borrador {
    /// Nivel de la build (245 si no tiene).
    pub fn nivel(self) -> u32 {
        self.b.with_untracked(|b| b.nivel.unwrap_or(245))
    }
}

/// Campo de texto ligado a una parte de la build.
fn texto(b: RwSignal<Build>, leer: fn(&Build) -> String, poner: fn(&mut Build, String)) -> (Signal<String>, impl Fn(leptos::ev::Event) + Copy) {
    (Signal::derive(move || b.with(leer)), move |ev| b.update(|x| poner(x, event_target_value(&ev))))
}

#[component]
pub fn Editor(inicial: Build, #[prop(into)] al_cerrar: Callback<()>) -> impl IntoView {
    let d = datos();
    let c = cat();
    let existe = !inicial.id.is_empty();
    let original = StoredValue::new(inicial.clone());
    let br = Borrador { b: RwSignal::new(inicial), totales: RwSignal::new(None), ranura: RwSignal::new(None), buscando: RwSignal::new(None) };
    provide_context(br);
    let b = br.b;

    // recalcula los totales cuando cambia el borrador (descarta respuestas viejas)
    let turno = StoredValue::new(0u64);
    Effect::new(move |_| {
        let build = b.get();
        turno.update_value(|t| *t += 1);
        let mio = turno.get_value();
        leptos::task::spawn_local(async move {
            if let Ok(t) = fuente::calcular(&build).await {
                if turno.try_get_value() == Some(mio) {
                    let _ = br.totales.try_set(Some(t));
                }
            }
        });
    });
    // pide al catálogo las piezas que tengan id (para efectos y engarces)
    Effect::new(move |_| {
        let hay = c.hay();
        if hay {
            b.with(|x| x.piezas.iter().filter_map(|p| p.id).for_each(|id| c.pedir(id)));
        }
    });

    let cambiado = move || b.with(|x| *x != original.get_value());
    let guardar = move |_| {
        let mut doc = b.get_untracked();
        doc.nombre = doc.nombre.trim().to_string();
        if doc.nombre.is_empty() {
            crate::comun::avisar_error("Ponle un nombre a la build antes de guardarla.");
            return;
        }
        if doc.id.is_empty() {
            doc.orden = js_sys::Date::now();
        }
        if doc.estado.is_empty() {
            doc.estado = "Objetivo".into();
        }
        if doc.origen.is_none() {
            doc.origen = Some("editor".into());
        }
        if doc.version.is_none() {
            doc.version = c.estado.with_untracked(|e| e.as_ref().and_then(|e| e.version.clone()));
        }
        doc.objetivos.retain(|o| !o.nombre.trim().is_empty() || !o.valor.trim().is_empty());
        lanzar(async move {
            d.guardar(doc).await?;
            crate::comun::avisar("Build guardada.");
            al_cerrar.run(());
            Ok(())
        });
    };
    let borrar = move |_| {
        let id = original.get_value().id;
        lanzar(async move {
            d.borrar::<Build>(&id).await?;
            al_cerrar.run(());
            Ok(())
        });
    };

    let (nombre, al_nombre) = texto(b, |x| x.nombre.clone(), |x, v| x.nombre = v);
    let (url, al_url) = texto(b, |x| x.url.clone(), |x, v| x.url = v);
    let (notas, al_notas) = texto(b, |x| x.notas.clone(), |x, v| x.notas = v);
    let clase = Signal::derive(move || b.with(|x| x.clase.clone()));
    let estado = Signal::derive(move || b.with(|x| if x.estado.is_empty() { "Objetivo".into() } else { x.estado.clone() }));
    let pid = Signal::derive(move || b.with(|x| x.personaje_id.clone().unwrap_or_default()));
    let elemento = Signal::derive(move || b.with(|x| x.editor.as_ref().and_then(|e| e.elemento.clone()).unwrap_or_default()));

    let mut clases = vec![(String::new(), "Sin clase".to_string())];
    clases.extend(NOMBRES_CLASES.iter().map(|c| (c.to_string(), c.to_string())));
    let mut elementos = vec![(String::new(), "Sin elegir (el mayor)".to_string())];
    elementos.extend(ELEMENTOS.iter().map(|e| (e.to_string(), crate::comun::capitalizar(e))));
    let estados: Vec<(String, String)> = ESTADOS_BUILD.iter().map(|s| (s.to_string(), s.to_string())).collect();

    let objetivos = move || {
        let l = b.with(|x| x.objetivos.clone());
        l.into_iter()
            .enumerate()
            .map(|(i, o)| {
                view! {
                    <div class="kv">
                        <input
                            class="inline-input"
                            aria-label="Característica"
                            prop:value=o.nombre.clone()
                            on:change=move |ev| b.update(|x| if let Some(s) = x.objetivos.get_mut(i) { s.nombre = event_target_value(&ev) })
                            placeholder="Dominio distancia"
                        />
                        <input
                            class="inline-input"
                            aria-label="Valor"
                            prop:value=o.valor.clone()
                            on:change=move |ev| b.update(|x| if let Some(s) = x.objetivos.get_mut(i) { s.valor = event_target_value(&ev) })
                            placeholder="1.200"
                        />
                        <button
                            type="button"
                            class="icon-btn"
                            aria-label="Quitar"
                            on:click=move |_| {
                                b.update(|x| {
                                    if i < x.objetivos.len() {
                                        x.objetivos.remove(i);
                                    }
                                })
                            }
                        >
                            <Icon d=ico::X />
                        </button>
                    </div>
                }
            })
            .collect_view()
    };

    let sin_catalogo = move || {
        c.falta().then(|| {
            view! {
                <div class="warn-box">
                    <b>"Falta el catálogo de objetos del juego"</b>
                    <span>
                        "Para elegir piezas, runas y sublimaciones descárgalo una vez (datos públicos de Ankama) con esta orden en la carpeta del proyecto:"
                    </span>
                    <code class="code">{ORDEN_DESCARGA}</code>
                    <button type="button" class="btn sm" style="align-self:flex-start" on:click=move |_| c.recargar()>
                        <Icon d=ico::REFRESH />
                        "Ya lo descargué"
                    </button>
                </div>
            }
        })
    };

    view! {
        <header class="head">
            <div>
                <span class="kicker">{if existe { "Editar build" } else { "Nueva build" }}</span>
                <h1 style="display:flex;align-items:center;gap:12px">
                    {move || (!clase.get().is_empty()).then(|| view! { <Emblem cls=clase.get() size=40 /> })}
                    {move || {
                        let n = nombre.get();
                        if n.trim().is_empty() { "Build sin nombre".to_string() } else { n }
                    }}
                </h1>
                <p>
                    {move || {
                        c.estado
                            .get()
                            .map(|e| match (e.hay, e.version) {
                                (true, Some(v)) => format!("Catálogo del juego {v}. Los totales incluyen base, aptitudes, equipo y runas."),
                                (true, None) => "Los totales incluyen base, aptitudes, equipo y runas.".to_string(),
                                _ => "Sin catálogo: los totales salen del texto de los efectos de cada pieza.".to_string(),
                            })
                            .unwrap_or_default()
                    }}
                </p>
            </div>
            <div style="display:flex;gap:8px;flex-wrap:wrap;align-items:center">
                {existe.then(|| view! { <BotonBorrar al_confirmar=borrar /> })}
                <button class="btn ghost" on:click=move |_| al_cerrar.run(())>
                    {move || if cambiado() { "Salir sin guardar" } else { "Volver" }}
                </button>
                <button class="btn primary" on:click=move |_| guardar(())>
                    <Icon d=ico::CHECK />
                    "Guardar"
                </button>
            </div>
        </header>
        {sin_catalogo}
        <div class="editor">
            <div class="editor-main">
                <section class="card">
                    <div class="card-head">
                        <h3>"Datos"</h3>
                    </div>
                    <Campo etiqueta="Nombre de la build">
                        <input prop:value=nombre on:input=al_nombre placeholder="Ej.: Distancia fuego para mazmorras" />
                    </Campo>
                    <div class="grid3">
                        <Campo etiqueta="Clase">
                            <select on:change=move |ev| b.update(|x| x.clase = event_target_value(&ev))>
                                <Opciones lista=clases actual=clase />
                            </select>
                        </Campo>
                        <Campo etiqueta="Nivel">
                            <input
                                type="number"
                                min="1"
                                max="245"
                                prop:value=move || b.with(|x| x.nivel.map(|n| n.to_string()).unwrap_or_default())
                                on:change=move |ev| b.update(|x| x.nivel = event_target_value(&ev).trim().parse::<u32>().ok().filter(|n| *n > 0).map(|n| n.min(245)))
                            />
                        </Campo>
                        <Campo etiqueta="Estado">
                            <select on:change=move |ev| b.update(|x| x.estado = event_target_value(&ev))>
                                <Opciones lista=estados actual=estado />
                            </select>
                        </Campo>
                        <Campo etiqueta="Personaje">
                            <select
                                on:change=move |ev| {
                                    let v = event_target_value(&ev);
                                    b.update(|x| x.personaje_id = (!v.is_empty()).then_some(v))
                                }
                            >
                                <Opciones
                                    lista={
                                        let mut l = vec![(String::new(), "Ninguno (solo biblioteca)".to_string())];
                                        l.extend(untrack(|| personajes_ordenados(&d)).into_iter().map(|c| (c.id, format!("{} · {} {}", c.nombre, c.clase, c.nivel))));
                                        l
                                    }
                                    actual=pid
                                />
                            </select>
                        </Campo>
                        <Campo etiqueta="Elemento principal">
                            <select
                                on:change=move |ev| {
                                    let v = event_target_value(&ev);
                                    b.update(|x| x.editor.get_or_insert_with(Default::default).elemento = (!v.is_empty()).then_some(v))
                                }
                            >
                                <Opciones lista=elementos actual=elemento />
                            </select>
                        </Campo>
                        <Campo etiqueta="Enlace">
                            <input type="url" prop:value=url on:input=al_url placeholder="https://…" />
                        </Campo>
                    </div>
                </section>
                <piezas::Piezas />
                <sublimaciones::Sublimaciones />
                <aptitudes::Aptitudes />
                <danio::Danio />
                <section class="card">
                    <div class="card-head">
                        <h3>"Objetivos y notas"</h3>
                    </div>
                    <div class="field">
                        "Características objetivo (además de las del equipo)" {objetivos}
                        <button
                            type="button"
                            class="btn sm"
                            style="align-self:flex-start"
                            on:click=move |_| b.update(|x| x.objetivos.push(StatObjetivo::default()))
                        >
                            <Icon d=ico::PLUS />
                            "Añadir característica"
                        </button>
                    </div>
                    <Campo etiqueta="Notas">
                        <textarea prop:value=notas on:input=al_notas placeholder="Runas, piezas que faltan, dónde se consigue cada una…"></textarea>
                    </Campo>
                </section>
            </div>
            <aside class="editor-side">
                <totales::Totales />
            </aside>
        </div>
        {move || br.buscando.get().map(|r| view! { <buscador::Buscador ranura=r /> })}
    }
}
