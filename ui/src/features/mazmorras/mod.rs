//! Pantalla «Mazmorras»: progreso por personaje (estasis más alta en cada mazmorra), registro de
//! pasadas y pasadas detectadas en los logs.
//!
//! Otras pantallas usan de aquí el formulario de pasada ([`FormPasada`]) y sus ayudas ([`comun`]).

pub mod comun;
mod detectadas;
pub mod farmeo;
mod formulario;
pub mod pasada;
mod pasada_misiones;
mod pasada_quien;
mod progreso;
mod registro;

use leptos::prelude::*;
use wakfu_modelo::almacen::{Mazmorra, Pasada, PropuestaPasada};

use crate::app::datos::datos;
use crate::comun::{color_estasis, ico, Cabecera, Icon};
use formulario::FormMazmorra;
pub use pasada::FormPasada;

/// Qué formulario está abierto.
#[derive(Clone)]
pub enum Formulario {
    Mazmorra(Mazmorra),
    Pasada(Pasada, Option<PropuestaPasada>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pestana {
    Progreso,
    Registro,
    Detectadas,
}

#[component]
pub fn Vista() -> impl IntoView {
    let d = datos();
    let pestana = RwSignal::new(Pestana::Progreso);
    let form = RwSignal::new(None::<Formulario>);
    let abrir = Callback::new(move |f: Formulario| form.set(Some(f)));

    let fichas = move || {
        let pasadas = d.pasadas.get();
        let moduladas: Vec<&Pasada> = pasadas.iter().filter(|r| r.modo == "modulado" && r.resultado != "derrota").collect();
        let alta = moduladas.iter().filter_map(|r| r.estasis).max().unwrap_or(0);
        view! {
            <div class="tiles">
                <div class="tile">
                    <small>"Mazmorras en el catálogo"</small>
                    <b class="num">{d.mazmorras.with(Vec::len)}</b>
                </div>
                <div class="tile">
                    <small>"Pasadas registradas"</small>
                    <b class="num">{pasadas.len()}</b>
                </div>
                <div class="tile">
                    <small>"Victorias moduladas"</small>
                    <b class="num">{moduladas.len()}</b>
                </div>
                <div class="tile">
                    <small>"Estasis más alta"</small>
                    <b class="num" style=format!("color:{}", color_estasis((alta > 0).then_some(alta)))>
                        {if alta > 0 { format!("S{alta}") } else { "—".into() }}
                    </b>
                </div>
            </div>
        }
    };

    let pestanas = [(Pestana::Progreso, "Progreso por personaje"), (Pestana::Registro, "Registro de pasadas"), (Pestana::Detectadas, "Detectadas del log")]
        .into_iter()
        .map(|(k, l)| {
            view! {
                <button role="tab" aria-pressed=move || (pestana.get() == k).to_string() on:click=move |_| pestana.set(k)>
                    {l}
                </button>
            }
        })
        .collect_view();

    view! {
        <Cabecera
            kicker="Registro"
            titulo="Mazmorras"
            sub="Cada pasada guarda qué personajes fueron, qué día, con qué estasis y, si tú lo marcas, para qué misión contó. La tabla muestra la estasis más alta de cada personaje en cada mazmorra."
        >
            <div style="display:flex;gap:8px;flex-wrap:wrap">
                <button class="btn" on:click=move |_| form.set(Some(Formulario::Mazmorra(Mazmorra::default())))>
                    <Icon d=ico::PLUS />
                    "Mazmorra"
                </button>
                <button
                    class="btn primary"
                    disabled=move || d.mazmorras.with(Vec::is_empty)
                    on:click=move |_| form.set(Some(Formulario::Pasada(comun::nueva_pasada(), None)))
                >
                    <Icon d=ico::PLUS />
                    "Registrar pasada"
                </button>
            </div>
        </Cabecera>
        {fichas}
        <div class="seg" role="tablist" style="align-self:flex-start">
            {pestanas}
        </div>
        {move || match pestana.get() {
            Pestana::Progreso => view! { <progreso::Progreso abrir=abrir /> }.into_any(),
            Pestana::Registro => view! { <registro::Registro abrir=abrir /> }.into_any(),
            Pestana::Detectadas => view! { <detectadas::Detectadas abrir=abrir /> }.into_any(),
        }}
        {move || {
            form.get()
                .map(|f| match f {
                    Formulario::Mazmorra(m) => view! { <FormMazmorra inicial=m al_cerrar=move |_| form.set(None) /> }.into_any(),
                    Formulario::Pasada(p, Some(pr)) => {
                        view! { <FormPasada inicial=p propuesta=pr al_cerrar=move |_| form.set(None) /> }.into_any()
                    }
                    Formulario::Pasada(p, None) => view! { <FormPasada inicial=p al_cerrar=move |_| form.set(None) /> }.into_any(),
                })
        }}
    }
}
