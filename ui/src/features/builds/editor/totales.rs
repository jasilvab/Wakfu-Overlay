//! Columna derecha del editor: características finales (con su desglose al pasar por encima) y los
//! avisos de la build.

use leptos::prelude::*;
use wakfu_modelo::calculo::{Gravedad, TotalStat};

use super::Borrador;
use crate::comun::fmt;

/// Grupos de características: (título, claves). Lo que no esté aquí va a «Otras».
const GRUPOS: [(&str, &[&str]); 4] = [
    ("Principales", &["pv", "pa", "pm", "pw", "alcance", "golpe_critico", "iniciativa", "placaje", "esquiva", "voluntad", "control", "sabiduria", "prospeccion"]),
    ("Dominios", &["dom_fuego", "dom_agua", "dom_tierra", "dom_aire", "dom_mele", "dom_distancia", "dom_critico", "dom_espalda", "dom_berserker", "dom_zona", "dom_objetivo_unico", "dom_cura", "dom_elemental"]),
    ("Resistencias", &["res_fuego_pct", "res_agua_pct", "res_tierra_pct", "res_aire_pct", "res_fuego", "res_agua", "res_tierra", "res_aire", "res_critica", "res_espalda", "res_elemental"]),
    ("Otras", &[]),
];

fn desglose(s: &TotalStat) -> String {
    if s.derivado {
        return "Se calcula a partir de la resistencia".into();
    }
    let d = &s.desglose;
    [("Base", d.base), ("Aptitudes", d.aptitudes), ("Equipo", d.equipo), ("Runas", d.runas), ("Sublimaciones", d.sublimaciones), ("Conjuntos", d.conjuntos)]
        .into_iter()
        .filter(|(_, v)| *v != 0)
        .map(|(k, v)| format!("{k}: {}", fmt(v)))
        .collect::<Vec<_>>()
        .join(" · ")
}

fn fila(s: &TotalStat) -> impl IntoView {
    let valor = if s.pct { format!("{} %", fmt(s.total)) } else { fmt(s.total) };
    let runas = s.desglose.runas;
    view! {
        <div class="tot-row" title=desglose(s)>
            <span>{s.nombre.clone()}</span>
            {(runas > 0).then(|| view! { <small class="muted num">{format!("+{} runas", fmt(runas))}</small> })}
            <b class="num">{valor}</b>
        </div>
    }
}

#[component]
pub fn Totales() -> impl IntoView {
    let br = expect_context::<Borrador>();

    let cuerpo = move || {
        let Some(t) = br.totales.get() else {
            return view! { <p class="muted" style="margin:0">"Calculando…"</p> }.into_any();
        };
        let (info, graves): (Vec<_>, Vec<_>) = t.avisos.iter().partition(|a| a.gravedad == Gravedad::Info);
        let pinta = |a: &&wakfu_modelo::calculo::AvisoValidacion| {
                let clase = match a.gravedad {
                    Gravedad::Error => "aviso-calc err",
                    Gravedad::Aviso => "aviso-calc warn",
                    Gravedad::Info => "aviso-calc info",
                };
                view! { <div class=clase>{a.texto.clone()}</div> }
        };
        let n_info = info.len();
        let avisos = graves.iter().map(pinta).collect_view();
        let notas = (n_info > 0).then(|| {
            view! {
                <details class="notas-calc">
                    <summary>{format!("{n_info} {}", if n_info == 1 { "nota" } else { "notas" })}</summary>
                    <div class="avisos-calc">{info.iter().map(pinta).collect_view()}</div>
                </details>
            }
        });
        let todos: Vec<&str> = GRUPOS.iter().flat_map(|g| g.1.iter().copied()).collect();
        let grupos = GRUPOS
            .iter()
            .map(|(titulo, claves)| {
                let lista: Vec<&TotalStat> = if claves.is_empty() {
                    t.stats.iter().filter(|s| !todos.contains(&s.clave.as_str()) && s.total != 0).collect()
                } else {
                    claves.iter().filter_map(|k| t.stat(k)).filter(|s| s.total != 0 || ["pv", "pa", "pm", "pw"].contains(&s.clave.as_str())).collect()
                };
                (!lista.is_empty()).then(|| {
                    view! {
                        <div class="tot-group">
                            <span class="tot-label">{*titulo}</span>
                            {lista.into_iter().map(fila).collect_view()}
                        </div>
                    }
                })
            })
            .collect_view();
        view! {
            {(!graves.is_empty()).then(|| view! { <div class="avisos-calc">{avisos}</div> })}
            {notas}
            {grupos}
            <span class="muted" style="font-size:11.5px">"Pasa el ratón por encima de una línea para ver de dónde sale."</span>
        }
        .into_any()
    };

    view! {
        <section class="card editor-totals">
            <div class="card-head">
                <div>
                    <h3>"Totales"</h3>
                    <span class="muted">{move || br.totales.with(|t| t.as_ref().map(|t| format!("Nivel {}", t.nivel)).unwrap_or_default())}</span>
                </div>
            </div>
            {cuerpo}
        </section>
    }
}
