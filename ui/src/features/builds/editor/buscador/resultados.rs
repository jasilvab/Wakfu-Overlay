//! Resultados del buscador: cada pieza con sus efectos (lo que buscas, resaltado y primero) y, si
//! se ordena por una característica, su valor y la diferencia con la pieza que llevas en la ranura.

use leptos::prelude::*;
use wakfu_catalogo::valor_stat;

use super::{Filtros, Resultado};
use crate::comun::rareza;
use crate::features::builds::catalogo::{cat, con_signo, nombre_stat, texto_efecto};
use crate::features::builds::editor::piezas::indice;
use crate::features::builds::editor::Borrador;
use crate::features::builds::tarjeta::ImagenObjeto;

/// Efectos que se enseñan por pieza.
const EFECTOS: usize = 6;

#[component]
pub fn Lista(f: Filtros, ranura: String, resultado: RwSignal<Option<Resultado>>, al_elegir: Callback<u32>) -> impl IntoView {
    let br = expect_context::<Borrador>();
    let c = cat();
    let ranura = StoredValue::new(ranura);

    // la pieza que llevas en la ranura (para comparar)
    let actual = Memo::new(move |_| {
        let id = br.b.with(|b| indice(&b.piezas, &ranura.get_value()).and_then(|i| b.piezas[i].id))?;
        c.pedir(id);
        c.objeto(id)
    });

    let cabecera = move || {
        let orden = f.orden.get();
        let por = match orden.as_str() {
            "" => "nivel".to_string(),
            "nombre" => "nombre".to_string(),
            s => nombre_stat(s).to_lowercase(),
        };
        let n = resultado.with(|r| r.as_ref().map(|r| (r.piezas.len(), r.hay_mas)));
        let cuantas = match n {
            None => "Buscando…".to_string(),
            Some((n, true)) => format!("Más de {n} piezas"),
            Some((1, false)) => "1 pieza".to_string(),
            Some((n, false)) => format!("{n} piezas"),
        };
        let lleva = actual.with(|a| a.as_ref().map(|o| o.nombre.clone()));
        view! {
            <div class="busca-cabecera">
                <b>{cuantas}</b>
                <span class="muted">{format!("ordenadas por {por}")}</span>
                {lleva.map(|n| view! { <span class="muted busca-lleva">{format!("Llevas: {n}")}</span> })}
            </div>
        }
    };

    let lista = move || {
        let Some(r) = resultado.get() else {
            return view! { <p class="muted">"Buscando…"</p> }.into_any();
        };
        if r.piezas.is_empty() {
            return view! {
                <div class="empty">
                    <h3>"Ninguna pieza coincide"</h3>
                    <p>"Quita alguna característica, baja los mínimos o amplía el nivel."</p>
                </div>
            }
            .into_any();
        }
        let buscadas: Vec<String> = f.stats.with(|l| l.iter().map(|(k, _)| k.clone()).collect());
        let orden = f.orden.get();
        let por_stat = !orden.is_empty() && orden != "nombre";
        let base = if por_stat { actual.with(|a| a.as_ref().map(|o| valor_stat(o, &orden))) } else { None };
        r.piezas
            .into_iter()
            .map(|o| {
                let (nr, cr) = rareza(&o.rareza);
                let mut fx = o.efectos.clone();
                // primero lo que buscas (en su orden) y luego el resto
                fx.sort_by_key(|e| buscadas.iter().position(|b| *b == e.stat || (*b == orden && e.stat == orden)).unwrap_or(usize::MAX));
                let efectos = fx
                    .iter()
                    .take(EFECTOS)
                    .map(|e| {
                        let resalta = buscadas.contains(&e.stat) || e.stat == orden;
                        view! { <span class="res-efecto" class:on=resalta>{texto_efecto(e)}</span> }
                    })
                    .collect_view();
                let mas = o.efectos.len().saturating_sub(EFECTOS);
                let valor = o.valor_orden.filter(|_| por_stat).map(|v| {
                    let dif = base.map(|b| i64::from(v) - i64::from(b));
                    view! {
                        <span class="res-valor">
                            <b class="num">{v}</b>
                            {dif.map(|d| {
                                let clase = if d > 0 { "good" } else if d < 0 { "bad" } else { "muted" };
                                view! { <small class=clase>{if d == 0 { "igual".to_string() } else { con_signo(d) }}</small> }
                            })}
                        </span>
                    }
                });
                let id = o.id;
                view! {
                    <button type="button" class="res-item" style=format!("--r:{cr}") on:click=move |_| al_elegir.run(id)>
                        <ImagenObjeto gfx=o.gfx size=46 />
                        <span class="res-cuerpo">
                            <b style="color:var(--r)">{o.nombre.clone()}</b>
                            <small>{format!("{nr} · {} · Nv. {}", o.tipo_nombre, o.nivel)}</small>
                            <span class="res-efectos">
                                {efectos}
                                {(mas > 0).then(|| view! { <span class="res-efecto mas">{format!("+{mas} más")}</span> })}
                            </span>
                        </span>
                        {valor}
                    </button>
                }
            })
            .collect_view()
            .into_any()
    };

    let ver_mas = move || {
        resultado.with(|r| r.as_ref().is_some_and(|r| r.hay_mas)).then(|| {
            view! {
                <button type="button" class="btn" on:click=move |_| f.limite.update(|l| *l += super::PAGINA)>
                    "Ver más piezas"
                </button>
            }
        })
    };

    view! {
        <section class="busca-resultados" aria-label="Resultados" aria-live="polite">
            {cabecera}
            <div class="res-list" class:cargando=move || resultado.with(|r| r.as_ref().is_some_and(|r| r.cargando))>{lista}</div>
            {ver_mas}
        </section>
    }
}
