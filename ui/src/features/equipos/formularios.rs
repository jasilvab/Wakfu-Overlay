//! Formularios de equipo y de amigo.

use leptos::prelude::*;
use wakfu_modelo::almacen::{Amigo, Equipo, PREFIJO_AMIGO};

use super::Cara;
use crate::app::datos::datos;
use crate::comun::{lanzar, por_orden, BotonBorrar, Campo, Modal, Opciones, NOMBRES_CLASES};

/// Pie común: borrar (si existe), cancelar y guardar.
fn pie(existe: bool, borrar: impl Fn(()) + Send + Sync + 'static, al_cerrar: Callback<()>) -> impl IntoView {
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

#[component]
pub fn FormEquipo(inicial: Equipo, #[prop(into)] al_cerrar: Callback<()>) -> impl IntoView {
    let d = datos();
    let existe = !inicial.id.is_empty();
    let base = StoredValue::new(inicial.clone());
    let nombre = RwSignal::new(inicial.nombre.clone());
    let miembros = RwSignal::new(inicial.miembros.clone());
    let notas = RwSignal::new(inicial.notas.clone());

    let guardar = move |_| {
        let n = nombre.get_untracked().trim().to_string();
        if n.is_empty() {
            return;
        }
        let b = base.get_value();
        let doc = Equipo {
            id: b.id.clone(),
            nombre: n,
            miembros: miembros.get_untracked(),
            notas: notas.get_untracked(),
            orden: if b.id.is_empty() { js_sys::Date::now() } else { b.orden },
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
            d.borrar::<Equipo>(&id).await?;
            al_cerrar.run(());
            Ok(())
        });
    };

    let opcion = move |id: String, nombre: String, clase: Option<String>| {
        let i1 = id.clone();
        view! {
            <button
                type="button"
                aria-pressed=move || miembros.with(|m| m.contains(&i1)).to_string()
                on:click=move |_| {
                    miembros
                        .update(|m| {
                            if let Some(p) = m.iter().position(|x| *x == id) {
                                m.remove(p);
                            } else {
                                m.push(id.clone());
                            }
                        })
                }
            >
                <Cara nombre=nombre.clone() clase=clase size=26 />
                {nombre}
            </button>
        }
    };

    let cuentas = move || {
        let mut l = d.personajes.get();
        l.sort_by(por_orden);
        [1u32, 2]
            .into_iter()
            .filter_map(|cuenta| {
                let lista: Vec<_> = l.iter().filter(|c| c.cuenta.max(1) == cuenta).cloned().collect();
                (!lista.is_empty()).then(|| {
                    view! {
                        <div class="field">
                            {format!("Cuenta {cuenta}")}
                            <div class="member-pick">
                                {lista.into_iter().map(|c| opcion(c.id, c.nombre, Some(c.clase))).collect_view()}
                            </div>
                        </div>
                    }
                })
            })
            .collect_view()
    };
    let amigos = move || {
        let mut l = d.amigos.get();
        l.sort_by(por_orden);
        (!l.is_empty()).then(|| {
            view! {
                <div class="field">
                    "Amigos"
                    <div class="member-pick">
                        {l.into_iter().map(|a| opcion(format!("{PREFIJO_AMIGO}{}", a.id), a.nombre, a.clase)).collect_view()}
                    </div>
                </div>
            }
        })
    };

    view! {
        <Modal
            titulo={(if existe { "Editar equipo" } else { "Nuevo equipo" }).to_string()}
            al_cerrar=al_cerrar
            al_enviar=guardar
            pie=move || pie(existe, borrar, al_cerrar)
        >
            <Campo etiqueta="Nombre del equipo">
                <input
                    required
                    prop:value=move || nombre.get()
                    on:input=move |ev| nombre.set(event_target_value(&ev))
                    placeholder="Ej.: Tanque + curas + 4 DPS"
                />
            </Campo>
            {move || {
                let n = miembros.with(Vec::len);
                let texto = if n > 6 {
                    format!("{n} elegidos · en Wakfu un grupo es de 6 como máximo")
                } else {
                    format!("{n} elegidos · mezcla personajes de las dos cuentas y amigos como quieras")
                };
                view! {
                    <span class={if n > 6 { "err-text" } else { "muted" }} style="font-weight:700;font-size:12.5px">
                        {texto}
                    </span>
                }
            }}
            {cuentas}
            {amigos}
            <Campo etiqueta="Notas">
                <textarea
                    prop:value=move || notas.get()
                    on:input=move |ev| notas.set(event_target_value(&ev))
                    placeholder="Horarios, composición, para qué mazmorras…"
                ></textarea>
            </Campo>
        </Modal>
    }
}

#[component]
pub fn FormAmigo(inicial: Amigo, #[prop(into)] al_cerrar: Callback<()>) -> impl IntoView {
    let d = datos();
    let existe = !inicial.id.is_empty();
    let base = StoredValue::new(inicial.clone());
    let nombre = RwSignal::new(inicial.nombre.clone());
    let clase = RwSignal::new(inicial.clase.clone().unwrap_or_default());
    let nivel = RwSignal::new(inicial.nivel.map(|n| n.to_string()).unwrap_or_default());
    let notas = RwSignal::new(inicial.notas.clone());

    let guardar = move |_| {
        let n = nombre.get_untracked().trim().to_string();
        if n.is_empty() {
            return;
        }
        let b = base.get_value();
        let c = clase.get_untracked();
        let doc = Amigo {
            id: b.id.clone(),
            nombre: n,
            clase: (!c.is_empty()).then_some(c),
            nivel: nivel.get_untracked().trim().parse::<u32>().ok().filter(|n| *n > 0),
            notas: notas.get_untracked(),
            orden: if b.id.is_empty() { js_sys::Date::now() } else { b.orden },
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
            d.borrar::<Amigo>(&id).await?;
            al_cerrar.run(());
            Ok(())
        });
    };
    let mut clases = vec![(String::new(), "No sé".to_string())];
    clases.extend(NOMBRES_CLASES.iter().map(|c| (c.to_string(), c.to_string())));

    view! {
        <Modal
            titulo={(if existe { "Editar amigo" } else { "Nuevo amigo" }).to_string()}
            al_cerrar=al_cerrar
            al_enviar=guardar
            pie=move || pie(existe, borrar, al_cerrar)
        >
            <Campo etiqueta="Nombre del personaje">
                <input required prop:value=move || nombre.get() on:input=move |ev| nombre.set(event_target_value(&ev)) />
            </Campo>
            <div class="grid2">
                <Campo etiqueta="Clase">
                    <select on:change=move |ev| clase.set(event_target_value(&ev))>
                        <Opciones lista=clases actual=clase />
                    </select>
                </Campo>
                <Campo etiqueta="Nivel">
                    <input type="number" min="1" prop:value=move || nivel.get() on:input=move |ev| nivel.set(event_target_value(&ev)) />
                </Campo>
            </div>
            <Campo etiqueta="Notas">
                <textarea
                    prop:value=move || notas.get()
                    on:input=move |ev| notas.set(event_target_value(&ev))
                    placeholder="Cuándo juega, qué le falta…"
                ></textarea>
            </Campo>
        </Modal>
    }
}
