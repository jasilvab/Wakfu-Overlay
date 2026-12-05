//! Pantalla «Combates»: los combates que se leen de wakfu.log en esta sesión (viven en memoria) y los
//! que guardaste. Se elige uno a la izquierda y a la derecha sale el medidor completo; tocar un nombre
//! enseña sus hechizos y su daño por turno. Un combate de la sesión se puede guardar para siempre.

mod medidor;

use std::cell::OnceCell;
use std::collections::BTreeMap;

use leptos::prelude::*;
use wakfu_modelo::almacen::{CombateGuardado, FilaMedidor, HechizoMedidor, PestanasCombate};
use wakfu_modelo::combate::{FightView, Row, View, ViewReq};

use crate::api;
use crate::app::datos::datos;
use crate::app::demo;
use crate::comun::{avisar, fmt, hoy, lanzar, BotonBorrar, Cabecera, Emblem, Vacio};
use medidor::Medidor;

/// Cuántos combates de la sesión se piden como mucho (los más nuevos).
const MAX_SESION: usize = 40;

thread_local! {
    static VERSION: OnceCell<ArcRwSignal<u64>> = const { OnceCell::new() };
}

/// Versión de los combates: cambia con el evento `cambio` del back (una sola escucha por página).
fn version() -> ArcRwSignal<u64> {
    VERSION.with(|c| {
        c.get_or_init(|| {
            let s = ArcRwSignal::new(0);
            let s2 = s.clone();
            if api::hay_back() && !demo::activo() {
                api::combate::al_cambiar(move |v| s2.set(v));
            }
            s
        })
        .clone()
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pestana {
    Sesion,
    Guardados,
}

/// Lo elegido en la lista.
#[derive(Clone, PartialEq)]
enum Eleccion {
    Sesion(u64),
    Guardado(String),
}

/// "1:35" a partir de segundos.
fn duracion(seg: i64) -> String {
    let s = seg.max(0);
    format!("{}:{:02}", s / 60, s % 60)
}

/// "HH:MM" de ahora.
fn hora_actual() -> String {
    let d = js_sys::Date::new_0();
    format!("{:02}:{:02}", d.get_hours(), d.get_minutes())
}

fn fila(r: &Row) -> FilaMedidor {
    FilaMedidor {
        nombre: r.actor.clone(),
        clase: r.class.clone().unwrap_or_default(),
        valor: r.total,
        turnos: r.turns,
        hechizos: r.sources.iter().map(|(n, v)| HechizoMedidor(n.clone(), *v, String::new(), 0, 0)).collect(),
    }
}

/// Un combate de la sesión con el formato de los guardados (así se dibujan igual).
fn como_guardado(f: &FightView) -> CombateGuardado {
    let tab = |i: usize| f.tabs.get(i).map(|t| t.iter().map(fila).collect()).unwrap_or_default();
    let mut foes: Vec<&str> = f.foes.iter().map(|x| x.name.as_str()).collect();
    foes.dedup();
    CombateGuardado {
        id: String::new(),
        combate_id: f.fight_id.clone().unwrap_or_else(|| f.id.to_string()),
        numero: f.n as u32,
        fecha: hoy(),
        hora: String::new(),
        duracion: duracion(f.elapsed),
        enemigos: foes.join(", "),
        grupo: f.allies.join(", "),
        pestanas: PestanasCombate { dano: tab(0), curas: tab(1), armadura: tab(2), tanqueo: tab(3) },
    }
}

fn total_dano(c: &CombateGuardado) -> i64 {
    c.pestanas.dano.iter().map(|r| r.valor).sum()
}

#[component]
pub fn Vista() -> impl IntoView {
    let d = datos();
    let pestana = RwSignal::new(Pestana::Sesion);
    let eleccion = RwSignal::new(None::<Eleccion>);
    // combates de la sesión por id (los terminados no cambian)
    let sesion = RwSignal::new(BTreeMap::<u64, FightView>::new());
    let terminado_vivo = RwSignal::new((true, 0u64));
    let lectura = RwSignal::new(String::new());
    let cargando = RwSignal::new(true);

    // pide la vista y los combates que falten o sigan vivos
    let refrescar = move || {
        leptos::task::spawn_local(async move {
            let pedir = |combate: Option<u64>| async move {
                if demo::activo() {
                    return Ok::<View, String>(demo::vista());
                }
                api::combate::vista(&ViewReq { equipo: None, combate, actual: None, solo_aliados: true }).await
            };
            let v = match pedir(None).await {
                Ok(v) => v,
                Err(e) => {
                    let _ = lectura.try_set(e);
                    let _ = cargando.try_set(false);
                    return;
                }
            };
            let _ = lectura.try_set(v.reading.clone());
            if let Some(f) = v.fight.clone() {
                let _ = terminado_vivo.try_set((f.ended, f.id));
                let _ = sesion.try_update(|s| {
                    s.insert(f.id, f);
                });
            }
            let faltan: Vec<u64> = v
                .ids
                .iter()
                .rev()
                .take(MAX_SESION)
                .copied()
                .filter(|id| sesion.try_with_untracked(|s| s.get(id).map(|f| !f.ended).unwrap_or(true)).unwrap_or(false) && Some(*id) != v.fight.as_ref().map(|f| f.id))
                .collect();
            for id in faltan {
                if let Ok(Some(f)) = pedir(Some(id)).await.map(|x| x.fight) {
                    let _ = sesion.try_update(|s| {
                        s.insert(f.id, f);
                    });
                }
            }
            // quita lo que ya no está en el historial
            let vivos: Vec<u64> = v.ids.iter().rev().take(MAX_SESION).copied().collect();
            let _ = sesion.try_update(|s| s.retain(|id, _| vivos.contains(id) || demo::activo()));
            let _ = cargando.try_set(false);
        });
    };
    let v = version();
    Effect::new(move |_| {
        v.track();
        refrescar();
    });

    let lista_sesion = Memo::new(move |_| sesion.with(|s| s.values().rev().map(|f| (f.id, f.ended, como_guardado(f))).collect::<Vec<_>>()));
    let lista_guardados = Memo::new(move |_| {
        let mut l = d.combates.get();
        l.sort_by(|a, b| b.fecha.cmp(&a.fecha).then(b.hora.cmp(&a.hora)).then(b.numero.cmp(&a.numero)));
        l
    });

    // lo que se ve a la derecha
    let actual = Memo::new(move |_| -> Option<(Eleccion, CombateGuardado, bool)> {
        match pestana.get() {
            Pestana::Sesion => {
                let l = lista_sesion.get();
                let elegido = match eleccion.get() {
                    Some(Eleccion::Sesion(id)) => l.iter().find(|x| x.0 == id).cloned(),
                    _ => None,
                };
                elegido.or_else(|| l.first().cloned()).map(|(id, terminado, c)| (Eleccion::Sesion(id), c, !terminado))
            }
            Pestana::Guardados => {
                let l = lista_guardados.get();
                let elegido = match eleccion.get() {
                    Some(Eleccion::Guardado(id)) => l.iter().find(|x| x.id == id).cloned(),
                    _ => None,
                };
                elegido.or_else(|| l.first().cloned()).map(|c| (Eleccion::Guardado(c.id.clone()), c, false))
            }
        }
    });

    let guardar = move |c: CombateGuardado| {
        let ya = d.combates.with_untracked(|l| l.iter().any(|x| x.combate_id == c.combate_id && x.fecha == c.fecha));
        if ya {
            avisar("Ese combate ya está guardado.");
            return;
        }
        let doc = CombateGuardado { hora: hora_actual(), ..c };
        lanzar(async move {
            d.guardar(doc).await?;
            avisar("Combate guardado. Lo tienes en «Guardados».");
            Ok(())
        });
    };
    let borrar = move |id: String| {
        lanzar(async move {
            d.borrar::<CombateGuardado>(&id).await?;
            eleccion.set(None);
            Ok(())
        });
    };

    let elemento = move |sel: Eleccion, c: CombateGuardado, vivo: bool| {
        let top = c.pestanas.dano.first().cloned();
        let total = total_dano(&c);
        let marcado = actual.with(|a| a.as_ref().map(|x| x.0 == sel).unwrap_or(false));
        let titulo = if c.enemigos.is_empty() { format!("Combate {}", c.numero) } else { c.enemigos.clone() };
        let mut sub: Vec<String> = Vec::new();
        if vivo {
            sub.push("en curso".into());
        } else if !c.fecha.is_empty() && matches!(sel, Eleccion::Guardado(_)) {
            sub.push(c.fecha.clone());
        }
        if !c.hora.is_empty() {
            sub.push(c.hora.clone());
        }
        if !c.duracion.is_empty() {
            sub.push(c.duracion.clone());
        }
        if !c.grupo.is_empty() {
            sub.push(c.grupo.clone());
        }
        view! {
            <button class="fight-item" aria-pressed=marcado.to_string() on:click=move |_| eleccion.set(Some(sel.clone()))>
                <span class="diamond-num">
                    <span>{c.numero}</span>
                </span>
                <span style="min-width:0">
                    <b>{titulo}</b>
                    <small>{sub.join(" · ")}</small>
                </span>
                <span style="text-align:right">
                    <b class="num">{fmt(total)}</b>
                    <small style="display:inline-flex;align-items:center;gap:5px">
                        {top.map(|t| {
                            view! {
                                <Emblem cls=t.clase.clone() size=16 round=true />
                                {t.nombre.clone()}
                            }
                        })}
                    </small>
                </span>
            </button>
        }
    };

    let cuerpo = move || {
        let p = pestana.get();
        let vacia = match p {
            Pestana::Sesion => lista_sesion.with(Vec::is_empty),
            Pestana::Guardados => lista_guardados.with(Vec::is_empty),
        };
        if vacia {
            return match p {
                Pestana::Sesion if cargando.get() => view! { <p class="muted">"Leyendo los combates…"</p> }.into_any(),
                Pestana::Sesion => view! {
                    <Vacio
                        titulo="Todavía no hay combates"
                        texto="Cuando el programa lea un combate de wakfu.log aparecerá aquí con su daño, curas, armadura y tanqueo."
                    />
                }
                .into_any(),
                Pestana::Guardados => view! {
                    <Vacio
                        titulo="No has guardado combates"
                        texto="Los combates de la sesión se borran al cerrar el programa. Abre uno y pulsa «Guardar» para tenerlo siempre."
                    />
                }
                .into_any(),
            };
        }
        let items = match p {
            Pestana::Sesion => lista_sesion.get().into_iter().map(|(id, terminado, c)| elemento(Eleccion::Sesion(id), c, !terminado)).collect_view().into_any(),
            Pestana::Guardados => lista_guardados.get().into_iter().map(|c| elemento(Eleccion::Guardado(c.id.clone()), c, false)).collect_view().into_any(),
        };
        let medidor = move || {
            actual.get().map(|(sel, c, vivo)| {
                let acciones = match sel.clone() {
                    Eleccion::Sesion(_) => {
                        let cg = c.clone();
                        view! {
                            <button class="btn sm" disabled=vivo title=if vivo { "Espera a que termine el combate" } else { "" } on:click=move |_| guardar(cg.clone())>
                                "Guardar"
                            </button>
                        }
                        .into_any()
                    }
                    Eleccion::Guardado(id) => view! { <BotonBorrar al_confirmar=move |_| borrar(id.clone()) /> }.into_any(),
                };
                view! {
                    <div style="display:flex;flex-direction:column;gap:10px;min-width:0">
                        <Medidor combate=c vivo=vivo />
                        <div style="display:flex;gap:8px;justify-content:flex-end">{acciones}</div>
                    </div>
                }
            })
        };
        view! {
            <div class="fight-layout">
                <div class="fight-list">{items}</div>
                {medidor}
            </div>
        }
        .into_any()
    };

    let pestanas = [(Pestana::Sesion, "Esta sesión"), (Pestana::Guardados, "Guardados")]
        .into_iter()
        .map(|(k, l)| {
            view! {
                <button
                    role="tab"
                    aria-pressed=move || (pestana.get() == k).to_string()
                    on:click=move |_| {
                        pestana.set(k);
                        eleccion.set(None);
                    }
                >
                    {l}
                    <span class="muted num" style="margin-left:6px">
                        {move || match k {
                            Pestana::Sesion => lista_sesion.with(Vec::len),
                            Pestana::Guardados => lista_guardados.with(Vec::len),
                        }}
                    </span>
                </button>
            }
        })
        .collect_view();

    view! {
        <Cabecera
            kicker="Historial"
            titulo="Combates"
            sub="Lo que se leyó de wakfu.log. Elige un combate para ver el medidor completo; toca un nombre para ver sus hechizos y su daño por turno."
        />
        <div style="display:flex;gap:12px;align-items:center;flex-wrap:wrap">
            <div class="seg" role="tablist">
                {pestanas}
            </div>
            <span class="muted" style="font-size:12.5px">
                {move || {
                    let (terminado, _) = terminado_vivo.get();
                    let l = lectura.get();
                    if l.is_empty() {
                        String::new()
                    } else if !terminado {
                        format!("{l} · hay un combate en curso")
                    } else {
                        l
                    }
                }}
            </span>
        </div>
        {cuerpo}
    }
}
