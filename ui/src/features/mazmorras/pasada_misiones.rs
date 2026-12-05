//! «¿Para qué misión contó?» del formulario de pasada: las misiones marcadas y, para las que se
//! cuentan por personaje, la franja o las lágrimas y para quién cuenta.

use leptos::prelude::*;
use wakfu_modelo::almacen::{MisionPasada, Pasada, TipoMision, FRANJAS_MODULOX};

use super::comun::{clave_mision, etiqueta_mision, por_personaje, TIPOS_MISION};
use crate::app::datos::datos;
use crate::comun::{ico, por_orden, Emblem, Icon, Opciones};

#[component]
pub fn SelectorMisiones(f: RwSignal<Pasada>, franja_maz: Memo<Option<usize>>) -> impl IntoView {
    let d = datos();
    let opciones = move || {
        let mut propias = d.misiones.get();
        propias.sort_by(por_orden);
        let mut l: Vec<(String, String, MisionPasada)> = TIPOS_MISION
            .iter()
            .map(|(t, nombre)| {
                let m = MisionPasada { tipo: *t, ..Default::default() };
                (clave_mision(&m), nombre.to_string(), m)
            })
            .collect();
        l.extend(propias.into_iter().map(|q| {
            let m = MisionPasada { tipo: TipoMision::Propia, mision_id: Some(q.id.clone()), ..Default::default() };
            (clave_mision(&m), q.nombre, m)
        }));
        l.into_iter()
            .map(|(clave, nombre, nueva)| {
                let (k1, k2, k3) = (clave.clone(), clave.clone(), clave);
                let marcada = move || f.with(|p| p.misiones.iter().any(|m| clave_mision(m) == k1));
                view! {
                    <button
                        type="button"
                        class="chip-btn"
                        aria-pressed=move || f.with(|p| p.misiones.iter().any(|m| clave_mision(m) == k2)).to_string()
                        on:click=move |_| {
                            f.update(|p| {
                                if p.misiones.iter().any(|m| clave_mision(m) == k3) {
                                    p.misiones.retain(|m| clave_mision(m) != k3);
                                } else {
                                    p.misiones.push(nueva.clone());
                                }
                            })
                        }
                    >
                        {move || marcada().then(|| view! { <Icon d=ico::CHECK size=12 w=3.0 /> })}
                        {nombre}
                    </button>
                }
            })
            .collect_view()
    };

    view! {
        <div class="field">
            "¿Para qué misión contó?"
            <span class="muted" style="font-weight:600">
                "Marca solo las que quieras contar. Sin ninguna, la pasada queda solo en el registro."
            </span>
            <div class="team-row">{opciones}</div>
            <For
                each=move || f.with(|p| p.misiones.iter().filter(|m| por_personaje(m.tipo)).map(clave_mision).collect::<Vec<_>>())
                key=|k| k.clone()
                children=move |k| view! { <CajaMision f=f clave=k franja_maz=franja_maz /> }
            />
        </div>
    }
}

/// Recuadro de una misión que se cuenta por personaje.
#[component]
fn CajaMision(f: RwSignal<Pasada>, clave: String, franja_maz: Memo<Option<usize>>) -> impl IntoView {
    let d = datos();
    let clave = StoredValue::new(clave);
    let mision = move || f.with(|p| p.misiones.iter().find(|m| clave_mision(m) == clave.get_value()).cloned());
    let cambiar = move |cambio: &dyn Fn(&mut MisionPasada)| {
        f.update(|p| {
            if let Some(m) = p.misiones.iter_mut().find(|m| clave_mision(m) == clave.get_value()) {
                cambio(m);
            }
        })
    };
    let tipo = mision().map(|m| m.tipo).unwrap_or_default();

    let control = match tipo {
        TipoMision::Modulox => {
            let actual = Signal::derive(move || mision().and_then(|m| m.franja).map(|f| f.to_string()).unwrap_or("auto".into()));
            let franjas: Vec<(String, String)> =
                FRANJAS_MODULOX.iter().enumerate().map(|(i, (a, b))| (i.to_string(), format!("Franja {a}–{b}"))).collect();
            Some(
                view! {
                    <select
                        class="status-select"
                        aria-label="Franja de la caza Modulox"
                        on:change=move |ev| {
                            let v = event_target_value(&ev);
                            cambiar(&|m| m.franja = v.parse().ok());
                        }
                    >
                        <option value="auto" prop:selected=move || actual.with(|a| a == "auto")>
                            {move || match franja_maz.get().and_then(|i| FRANJAS_MODULOX.get(i)) {
                                Some((a, b)) => format!("Según la mazmorra ({a}–{b})"),
                                None => "Según la mazmorra".into(),
                            }}
                        </option>
                        <Opciones lista=franjas actual=actual />
                    </select>
                }
                    .into_any(),
            )
        }
        TipoMision::Lagrimas => Some(
            view! {
                <label class="inline-num">
                    "Lágrimas por personaje"
                    <input
                        class="inline-input"
                        type="number"
                        min="0"
                        placeholder="0"
                        prop:value=move || mision().and_then(|m| m.lagrimas).map(|n| n.to_string()).unwrap_or_default()
                        on:input=move |ev| {
                            let v = event_target_value(&ev);
                            cambiar(&|m| m.lagrimas = v.trim().parse().ok());
                        }
                    />
                </label>
            }
            .into_any(),
        ),
        _ => None,
    };

    let titulo = move || {
        let m = mision().map(|m| MisionPasada { lagrimas: None, ..m }).unwrap_or_default();
        d.misiones.with(|q| etiqueta_mision(&m, q))
    };

    let para_quien = move || {
        let (todos, de) = f.with(|p| {
            let m = p.misiones.iter().find(|m| clave_mision(m) == clave.get_value());
            let de: Vec<String> = match m.and_then(|m| m.personajes.clone()) {
                Some(l) => l.into_iter().filter(|c| p.personajes.contains(c)).collect(),
                None => p.personajes.clone(),
            };
            (p.personajes.clone(), de)
        });
        if todos.is_empty() {
            return view! { <span class="muted">"Elige arriba quiénes la hicieron."</span> }.into_any();
        }
        let botones = d.personajes.with(|l| {
            todos
                .iter()
                .filter_map(|cid| l.iter().find(|c| &c.id == cid))
                .map(|c| {
                    let cid = c.id.clone();
                    let marcado = de.contains(&cid);
                    let de = de.clone();
                    view! {
                        <button
                            type="button"
                            class="chip-btn"
                            aria-pressed=marcado.to_string()
                            on:click=move |_| {
                                let mut nuevo = de.clone();
                                if let Some(i) = nuevo.iter().position(|x| *x == cid) {
                                    nuevo.remove(i);
                                } else {
                                    nuevo.push(cid.clone());
                                }
                                cambiar(&|m| m.personajes = Some(nuevo.clone()));
                            }
                        >
                            <Emblem cls=c.clase.clone() size=18 round=true />
                            {c.nombre.clone()}
                        </button>
                    }
                })
                .collect_view()
        });
        view! {
            <div class="team-row">
                <span class="muted" style="font-weight:700">
                    "Cuenta para"
                </span>
                {botones}
            </div>
        }
        .into_any()
    };

    view! {
        <div class="mission-box">
            <div class="mission-head">
                <b>{titulo}</b>
                {control}
            </div>
            {para_quien}
        </div>
    }
}
