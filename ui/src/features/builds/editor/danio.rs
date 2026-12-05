//! Daño estimado de un hechizo con la build: la base la pone la persona (el catálogo no trae
//! hechizos); el cálculo lo hace el back (`builds_danio`) y explica cada paso.

use leptos::prelude::*;
use wakfu_modelo::calculo::{Alcance, Danio as Resultado, Hechizo};
use wakfu_modelo::catalogo::ELEMENTOS;

use super::Borrador;
use crate::comun::{capitalizar, fijo1, fmt, Campo, Opciones};
use crate::features::builds::fuente;

#[component]
pub fn Danio() -> impl IntoView {
    let br = expect_context::<Borrador>();
    let base = RwSignal::new("100".to_string());
    let base_critico = RwSignal::new(String::new());
    let elemento = RwSignal::new(String::new());
    let distancia = RwSignal::new(false);
    let espalda = RwSignal::new(false);
    let lado = RwSignal::new(false);
    let berserker = RwSignal::new(false);
    let zona = RwSignal::new(false);
    let resistencia = RwSignal::new("0".to_string());
    let extra = RwSignal::new("0".to_string());
    let resultado = RwSignal::new(None::<Resultado>);
    let ver_pasos = RwSignal::new(false);
    let turno = StoredValue::new(0u64);

    let num = |s: &str| s.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0);
    Effect::new(move |_| {
        let h = Hechizo {
            base: num(&base.get()),
            base_critico: { let t = base_critico.get(); (!t.trim().is_empty()).then(|| num(&t)) },
            elemento: elemento.get(),
            alcance: if distancia.get() { Alcance::Distancia } else { Alcance::Mele },
            espalda: espalda.get(),
            lado: lado.get() && !espalda.get(),
            berserker: berserker.get(),
            zona: zona.get(),
            resistencia_objetivo: num(&resistencia.get()).clamp(0.0, 90.0),
            danios_extra: num(&extra.get()),
        };
        let build = br.b.get();
        turno.update_value(|t| *t += 1);
        let mio = turno.get_value();
        leptos::task::spawn_local(async move {
            if let Ok(r) = fuente::danio(&build, &h).await {
                if turno.try_get_value() == Some(mio) {
                    let _ = resultado.try_set(Some(r));
                }
            }
        });
    });

    let mut elementos = vec![(String::new(), "El de la build".to_string())];
    elementos.extend(ELEMENTOS.iter().map(|e| (e.to_string(), capitalizar(e))));
    let casilla = |s: RwSignal<bool>, texto: &'static str| {
        view! {
            <label class="check">
                <input type="checkbox" prop:checked=move || s.get() on:change=move |ev| s.set(event_target_checked(&ev)) />
                {texto}
            </label>
        }
    };

    view! {
        <section class="card">
            <div class="card-head">
                <div>
                    <h3>"Daño estimado"</h3>
                    <span class="muted">"Pon el daño base de un hechizo (el de su descripción) y mira cuánto haría con esta build."</span>
                </div>
            </div>
            <div class="grid3">
                <Campo etiqueta="Daño base">
                    <input type="number" min="0" prop:value=move || base.get() on:input=move |ev| base.set(event_target_value(&ev)) />
                </Campo>
                <Campo etiqueta="Base en crítico (opcional)">
                    <input
                        type="number"
                        min="0"
                        placeholder="base × 1,25"
                        prop:value=move || base_critico.get()
                        on:input=move |ev| base_critico.set(event_target_value(&ev))
                    />
                </Campo>
                <Campo etiqueta="Elemento">
                    <select on:change=move |ev| elemento.set(event_target_value(&ev))>
                        <Opciones lista=elementos actual=elemento />
                    </select>
                </Campo>
                <Campo etiqueta="Resistencia del objetivo (%)">
                    <input type="number" min="0" max="90" prop:value=move || resistencia.get() on:input=move |ev| resistencia.set(event_target_value(&ev)) />
                </Campo>
                <Campo etiqueta="Daños infligidos extra (%)">
                    <input type="number" prop:value=move || extra.get() on:input=move |ev| extra.set(event_target_value(&ev)) />
                </Campo>
            </div>
            <div style="display:flex;gap:6px 16px;flex-wrap:wrap">
                {casilla(distancia, "A distancia (3 casillas o más)")}
                {casilla(zona, "Hechizo de zona")}
                {casilla(espalda, "Por la espalda")}
                {casilla(lado, "De lado")}
                {casilla(berserker, "A 50 % de PdV o menos")}
            </div>
            {move || {
                resultado
                    .get()
                    .map(|r| {
                        let pasos = r.pasos.clone();
                        view! {
                            <div class="tiles">
                                <div class="tile">
                                    <small>"Golpe normal"</small>
                                    <b class="num">{fmt(r.normal)}</b>
                                </div>
                                <div class="tile">
                                    <small>"Golpe crítico"</small>
                                    <b class="num" style="color:var(--gold)">{fmt(r.critico)}</b>
                                </div>
                                <div class="tile">
                                    <small>{format!("Media ({} % de crítico)", fijo1(r.prob_critico * 100.0))}</small>
                                    <b class="num" style="color:var(--wakfu)">{fmt(r.medio)}</b>
                                </div>
                            </div>
                            <button type="button" class="btn sm ghost" style="align-self:flex-start" on:click=move |_| ver_pasos.update(|x| *x = !*x)>
                                {move || if ver_pasos.get() { "Ocultar la cuenta" } else { "Ver la cuenta paso a paso" }}
                            </button>
                            {move || {
                                ver_pasos
                                    .get()
                                    .then(|| view! { <ol class="pasos">{pasos.iter().map(|p| view! { <li>{p.clone()}</li> }).collect_view()}</ol> })
                            }}
                        }
                    })
            }}
        </section>
    }
}
