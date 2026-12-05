//! Formulario de combo: secuencia de hechizos de un personaje.

use leptos::prelude::*;
use wakfu_modelo::almacen::Combo;

use crate::app::datos::datos;
use crate::comun::{ico, lanzar, BotonBorrar, Campo, Icon, Modal};

#[component]
pub fn FormCombo(inicial: Combo, #[prop(into)] al_cerrar: Callback<()>) -> impl IntoView {
    let d = datos();
    let existe = !inicial.id.is_empty();
    let base = StoredValue::new(inicial.clone());
    let nombre = RwSignal::new(inicial.nombre.clone());
    let pasos = RwSignal::new(inicial.pasos.clone());
    let paso = RwSignal::new(String::new());
    let notas = RwSignal::new(inicial.notas.clone());

    let anadir = move || {
        let p = paso.get_untracked().trim().to_string();
        if !p.is_empty() {
            pasos.update(|l| l.push(p));
            paso.set(String::new());
        }
    };
    let mover = move |i: usize, delta: i32| {
        pasos.update(|l| {
            let j = i as i32 + delta;
            if j >= 0 && (j as usize) < l.len() {
                l.swap(i, j as usize);
            }
        })
    };
    let guardar = move |_| {
        let n = nombre.get_untracked().trim().to_string();
        if n.is_empty() {
            return;
        }
        let b = base.get_value();
        let doc = Combo {
            nombre: n,
            pasos: pasos.get_untracked(),
            notas: notas.get_untracked(),
            origen: if b.origen.is_empty() { "manual".into() } else { b.origen.clone() },
            orden: if b.id.is_empty() { js_sys::Date::now() } else { b.orden },
            ..b
        };
        lanzar(async move {
            d.guardar(doc).await?;
            al_cerrar.run(());
            Ok(())
        });
    };
    let borrar = move |_| {
        let id = base.get_value().id;
        lanzar(async move {
            d.borrar::<Combo>(&id).await?;
            al_cerrar.run(());
            Ok(())
        });
    };

    view! {
        <Modal
            titulo={(if existe { "Editar combo" } else { "Nuevo combo" }).to_string()}
            al_cerrar=al_cerrar
            al_enviar=guardar
            pie=move || {
                view! {
                    {existe.then(|| view! { <BotonBorrar al_confirmar=borrar /> })}
                    <span class="spacer"></span>
                    <button type="button" class="btn ghost" on:click=move |_| al_cerrar.run(())>
                        "Cancelar"
                    </button>
                    <button class="btn primary" type="submit">
                        "Guardar"
                    </button>
                }
            }
        >
            <Campo etiqueta="Nombre del combo">
                <input
                    required
                    prop:value=move || nombre.get()
                    on:input=move |ev| nombre.set(event_target_value(&ev))
                    placeholder="Ej.: Apertura con balizas"
                />
            </Campo>
            <div class="field">
                "Hechizos en orden"
                <div style="display:flex;gap:8px">
                    <input
                        class="inline-input"
                        aria-label="Hechizo"
                        prop:value=move || paso.get()
                        on:input=move |ev| paso.set(event_target_value(&ev))
                        on:keydown=move |ev| {
                            if ev.key() == "Enter" {
                                ev.prevent_default();
                                anadir();
                            }
                        }
                        placeholder="Escribe un hechizo y pulsa Intro"
                    />
                    <button type="button" class="btn" on:click=move |_| anadir()>
                        "Añadir"
                    </button>
                </div>
                {move || {
                    let l = pasos.get();
                    if l.is_empty() {
                        return view! { <span class="muted" style="font-weight:600">"Aún no hay hechizos."</span> }.into_any();
                    }
                    l.into_iter()
                        .enumerate()
                        .map(|(i, s)| {
                            view! {
                                <div style="display:flex;align-items:center;gap:6px;background:var(--ink-0);border-radius:10px;padding:4px 4px 4px 12px">
                                    <span style="color:var(--wakfu);font-weight:800;width:20px">{i + 1}</span>
                                    <span style="flex:1;color:var(--fg)">{s}</span>
                                    <button type="button" class="icon-btn" aria-label="Subir" on:click=move |_| mover(i, -1)>
                                        <Icon d=ico::UP />
                                    </button>
                                    <button type="button" class="icon-btn" aria-label="Bajar" on:click=move |_| mover(i, 1)>
                                        <Icon d=ico::DOWN />
                                    </button>
                                    <button
                                        type="button"
                                        class="icon-btn"
                                        aria-label="Quitar"
                                        on:click=move |_| {
                                            pasos
                                                .update(|l| {
                                                    l.remove(i);
                                                })
                                        }
                                    >
                                        <Icon d=ico::X />
                                    </button>
                                </div>
                            }
                        })
                        .collect_view()
                        .into_any()
                }}
            </div>
            <Campo etiqueta="Notas">
                <textarea
                    prop:value=move || notas.get()
                    on:input=move |ev| notas.set(event_target_value(&ev))
                    placeholder="Cuándo usarlo, PA/PM necesarios…"
                ></textarea>
            </Campo>
        </Modal>
    }
}
