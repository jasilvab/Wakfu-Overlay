//! Importar una build pública de Wakfuli por su enlace: una sola petición, solo al pulsar
//! «Traer la build»; luego se revisa, se elige personaje y se guarda.

use leptos::prelude::*;
use wakfu_modelo::builds::Build;

use super::fuente;
use crate::app::datos::datos;
use crate::comun::{lanzar, Campo, Emblem, Modal};
use crate::features::mazmorras::comun::personajes_ordenados;

/// ¿Lleva el texto un uuid de build? (como lo busca el back)
fn tiene_uuid(s: &str) -> bool {
    let b = s.as_bytes();
    let hex = |c: u8| c.is_ascii_hexdigit();
    let grupos = [8, 4, 4, 4, 12];
    (0..b.len()).any(|i| {
        let mut p = i;
        for (k, n) in grupos.iter().enumerate() {
            if p + n > b.len() || !b[p..p + n].iter().all(|c| hex(*c)) {
                return false;
            }
            p += n;
            if k < 4 {
                if p >= b.len() || b[p] != b'-' {
                    return false;
                }
                p += 1;
            }
        }
        true
    })
}

#[component]
pub fn FormImportar(personaje: Option<String>, #[prop(into)] al_cerrar: Callback<()>) -> impl IntoView {
    let d = datos();
    let enlace = RwSignal::new(String::new());
    let pid = RwSignal::new(personaje.unwrap_or_default());
    let trayendo = RwSignal::new(false);
    let error = RwSignal::new(String::new());
    let traida = RwSignal::new(None::<Build>);

    let traer = move |_| {
        let e = enlace.get_untracked();
        if !tiene_uuid(&e) || trayendo.get_untracked() {
            return;
        }
        trayendo.set(true);
        error.set(String::new());
        leptos::task::spawn_local(async move {
            match fuente::importar_wakfuli(&e).await {
                Ok(b) => {
                    let _ = traida.try_set(Some(b));
                }
                Err(x) => {
                    let _ = error.try_set(x);
                }
            }
            let _ = trayendo.try_set(false);
        });
    };
    let guardar = move |_| {
        let Some(mut b) = traida.get_untracked() else { return };
        let p = pid.get_untracked();
        b.id = String::new();
        b.personaje_id = (!p.is_empty()).then_some(p);
        if b.estado.is_empty() {
            b.estado = "Objetivo".into();
        }
        b.orden = js_sys::Date::now();
        lanzar(async move {
            d.guardar(b).await?;
            al_cerrar.run(());
            Ok(())
        });
    };

    view! {
        <Modal
            titulo="Importar build de Wakfuli"
            al_cerrar=al_cerrar
            al_enviar=guardar
            pie=move || {
                view! {
                    <span class="spacer"></span>
                    <button type="button" class="btn ghost" on:click=move |_| al_cerrar.run(())>
                        "Cancelar"
                    </button>
                    <button class="btn primary" type="submit" disabled=move || traida.with(Option::is_none)>
                        "Guardar build"
                    </button>
                }
            }
        >
            <Campo etiqueta="1. Enlace de la build">
                <div style="display:flex;gap:8px">
                    <input
                        class="inline-input"
                        prop:value=move || enlace.get()
                        on:input=move |ev| {
                            enlace.set(event_target_value(&ev));
                            error.set(String::new());
                        }
                        on:keydown=move |ev| {
                            if ev.key() == "Enter" {
                                ev.prevent_default();
                                traer(());
                            }
                        }
                        placeholder="https://wakfuli.com/builder/…"
                    />
                    <button type="button" class="btn" disabled=move || !tiene_uuid(&enlace.get()) || trayendo.get() on:click=move |_| traer(())>
                        {move || if trayendo.get() { "Trayendo…" } else { "Traer la build" }}
                    </button>
                </div>
            </Campo>
            <span class="muted" style="font-size:12.5px">
                "Se hace una sola petición a Wakfuli, solo cuando pulsas el botón. Los nombres salen en español, como en el juego, para reconocer el botín."
            </span>
            {move || (!error.get().is_empty()).then(|| view! { <p class="err-text" style="margin:0">{error.get()}</p> })}
            {move || {
                traida
                    .get()
                    .map(|b| {
                        let objetivo = d.personajes.with(|l| l.iter().find(|c| c.id == pid.get()).cloned());
                        let otra = objetivo.filter(|c| !b.clase.is_empty() && !c.clase.is_empty() && c.clase != b.clase);
                        view! {
                            <div class="card" style="background:var(--ink-0);padding:12px">
                                <div style="display:flex;align-items:center;gap:10px">
                                    <Emblem cls=b.clase.clone() size=34 />
                                    <div>
                                        <b>{b.nombre.clone()}</b>
                                        <div class="muted">
                                            {format!(
                                                "{} · Nv. {} · {} objetos · {} sublimaciones{}",
                                                b.clase,
                                                b.nivel.map(|n| n.to_string()).unwrap_or("?".into()),
                                                b.piezas.len(),
                                                b.sublimaciones.len(),
                                                b.autor.as_ref().filter(|a| !a.is_empty()).map(|a| format!(" · de {a}")).unwrap_or_default(),
                                            )}
                                        </div>
                                    </div>
                                </div>
                                {otra
                                    .map(|c| {
                                        view! {
                                            <p class="err-text" style="margin:0">
                                                {format!("Ojo: esta build es de {} y {} es {}.", b.clase, c.nombre, c.clase)}
                                            </p>
                                        }
                                    })}
                            </div>
                        }
                    })
            }}
            <Campo etiqueta="2. ¿Para qué personaje?">
                <select on:change=move |ev| pid.set(event_target_value(&ev))>
                    <option value="" selected=move || pid.get().is_empty()>
                        "Ninguno: solo guardarla en la biblioteca"
                    </option>
                    {untrack(|| personajes_ordenados(&d))
                        .into_iter()
                        .map(|c| {
                            let id = c.id.clone();
                            view! {
                                <option value=c.id.clone() selected=move || pid.get() == id>
                                    {format!("{} · {} {}", c.nombre, c.clase, c.nivel)}
                                </option>
                            }
                        })
                        .collect_view()}
                </select>
            </Campo>
        </Modal>
    }
}
