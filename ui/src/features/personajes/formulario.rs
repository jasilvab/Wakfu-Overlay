//! Formulario de personaje (nuevo o editar).

use leptos::prelude::*;
use wakfu_modelo::almacen::Personaje;

use crate::app::datos::datos;
use crate::comun::{lanzar, BotonBorrar, Campo, Emblem, Modal, Opciones, NOMBRES_CLASES, ROLES};

#[component]
pub fn FormPersonaje(inicial: Personaje, #[prop(into)] al_cerrar: Callback<()>) -> impl IntoView {
    let d = datos();
    let es_nuevo = inicial.id.is_empty();
    let base = StoredValue::new(inicial.clone());
    let nombre = RwSignal::new(inicial.nombre.clone());
    let clase = RwSignal::new(inicial.clase.clone());
    let nivel = RwSignal::new(inicial.nivel.max(1).to_string());
    let rol = RwSignal::new(inicial.rol.clone());
    let cuenta = RwSignal::new(inicial.cuenta.max(1).to_string());
    let notas = RwSignal::new(inicial.notas.clone());

    let guardar = move |_| {
        let n = nombre.get_untracked().trim().to_string();
        if n.is_empty() {
            return;
        }
        let b = base.get_value();
        let doc = Personaje {
            id: b.id.clone(),
            nombre: n,
            clase: clase.get_untracked(),
            nivel: nivel.get_untracked().trim().parse::<u32>().unwrap_or(1).max(1),
            rol: rol.get_untracked(),
            cuenta: cuenta.get_untracked().parse().unwrap_or(1),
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
            d.borrar::<Personaje>(&id).await?;
            al_cerrar.run(());
            Ok(())
        });
    };
    let lista = |l: &[&str]| l.iter().map(|c| (c.to_string(), c.to_string())).collect::<Vec<_>>();

    view! {
        <Modal
            titulo={(if es_nuevo { "Nuevo personaje" } else { "Editar personaje" }).to_string()}
            al_cerrar=al_cerrar
            al_enviar=guardar
            pie=move || {
                view! {
                    {(!es_nuevo).then(|| view! { <BotonBorrar al_confirmar=borrar /> })}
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
            <div style="display:flex;align-items:center;gap:14px">
                {move || view! { <Emblem cls=clase.get() size=56 /> }}
                <div>
                    <b style="font-family:var(--font-display);font-size:20px">
                        {move || {
                            let n = nombre.get();
                            if n.is_empty() { "Sin nombre".to_string() } else { n }
                        }}
                    </b>
                    <div class="muted">{move || format!("{} · Nv. {}", clase.get(), nivel.get())}</div>
                </div>
            </div>
            <Campo etiqueta="Nombre">
                <input required prop:value=move || nombre.get() on:input=move |ev| nombre.set(event_target_value(&ev)) />
            </Campo>
            <div class="grid2">
                <Campo etiqueta="Clase">
                    <select on:change=move |ev| clase.set(event_target_value(&ev))>
                        <Opciones lista=lista(&NOMBRES_CLASES) actual=clase />
                    </select>
                </Campo>
                <Campo etiqueta="Nivel">
                    <input type="number" min="1" prop:value=move || nivel.get() on:input=move |ev| nivel.set(event_target_value(&ev)) />
                </Campo>
                <Campo etiqueta="Rol">
                    <select on:change=move |ev| rol.set(event_target_value(&ev))>
                        <Opciones lista=lista(&ROLES) actual=rol />
                    </select>
                </Campo>
                <Campo etiqueta="Cuenta">
                    <select on:change=move |ev| cuenta.set(event_target_value(&ev))>
                        <Opciones lista=vec![("1".into(), "Cuenta 1".into()), ("2".into(), "Cuenta 2".into())] actual=cuenta />
                    </select>
                </Campo>
            </div>
            <Campo etiqueta="Notas">
                <textarea
                    prop:value=move || notas.get()
                    on:input=move |ev| notas.set(event_target_value(&ev))
                    placeholder="Equipo, objetivos, recordatorios…"
                ></textarea>
            </Campo>
        </Modal>
    }
}
