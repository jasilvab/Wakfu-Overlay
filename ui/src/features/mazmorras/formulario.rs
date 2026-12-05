//! Formulario de mazmorra (nueva o editar).

use leptos::prelude::*;
use wakfu_modelo::almacen::{Mazmorra, FRANJAS_MODULOX};

use crate::app::datos::datos;
use crate::comun::{franja_de, franja_modulox, lanzar, BotonBorrar, Campo, Modal, Opciones, FRANJAS, TIPOS_MAZMORRA};

#[component]
pub fn FormMazmorra(inicial: Mazmorra, #[prop(into)] al_cerrar: Callback<()>) -> impl IntoView {
    let d = datos();
    let es_nuevo = inicial.id.is_empty();
    let mut jefes = inicial.jefes.clone();
    if let Some(j) = inicial.jefe_antiguo.clone().filter(|j| !jefes.contains(j)) {
        jefes.push(j);
    }
    let base = StoredValue::new(inicial.clone());
    let nombre = RwSignal::new(inicial.nombre.clone());
    let nivel = RwSignal::new(inicial.nivel.map(|n| n.to_string()).unwrap_or_default());
    let tipo = RwSignal::new(if inicial.tipo.is_empty() { "mazmorra".to_string() } else { inicial.tipo.clone() });
    let zona = RwSignal::new(inicial.zona.clone());
    let estelas = RwSignal::new(inicial.estelas);
    let jefes = RwSignal::new(jefes.join(", "));
    let notas = RwSignal::new(inicial.notas.clone());

    let guardar = move |_| {
        let n = nombre.get_untracked().trim().to_string();
        if n.is_empty() {
            return;
        }
        let mut lista: Vec<String> = Vec::new();
        for j in jefes.get_untracked().split(',').map(str::trim).filter(|j| !j.is_empty()) {
            if !lista.iter().any(|x| x == j) {
                lista.push(j.to_string());
            }
        }
        let b = base.get_value();
        let doc = Mazmorra {
            nombre: n,
            jefes: lista,
            nivel: nivel.get_untracked().trim().parse().ok().filter(|n| *n > 0),
            zona: zona.get_untracked().trim().to_string(),
            estelas: estelas.get_untracked(),
            notas: notas.get_untracked(),
            tipo: tipo.get_untracked(),
            orden: if b.id.is_empty() { js_sys::Date::now() } else { b.orden },
            jefe_antiguo: None,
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
            d.borrar::<Mazmorra>(&id).await?;
            al_cerrar.run(());
            Ok(())
        });
    };

    let frances = inicial.nombre_fr.clone().map(|fr| {
        let extra = match inicial.origen_nombre.as_deref() {
            Some("aprox") => " · el nombre en español es aproximado: cámbialo por el que ves en el juego",
            Some("llave") => " · nombre tomado de su llave en el juego",
            _ => "",
        };
        view! {
            <p class="muted" style="margin:0">
                "En francés: "
                <b>{fr}</b>
                {extra}
            </p>
        }
    });

    view! {
        <Modal
            titulo={(if es_nuevo { "Nueva mazmorra" } else { "Editar mazmorra" }).to_string()}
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
            <Campo etiqueta="Nombre de la mazmorra">
                <input
                    required
                    placeholder="Ej.: Mazmorra Milubo"
                    prop:value=move || nombre.get()
                    on:input=move |ev| nombre.set(event_target_value(&ev))
                />
            </Campo>
            {frances}
            <div class="grid2">
                <Campo etiqueta="Nivel de la mazmorra">
                    <input type="number" min="1" prop:value=move || nivel.get() on:input=move |ev| nivel.set(event_target_value(&ev)) />
                </Campo>
                <Campo etiqueta="Tipo">
                    <select on:change=move |ev| tipo.set(event_target_value(&ev))>
                        <Opciones lista=TIPOS_MAZMORRA.iter().map(|(k, l)| (k.to_string(), l.to_string())).collect() actual=tipo />
                    </select>
                </Campo>
                <Campo etiqueta="Zona">
                    <input prop:value=move || zona.get() on:input=move |ev| zona.set(event_target_value(&ev)) />
                </Campo>
                <label class="check">
                    <input type="checkbox" prop:checked=move || estelas.get() on:change=move |ev| estelas.set(event_target_checked(&ev)) />
                    "Tiene estelas"
                </label>
            </div>
            <Campo etiqueta="Jefes (separados por comas)">
                <input
                    placeholder="Como salen en Wakfuli o en el combate"
                    prop:value=move || jefes.get()
                    on:input=move |ev| jefes.set(event_target_value(&ev))
                />
            </Campo>
            <span class="muted" style="font-weight:600;font-size:12.5px;margin-top:-6px">
                "Con los jefes anotados, la app sabe de qué mazmorra caen las piezas de tus builds."
            </span>
            {move || {
                let n: u32 = nivel.get().trim().parse().ok().filter(|n| *n > 0)?;
                let (a, b) = FRANJAS[franja_de(Some(n))?];
                let tramo = match franja_modulox(n) {
                    Some(i) => format!("{}–{}", FRANJAS_MODULOX[i].0, FRANJAS_MODULOX[i].1),
                    None => "fuera de los tramos".into(),
                };
                Some(view! { <p class="muted" style="margin:0">{format!("Franja {a}–{b} · tramo Modulox {tramo}")}</p> })
            }}
            <Campo etiqueta="Notas">
                <textarea
                    prop:value=move || notas.get()
                    on:input=move |ev| notas.set(event_target_value(&ev))
                    placeholder="Mecánicas del jefe, estelas que conviene, botín buscado…"
                ></textarea>
            </Campo>
        </Modal>
    }
}
