//! Formulario de misión propia (nueva o editar).

use leptos::prelude::*;
use wakfu_modelo::almacen::{Mision, FRECUENCIAS};

use super::nombre_frecuencia;
use crate::app::datos::datos;
use crate::comun::{lanzar, BotonBorrar, Campo, Modal};

#[component]
pub fn FormMision(inicial: Mision, #[prop(into)] al_cerrar: Callback<()>) -> impl IntoView {
    let d = datos();
    let existe = !inicial.id.is_empty();
    let base = StoredValue::new(inicial.clone());
    let nombre = RwSignal::new(inicial.nombre.clone());
    let frecuencia = RwSignal::new(if inicial.frecuencia.is_empty() { "diaria".to_string() } else { inicial.frecuencia.clone() });
    let notas = RwSignal::new(inicial.notas.clone());

    let guardar = move |_| {
        let n = nombre.get_untracked().trim().to_string();
        if n.is_empty() {
            return;
        }
        let b = base.get_value();
        let doc = Mision {
            nombre: n,
            frecuencia: frecuencia.get_untracked(),
            notas: notas.get_untracked(),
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
            d.borrar::<Mision>(&id).await?;
            al_cerrar.run(());
            Ok(())
        });
    };
    let botones = FRECUENCIAS
        .into_iter()
        .map(|f| {
            view! {
                <button type="button" aria-pressed=move || (frecuencia.get() == f).to_string() on:click=move |_| frecuencia.set(f.to_string())>
                    {nombre_frecuencia(f)}
                </button>
            }
        })
        .collect_view();

    view! {
        <Modal
            titulo={(if existe { "Editar misión" } else { "Nueva misión" }).to_string()}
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
            <Campo etiqueta="Nombre">
                <input
                    required
                    prop:value=move || nombre.get()
                    on:input=move |ev| nombre.set(event_target_value(&ev))
                    placeholder="Ej.: Quête des Nations, cap. 3"
                />
            </Campo>
            <div class="field">
                "Se repite"
                <div class="seg">{botones}</div>
                <span class="muted" style="font-weight:600">
                    {move || match frecuencia.get().as_str() {
                        "semanal" => "Las marcas se reinician cada lunes.",
                        "unica" => "Queda marcada para siempre (misiones de historia, logros…).",
                        _ => "Las marcas se reinician cada día.",
                    }}
                </span>
            </div>
            <Campo etiqueta="Notas">
                <textarea
                    prop:value=move || notas.get()
                    on:input=move |ev| notas.set(event_target_value(&ev))
                    placeholder="PNJ, requisitos, recompensa…"
                ></textarea>
            </Campo>
        </Modal>
    }
}
