//! Las 15 ranuras del personaje y, debajo, la pieza elegida: efectos, elementos de los «en N
//! elementos», engarces con sus runas y si ya la tienes.

use leptos::prelude::*;
use wakfu_modelo::builds::{Engarce, Pieza};
use wakfu_modelo::catalogo::{Objeto, ELEMENTOS, RANURAS};

use super::Borrador;
use crate::comun::{capitalizar, color_elemento, ico, rareza, Icon};
use crate::features::builds::catalogo::{cat, css_color, nombre_color, nombre_ranura, texto_efecto};
use crate::features::builds::tarjeta::ImagenObjeto;

/// Posición de la pieza de una ranura.
pub fn indice(piezas: &[Pieza], ranura: &str) -> Option<usize> {
    piezas.iter().position(|p| p.ranura == ranura)
}

/// ¿El arma principal es de dos manos? (entonces la segunda mano queda ocupada)
fn arma_dos_manos(b: &wakfu_modelo::builds::Build) -> Option<String> {
    let c = cat();
    let p = b.piezas.iter().find(|p| p.ranura == "FIRST_WEAPON")?;
    let o = p.id.and_then(|id| c.objeto(id))?;
    c.dos_manos(o.tipo).then(|| p.nombre.clone())
}

/// Pieza a partir de un objeto del catálogo.
pub fn pieza_de(o: &Objeto, ranura: &str) -> Pieza {
    Pieza {
        ranura: ranura.to_string(),
        ranura_nombre: nombre_ranura(ranura),
        nombre: o.nombre.clone(),
        nivel: Some(o.nivel),
        rareza: o.rareza.clone(),
        efectos: o.efectos.iter().map(crate::features::builds::catalogo::texto_pieza).chain(o.textos.iter().cloned()).collect(),
        id: Some(o.id),
        gfx: o.gfx,
        ..Default::default()
    }
}

#[component]
pub fn Piezas() -> impl IntoView {
    let br = expect_context::<Borrador>();
    let b = br.b;
    let c = cat();

    let rejilla = move || {
        let build = b.get();
        let ocupada = arma_dos_manos(&build);
        let sel = br.ranura.get();
        RANURAS
            .iter()
            .map(|(clave, nombre, _)| {
                let clave = clave.to_string();
                let p = build.piezas.iter().find(|p| p.ranura == clave).cloned();
                let marcada = sel.as_deref() == Some(clave.as_str());
                let bloqueada = clave == "SECOND_WEAPON" && ocupada.is_some();
                let k2 = clave.clone();
                let al_tocar = move |_| {
                    if bloqueada {
                        return;
                    }
                    let tiene = b.with_untracked(|x| indice(&x.piezas, &k2).is_some());
                    if tiene {
                        br.ranura.update(|r| *r = if r.as_deref() == Some(k2.as_str()) { None } else { Some(k2.clone()) });
                    } else if c.hay() {
                        br.ranura.set(Some(k2.clone()));
                        br.buscando.set(Some(k2.clone()));
                    } else {
                        br.ranura.set(Some(k2.clone()));
                    }
                };
                let clase = format!("eq-slot{}{}{}", if p.is_some() { " full" } else { "" }, if marcada { " sel" } else { "" }, if bloqueada { " locked" } else { "" });
                match p {
                    Some(p) => {
                        let (_, cr) = rareza(&p.rareza);
                        view! {
                            <button class=clase style=format!("--r:{cr}") aria-pressed=marcada.to_string() on:click=al_tocar title=p.nombre.clone()>
                                <span class="eq-img">
                                    <ImagenObjeto gfx=p.gfx size=40 />
                                </span>
                                <span class="eq-txt">
                                    <small>{nombre.to_string()}</small>
                                    <b>{p.nombre.clone()}</b>
                                    <small style="color:var(--r)">{p.nivel.map(|n| format!("Nv. {n}")).unwrap_or_default()}</small>
                                </span>
                                {p.tengo.then(|| view! { <span class="item-ok"><Icon d=ico::CHECK size=11 w=3.0 /></span> })}
                            </button>
                        }
                        .into_any()
                    }
                    None => view! {
                        <button class=clase aria-pressed=marcada.to_string() on:click=al_tocar>
                            <span class="eq-img eq-vacio">
                                <Icon d=if bloqueada { ico::X } else { ico::PLUS } size=18 />
                            </span>
                            <span class="eq-txt">
                                <small>{nombre.to_string()}</small>
                                <b class="muted">{if bloqueada { "Arma a dos manos" } else { "Vacía" }}</b>
                            </span>
                        </button>
                    }
                    .into_any(),
                }
            })
            .collect_view()
    };

    let detalle = move || {
        let r = br.ranura.get()?;
        let i = b.with(|x| indice(&x.piezas, &r));
        let Some(i) = i else {
            // ranura vacía sin catálogo
            return (!c.hay()).then(|| {
                view! {
                    <div class="eq-detail">
                        <p class="muted" style="margin:0">
                            {format!("{}: vacía. Sin el catálogo no se pueden elegir piezas.", nombre_ranura(&r))}
                        </p>
                    </div>
                }
                .into_any()
            });
        };
        Some(view! { <DetallePieza ranura=r indice=i /> }.into_any())
    };

    view! {
        <section class="card">
            <div class="card-head">
                <div>
                    <h3>"Equipo"</h3>
                    <span class="muted">"Toca una ranura vacía para elegir una pieza del catálogo, o una llena para ver sus engarces."</span>
                </div>
            </div>
            <div class="eq-grid">{rejilla}</div>
            {detalle}
        </section>
    }
}

/// La pieza de una ranura con todo lo que se puede tocar.
#[component]
fn DetallePieza(ranura: String, indice: usize) -> impl IntoView {
    let br = expect_context::<Borrador>();
    let b = br.b;
    let c = cat();
    let ranura = StoredValue::new(ranura);
    let pieza = Memo::new(move |_| b.with(|x| x.piezas.get(indice).cloned()));
    let objeto = Memo::new(move |_| pieza.with(|p| p.as_ref().and_then(|p| p.id)).and_then(|id| c.objeto(id)));
    let cambiar = move |f: Box<dyn FnOnce(&mut Pieza)>| {
        b.update(|x| {
            if let Some(p) = x.piezas.get_mut(indice) {
                f(p)
            }
        })
    };

    let elementos = move || {
        let o = objeto.get();
        // cuántos elementos pide (el máximo de sus efectos «en N elementos»)
        let n = o
            .as_ref()
            .map(|o| o.efectos.iter().filter(|e| e.stat == "dom_elem_aleatorio" || e.stat == "res_elem_aleatorio").filter_map(|e| e.elementos).max().unwrap_or(0))
            .unwrap_or_else(|| {
                pieza.with(|p| {
                    p.as_ref()
                        .map(|p| {
                            p.efectos
                                .iter()
                                .filter_map(|t| t.split(" en ").nth(1).and_then(|r| r.split_whitespace().next()).and_then(|n| n.parse::<u32>().ok()))
                                .max()
                                .unwrap_or(0)
                        })
                        .unwrap_or(0)
                })
            });
        (n > 0).then(|| {
            let elegidos = pieza.with(|p| p.as_ref().map(|p| p.elementos.clone()).unwrap_or_default());
            let usados = br.totales.with(|t| {
                t.as_ref().and_then(|t| t.elementos.iter().find(|(r, _)| *r == ranura.get_value()).map(|(_, l)| l.clone())).unwrap_or_default()
            });
            let chips = ELEMENTOS
                .iter()
                .map(|e| {
                    let on = elegidos.iter().any(|x| x == e);
                    let auto = !on && usados.iter().any(|x| x == e);
                    let el = e.to_string();
                    view! {
                        <button
                            type="button"
                            class=if on { "chip-btn on" } else if auto { "chip-btn auto" } else { "chip-btn" }
                            style=format!("--e:{}", color_elemento(e))
                            aria-pressed=on.to_string()
                            title=if auto { "Lo usa el cálculo porque faltan por elegir" } else { "" }
                            on:click=move |_| {
                                let el = el.clone();
                                cambiar(Box::new(move |p| {
                                    if let Some(k) = p.elementos.iter().position(|x| *x == el) {
                                        p.elementos.remove(k);
                                    } else {
                                        p.elementos.push(el);
                                        while p.elementos.len() > n as usize {
                                            p.elementos.remove(0);
                                        }
                                    }
                                }))
                            }
                        >
                            {capitalizar(e)}
                        </button>
                    }
                })
                .collect_view();
            view! {
                <div class="field">
                    {format!("Elementos de «en {n} elementos» ({} de {n} elegidos)", elegidos.len().min(n as usize))}
                    <div style="display:flex;gap:6px;flex-wrap:wrap">{chips}</div>
                </div>
            }
        })
    };

    let engarces = move || {
        let o = objeto.get()?;
        let max = o.engarces_max as usize;
        if max == 0 {
            return Some(view! { <p class="muted" style="margin:0">"Esta pieza no admite engarces."</p> }.into_any());
        }
        let p = pieza.get()?;
        let nivel_max = c.nivel_max_runa(p.nivel);
        let runas = c.runas.get();
        let filas = p
            .engarces
            .iter()
            .enumerate()
            .map(|(k, e)| {
                let color = e.color.clone();
                let runa_actual = e.runa;
                let nivel = if e.nivel == 0 { nivel_max } else { e.nivel.min(nivel_max) };
                let doble = runa_actual.and_then(|id| runas.iter().find(|r| r.id == id)).is_some_and(|r| r.doble.iter().any(|x| *x == ranura.get_value()));
                let valor = runa_actual.and_then(|id| runas.iter().find(|r| r.id == id)).and_then(|r| r.valores.get(nivel as usize - 1).copied()).map(|v| v * if doble { 2 } else { 1 });
                let opciones_runa = runas
                    .iter()
                    .filter(|r| color == "B" || r.color == color)
                    .map(|r| {
                        let sel = Some(r.id) == runa_actual;
                        view! {
                            <option value=r.id.to_string() selected=sel>
                                {format!("{}{}", r.nombre, if r.doble.iter().any(|x| *x == ranura.get_value()) { " (×2 aquí)" } else { "" })}
                            </option>
                        }
                    })
                    .collect_view();
                let colores = ["R", "V", "A", "B"]
                    .into_iter()
                    .map(|cc| {
                        view! {
                            <option value=cc selected=cc == color>
                                {nombre_color(cc)}
                            </option>
                        }
                    })
                    .collect_view();
                view! {
                    <div class="socket">
                        <span class="socket-gem" style=format!("background:{}", css_color(&color))></span>
                        <select
                            class="mini-select"
                            aria-label="Color del engarce"
                            on:change=move |ev| {
                                let v = event_target_value(&ev);
                                cambiar(Box::new(move |p| {
                                    if let Some(e) = p.engarces.get_mut(k) {
                                        e.color = v;
                                        e.runa = None;
                                    }
                                }))
                            }
                        >
                            {colores}
                        </select>
                        <select
                            class="mini-select"
                            style="flex:1;min-width:150px"
                            aria-label="Runa"
                            on:change=move |ev| {
                                let v = event_target_value(&ev).parse::<u32>().ok();
                                cambiar(Box::new(move |p| {
                                    if let Some(e) = p.engarces.get_mut(k) {
                                        e.runa = v;
                                    }
                                }))
                            }
                        >
                            <option value="" selected=runa_actual.is_none()>
                                "Sin runa"
                            </option>
                            {opciones_runa}
                        </select>
                        <select
                            class="mini-select"
                            aria-label="Nivel de la runa"
                            on:change=move |ev| {
                                let v = event_target_value(&ev).parse::<u32>().unwrap_or(0);
                                cambiar(Box::new(move |p| {
                                    if let Some(e) = p.engarces.get_mut(k) {
                                        e.nivel = v;
                                    }
                                }))
                            }
                        >
                            {(1..=nivel_max)
                                .rev()
                                .map(|n| {
                                    view! {
                                        <option value=n.to_string() selected=n == nivel>
                                            {format!("Nv. {n}")}
                                        </option>
                                    }
                                })
                                .collect_view()}
                        </select>
                        <span class="num socket-val">{valor.map(|v| format!("+{v}")).unwrap_or_default()}</span>
                        <button
                            type="button"
                            class="icon-btn"
                            aria-label="Quitar engarce"
                            on:click=move |_| {
                                cambiar(Box::new(move |p| {
                                    if k < p.engarces.len() {
                                        p.engarces.remove(k);
                                    }
                                }))
                            }
                        >
                            <Icon d=ico::X />
                        </button>
                    </div>
                }
            })
            .collect_view();
        let n = p.engarces.len();
        Some(
            view! {
                <div class="field">
                    {format!("Engarces ({n} de {max}) · runas hasta nivel {nivel_max}")}
                    {filas}
                    {(n < max)
                        .then(|| {
                            view! {
                                <button
                                    type="button"
                                    class="btn sm"
                                    style="align-self:flex-start"
                                    on:click=move |_| {
                                        cambiar(Box::new(move |p| p.engarces.push(Engarce { color: "R".into(), runa: None, nivel: 0 })))
                                    }
                                >
                                    <Icon d=ico::PLUS />
                                    "Añadir engarce"
                                </button>
                            }
                        })}
                </div>
            }
            .into_any(),
        )
    };

    move || {
        let p = pieza.get()?;
        let (nr, cr) = rareza(&p.rareza);
        let efectos = match objeto.get() {
            Some(o) => o.efectos.iter().map(texto_efecto).chain(o.textos.iter().cloned()).collect::<Vec<_>>(),
            None => p.efectos.clone(),
        };
        let t = p.tengo;
        let sin_cat = p.id.is_none() || (c.hay() && objeto.get().is_none());
        Some(view! {
            <div class="eq-detail" style=format!("--r:{cr}")>
                <div style="display:flex;gap:12px;align-items:center;flex-wrap:wrap">
                    <ImagenObjeto gfx=p.gfx size=48 />
                    <div style="flex:1;min-width:0">
                        <b style="font-size:16px">{p.nombre.clone()}</b>
                        <div class="muted" style="font-size:12.5px">
                            <span style="color:var(--r);font-weight:700">{nr}</span>
                            {format!(" · {}{}", nombre_ranura(&p.ranura), p.nivel.map(|n| format!(" · Nv. {n}")).unwrap_or_default())}
                        </div>
                    </div>
                    <label class="check">
                        <input type="checkbox" prop:checked=t on:change=move |ev| { let v = event_target_checked(&ev); cambiar(Box::new(move |p| p.tengo = v)) } />
                        "Ya la tengo"
                    </label>
                    {c.hay()
                        .then(|| {
                            view! {
                                <button type="button" class="btn sm" on:click=move |_| br.buscando.set(Some(ranura.get_value()))>
                                    "Cambiar"
                                </button>
                            }
                        })}
                    <button
                        type="button"
                        class="btn sm danger"
                        on:click=move |_| {
                            b.update(|x| {
                                if indice < x.piezas.len() {
                                    x.piezas.remove(indice);
                                }
                            });
                            br.ranura.set(None);
                        }
                    >
                        "Quitar"
                    </button>
                </div>
                {sin_cat.then(|| view! { <span class="muted" style="font-size:12px">"No está en el catálogo (o aún no se ha leído): se usan los efectos en texto."</span> })}
                <ul class="fx-list">{efectos.into_iter().map(|e| view! { <li>{e}</li> }).collect_view()}</ul>
                {elementos}
                {engarces}
            </div>
        })
    }
}
