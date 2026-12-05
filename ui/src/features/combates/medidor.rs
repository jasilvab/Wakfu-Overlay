//! El medidor de un combate: pestañas Daño, Curas, Armadura y Tanqueo; una barra por personaje y, al
//! tocarla, sus hechizos y su valor por turno.

use std::collections::HashSet;

use leptos::prelude::*;
use wakfu_modelo::almacen::{CombateGuardado, FilaMedidor};

use crate::comun::{color_clase, color_elemento, fijo1, fmt, ico, Emblem, Icon};

const PESTANAS: [(&str, &str, &str); 4] =
    [("dano", "Daño", ico::SWORD), ("curas", "Curas", ico::HEART), ("armadura", "Armadura", ico::SHIELD), ("tanqueo", "Tanqueo", ico::TOWER)];

fn filas<'a>(c: &'a CombateGuardado, tab: &str) -> &'a [FilaMedidor] {
    match tab {
        "curas" => &c.pestanas.curas,
        "armadura" => &c.pestanas.armadura,
        "tanqueo" => &c.pestanas.tanqueo,
        _ => &c.pestanas.dano,
    }
}

#[component]
pub fn Medidor(combate: CombateGuardado, #[prop(optional)] vivo: bool) -> impl IntoView {
    let tab = RwSignal::new("dano");
    let abiertos = RwSignal::new(HashSet::<String>::new());
    let c = StoredValue::new(combate);

    let cabeza = c.with_value(|c| {
        let mut sub = format!("Combate {}", c.numero);
        if !c.enemigos.is_empty() {
            sub.push_str(&format!(" · {}", c.enemigos));
        }
        let tiempo = [c.hora.clone(), c.duracion.clone()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ");
        (sub, tiempo, c.grupo.clone())
    });

    let botones = PESTANAS
        .into_iter()
        .map(|(k, l, ic)| {
            view! {
                <button role="tab" aria-selected=move || (tab.get() == k).to_string() on:click=move |_| tab.set(k)>
                    <Icon d=ic />
                    {l}
                </button>
            }
        })
        .collect_view();

    let cuerpo = move || {
        let t = tab.get();
        c.with_value(|c| {
            let rows = filas(c, t);
            if rows.is_empty() {
                let que = match t {
                    "curas" => "curas",
                    "armadura" => "armadura",
                    "tanqueo" => "daño recibido",
                    _ => "daño",
                };
                return view! { <p class="muted" style="text-align:center;padding:26px 8px;margin:0">{format!("Nadie registró {que} en este combate.")}</p> }
                    .into_any();
            }
            let tope = rows.iter().map(|r| r.valor).max().unwrap_or(1).max(1) as f64;
            let suma = rows.iter().map(|r| r.valor).sum::<i64>().max(1) as f64;
            rows.iter()
                .enumerate()
                .map(|(i, r)| {
                    let color = color_clase(&r.clase);
                    let nombre = r.nombre.clone();
                    let n2 = nombre.clone();
                    let n2 = StoredValue::new(n2);
                    let abierto = move || abiertos.with(|a| n2.with_value(|n| a.contains(n)));
                    let ancho = (100.0 * r.valor as f64 / tope).max(3.0);
                    let pct = 100.0 * r.valor as f64 / suma;
                    let fila = r.clone();
                    let detalle = move || {
                        abierto().then(|| {
                            let f = fila.clone();
                            let por_turno = (f.turnos > 0).then(|| {
                                view! {
                                    <div class="turn">
                                        <b class="num">{fmt(f.valor as f64 / f64::from(f.turnos))}</b>
                                        {format!(" por turno · {} {}", f.turnos, if f.turnos == 1 { "turno" } else { "turnos" })}
                                    </div>
                                }
                            });
                            let hechizos = f
                                .hechizos
                                .iter()
                                .map(|h| {
                                    let (n, v, el, golpes, crits) = (h.0.clone(), h.1, h.2.clone(), h.3, h.4);
                                    let el = if el.is_empty() { "neutral".to_string() } else { el };
                                    view! {
                                        <div class="spell">
                                            <span class="el" style=format!("background:{}", color_elemento(&el))></span>
                                            <span class="sn">{n}</span>
                                            <span>
                                                {(crits > 0)
                                                    .then(|| {
                                                        view! {
                                                            <span class="crit">
                                                                {if crits == golpes { "CRÍT".to_string() } else { format!("{crits} CRÍT") }}
                                                            </span>
                                                        }
                                                    })}
                                            </span>
                                            <span class="hits num">
                                                {(golpes > 0).then(|| format!("{golpes} {}", if golpes == 1 { "golpe" } else { "golpes" }))}
                                            </span>
                                            <span class="sv num">{fmt(v)}</span>
                                            <span class="sp num">{format!("{}%", fmt(100.0 * v as f64 / (f.valor.max(1) as f64)))}</span>
                                        </div>
                                    }
                                })
                                .collect_view();
                            view! {
                                <div class="mdetail" style=format!("--c:{color}")>
                                    {por_turno}
                                    {hechizos}
                                </div>
                            }
                        })
                    };
                    let n3 = nombre.clone();
                    view! {
                        <div>
                            <button
                                class="mrow"
                                style=format!("--c:{color}")
                                aria-expanded=move || abierto().to_string()
                                on:click=move |_| {
                                    abiertos
                                        .update(|a| {
                                            if !a.remove(&n3) {
                                                a.insert(n3.clone());
                                            }
                                        })
                                }
                            >
                                <span class="fill" style=format!("width:{ancho}%")></span>
                                <span class="rank">
                                    <span>{i + 1}</span>
                                </span>
                                <Emblem cls=r.clase.clone() size=22 round=true />
                                <span class="nm">{nombre.clone()}</span>
                                <span class="val num">{fmt(r.valor)}</span>
                                <span class="pct num">{format!("({}%)", fijo1(pct))}</span>
                            </button>
                            {detalle}
                        </div>
                    }
                })
                .collect_view()
                .into_any()
        })
    };

    view! {
        <div class="meter">
            <div class="meter-head">
                <span class="gem"></span>
                <b>{move || PESTANAS.iter().find(|p| p.0 == tab.get()).map(|p| p.1).unwrap_or("Daño")}</b>
                <span class="muted" style="flex:1;font-size:12.5px">{cabeza.0}</span>
                <span class="muted num" style="font-size:12px">{if vivo { "en curso".to_string() } else { cabeza.1 }}</span>
            </div>
            <div class="meter-tabs" role="tablist">
                {botones}
            </div>
            <div class="meter-rows">{cuerpo}</div>
            <div class="meter-foot">
                <span class="dot"></span>
                <span style="flex:1">"Leído de wakfu.log · solo lectura"</span>
                <span>{cabeza.2}</span>
            </div>
        </div>
    }
}
