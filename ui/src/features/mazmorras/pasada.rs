//! Formulario «Registrar pasada» / «Editar pasada»: mazmorra, día, quién fue, para qué misión contó,
//! modo, resultado, estasis, estelas y notas, con los avisos de lo que no cuadra.
//!
//! Si viene de una propuesta del detector de pasadas, al guardar se llama a `pasadas_confirmar`
//! (que además marca la propuesta como vista y aprende el jefe).

use leptos::prelude::*;
use wakfu_modelo::almacen::{Pasada, Personaje, PropuestaPasada, TipoMision, FRANJAS_MODULOX};

use super::comun::{por_personaje, OpcionesMazmorra};
use super::pasada_misiones::SelectorMisiones;
use super::pasada_quien::SelectorPersonajes;
use crate::app::datos::datos;
use crate::comun::{
    estasis, franja_modulox, lanzar, num_js, personajes_pasada, BotonBorrar, Campo, IndiceMisiones, InsigniaEstasis, Modal, Opciones,
};

#[component]
pub fn FormPasada(inicial: Pasada, #[prop(optional)] propuesta: Option<PropuestaPasada>, #[prop(into)] al_cerrar: Callback<()>) -> impl IntoView {
    let d = datos();
    let mut ini = inicial;
    if !ini.id.is_empty() && ini.personajes.is_empty() && ini.equipo_id.is_some() {
        ini.personajes = d.equipos.with_untracked(|e| personajes_pasada(&ini, e));
    }
    let id_inicial = ini.id.clone();
    let es_nuevo = ini.id.is_empty();
    let f = RwSignal::new(ini);
    let propuesta = StoredValue::new(propuesta);

    let mazmorra = Memo::new(move |_| {
        let id = f.with(|f| f.mazmorra_id.clone())?;
        d.mazmorras.with(|l| l.iter().find(|m| m.id == id).cloned())
    });
    // franja Modulox según el nivel de la mazmorra
    let franja_maz = Memo::new(move |_| mazmorra.get().and_then(|m| m.nivel).and_then(franja_modulox));

    let avisos = Memo::new(move |_| {
        let p = f.get();
        let mut notas = Vec::new();
        let personajes = d.personajes.get();
        let equipos = d.equipos.get();
        let indice = d.pasadas.with(|l| IndiceMisiones::nuevo(l, &equipos));
        let de = |m: &wakfu_modelo::almacen::MisionPasada| -> Vec<Personaje> {
            let ids: Vec<String> = match &m.personajes {
                Some(l) => l.iter().filter(|c| p.personajes.contains(c)).cloned().collect(),
                None => p.personajes.clone(),
            };
            ids.iter().filter_map(|id| personajes.iter().find(|c| &c.id == id).cloned()).collect()
        };
        let nombres = |l: &[Personaje]| l.iter().map(|c| c.nombre.clone()).collect::<Vec<_>>().join(", ");
        let modulox = p.misiones.iter().find(|m| m.tipo == TipoMision::Modulox);
        let lagrimas = p.misiones.iter().find(|m| m.tipo == TipoMision::Lagrimas);
        if (modulox.is_some() || lagrimas.is_some()) && p.modo != "modulado" {
            notas.push("Ojo: en el juego la caza Modulox y las lágrimas solo cuentan en modo modulado.".to_string());
        }
        if let Some(m) = modulox {
            match m.franja.map(|f| f as usize).or(franja_maz.get()).filter(|f| *f < FRANJAS_MODULOX.len()) {
                None => notas.push("Elige la franja de la caza Modulox.".into()),
                Some(fr) => {
                    let (a, b) = FRANJAS_MODULOX[fr];
                    let quien = de(m);
                    let bloqueados: Vec<Personaje> = quien.iter().filter(|c| c.nivel < a).cloned().collect();
                    if !bloqueados.is_empty() {
                        let verbo = if bloqueados.len() == 1 { " aún no llega" } else { " aún no llegan" };
                        notas.push(format!("{}{verbo} a la franja {a}–{b}.", nombres(&bloqueados)));
                    }
                    let repetidos: Vec<Personaje> = quien
                        .iter()
                        .filter(|c| indice.de(&p.fecha, &c.id).modulox.get(&fr).is_some_and(|r| r.id != p.id))
                        .cloned()
                        .collect();
                    if !repetidos.is_empty() {
                        notas.push(format!("{} ya tiene esa caza Modulox registrada ese día.", nombres(&repetidos)));
                    }
                }
            }
        }
        if let Some(m) = lagrimas {
            let mes = p.fecha.get(..7).unwrap_or_default().to_string();
            let calmado = d.ogrest.with(|l| l.iter().find(|o| o.id == mes).is_some_and(|o| o.calmado));
            if !calmado {
                notas.push("Ese mes no está marcado que Ogrest esté calmado (lo cambias en Lágrimas).".into());
            }
            let repetidos: Vec<Personaje> =
                de(m).into_iter().filter(|c| indice.de(&p.fecha, &c.id).lagrimas.iter().any(|(r, _)| r.id != p.id)).collect();
            if !repetidos.is_empty() {
                notas.push(format!("{} ya cobró lágrimas ese día.", nombres(&repetidos)));
            }
        }
        notas
    });

    let listo = Memo::new(move |_| {
        f.with(|p| {
            let falta_franja = p.misiones.iter().any(|m| m.tipo == TipoMision::Modulox && m.franja.is_none() && franja_maz.get().is_none());
            (p.mazmorra_id.is_some() || !p.misiones.is_empty()) && p.personajes.len() + p.amigos.len() > 0 && !falta_franja
        })
    });

    let guardar = move |_| {
        if !listo.get_untracked() {
            return;
        }
        let mut p = f.get_untracked();
        let franja = franja_maz.get_untracked();
        let todos = p.personajes.clone();
        for m in &mut p.misiones {
            if por_personaje(m.tipo) {
                m.personajes = Some(match &m.personajes {
                    Some(l) => l.iter().filter(|c| todos.contains(c)).cloned().collect(),
                    None => todos.clone(),
                });
            }
            if m.tipo == TipoMision::Lagrimas {
                m.lagrimas = Some(m.lagrimas.unwrap_or(0));
            }
            if m.tipo == TipoMision::Modulox {
                m.franja = m.franja.or(franja.map(|f| f as u32));
            }
        }
        p.equipo_id = None;
        let pr = propuesta.get_value();
        lanzar(async move {
            match pr {
                Some(pr) => d.confirmar(&pr, p).await?,
                None => d.guardar(p).await?,
            };
            al_cerrar.run(());
            Ok(())
        });
    };
    let borrar = move |_| {
        let id = id_inicial.clone();
        lanzar(async move {
            d.borrar::<Pasada>(&id).await?;
            al_cerrar.run(());
            Ok(())
        });
    };

    let mazmorra_actual = Signal::derive(move || f.with(|p| p.mazmorra_id.clone().unwrap_or_default()));
    let estelas = Signal::derive(move || f.with(|p| p.estelas.to_string()));
    let resultado = Signal::derive(move || f.with(|p| p.resultado.clone()));

    view! {
        <Modal
            titulo={(if es_nuevo { "Registrar pasada" } else { "Editar pasada" }).to_string()}
            al_cerrar=al_cerrar
            al_enviar=guardar
            pie=move || {
                view! {
                    {(!es_nuevo).then(|| view! { <BotonBorrar al_confirmar=borrar /> })}
                    <span class="spacer"></span>
                    <button type="button" class="btn ghost" on:click=move |_| al_cerrar.run(())>
                        "Cancelar"
                    </button>
                    <button class="btn primary" type="submit" disabled=move || !listo.get()>
                        "Guardar"
                    </button>
                }
            }
        >
            <div class="grid2">
                <Campo etiqueta="Mazmorra">
                    <select on:change=move |ev| {
                        let v = event_target_value(&ev);
                        f.update(|p| p.mazmorra_id = (!v.is_empty()).then_some(v));
                    }>
                        <option value="" prop:selected=move || mazmorra_actual.with(String::is_empty)>
                            {move || if f.with(|p| p.misiones.is_empty()) { "Elige…" } else { "Sin mazmorra (solo la misión)" }}
                        </option>
                        <OpcionesMazmorra actual=mazmorra_actual />
                    </select>
                </Campo>
                <Campo etiqueta="Día">
                    <input
                        type="date"
                        prop:value=move || f.with(|p| p.fecha.clone())
                        on:input=move |ev| f.update(|p| p.fecha = event_target_value(&ev))
                    />
                </Campo>
            </div>
            <SelectorPersonajes f=f />
            <SelectorMisiones f=f franja_maz=franja_maz />
            {move || {
                let n = avisos.get();
                (!n.is_empty())
                    .then(|| view! { <div class="warn-box">{n.into_iter().map(|t| view! { <span>{t}</span> }).collect_view()}</div> })
            }}
            <div class="grid2">
                <div class="field">
                    "Modo"
                    <div class="seg">
                        {[("modulado", "Modulado"), ("normal", "Normal")]
                            .into_iter()
                            .map(|(k, l)| {
                                view! {
                                    <button
                                        type="button"
                                        aria-pressed=move || f.with(|p| (p.modo == k).to_string())
                                        on:click=move |_| f.update(|p| p.modo = k.into())
                                    >
                                        {l}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
                <Campo etiqueta="Resultado">
                    <select on:change=move |ev| f.update(|p| p.resultado = event_target_value(&ev))>
                        <Opciones
                            lista=vec![("victoria".into(), "Victoria".into()), ("derrota".into(), "Derrota".into())]
                            actual=resultado
                        />
                    </select>
                </Campo>
            </div>
            <div class="field">
                "Estasis"
                <div style="display:flex;align-items:center;gap:12px">
                    <input
                        type="range"
                        min="1"
                        max="10"
                        prop:value=move || f.with(|p| p.estasis.unwrap_or(1).to_string())
                        on:input=move |ev| f.update(|p| p.estasis = event_target_value(&ev).parse().ok())
                        style="flex:1;accent-color:var(--wakfu)"
                    />
                    {move || view! { <InsigniaEstasis s=f.with(|p| p.estasis) /> }}
                </div>
                {move || {
                    f.with(|p| {
                        let s = p.estasis?;
                        let e = estasis(s)?;
                        let bono = if p.modo == "modulado" { e.modulado } else { e.normal };
                        let botin = if s >= 3 {
                            " · desbloquea legendarios, épicos y reliquias"
                        } else {
                            " · solo comunes, raros y míticos"
                        };
                        Some(
                            view! {
                                <span class="muted" style="font-weight:600">
                                    {format!("{} · experiencia y botín ×{}{botin}", e.tramo, num_js(f64::from(bono) / 100.0))}
                                </span>
                            },
                        )
                    })
                }}
            </div>
            <div class="grid2">
                <Campo etiqueta="Estelas activadas">
                    <select on:change=move |ev| f.update(|p| p.estelas = event_target_value(&ev).parse().unwrap_or(0))>
                        <Opciones
                            lista=(0..=4).map(|n| (n.to_string(), if n == 0 { "Ninguna".into() } else { n.to_string() })).collect()
                            actual=estelas
                        />
                    </select>
                </Campo>
            </div>
            <Campo etiqueta="Notas">
                <textarea
                    prop:value=move || f.with(|p| p.notas.clone())
                    on:input=move |ev| f.update(|p| p.notas = event_target_value(&ev))
                    placeholder="Qué falló, qué funcionó, botín…"
                ></textarea>
            </Campo>
        </Modal>
    }
}
