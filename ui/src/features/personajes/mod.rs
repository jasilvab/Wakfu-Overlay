//! Pantalla «Personajes»: las dos cuentas con 6 huecos cada una; tocar un personaje lo edita y un
//! hueco libre añade uno.

mod formulario;

use leptos::prelude::*;
use wakfu_modelo::almacen::Personaje;

use crate::app::datos::datos;
use crate::comun::{color_clase, fmt, hoy, ico, por_orden, Cabecera, Emblem, Icon, IndiceMisiones};
use formulario::FormPersonaje;

#[component]
pub fn Vista() -> impl IntoView {
    let d = datos();
    let editar = RwSignal::new(None::<Personaje>);
    let nuevo = move |cuenta: u32| Personaje { cuenta, clase: "Feca".into(), nivel: 1, rol: "Tanque".into(), ..Default::default() };
    let anadir = move |_| {
        let llena = d.personajes.with(|l| l.iter().filter(|c| c.cuenta == 1).count() >= 6);
        editar.set(Some(nuevo(if llena { 2 } else { 1 })));
    };

    let cuentas = move || {
        let mes = hoy()[..7].to_string();
        let personajes = d.personajes.get();
        let builds = d.builds.get();
        let equipos = d.equipos.get();
        let indice = d.pasadas.with(|p| IndiceMisiones::nuevo(p, &equipos));
        let lagrimas_mes = |cid: &str| -> u32 {
            indice.dias().filter(|(f, _)| f.starts_with(&mes)).map(|(_, m)| m.get(cid).map(|x| x.total_lagrimas()).unwrap_or(0)).sum()
        };
        [1u32, 2]
            .into_iter()
            .map(|cuenta| {
                let mut lista: Vec<Personaje> = personajes.iter().filter(|c| c.cuenta.max(1) == cuenta).cloned().collect();
                lista.sort_by(por_orden);
                let n = lista.len();
                let tarjetas = lista
                    .into_iter()
                    .map(|c| {
                        let n_builds = builds.iter().filter(|b| b.personaje_id.as_deref() == Some(&c.id)).count();
                        let n_equipos = equipos.iter().filter(|g| g.miembros.contains(&c.id)).count();
                        let lag = lagrimas_mes(&c.id);
                        let pc = c.clone();
                        view! {
                            <button
                                class="char"
                                style=format!("--c:{}", color_clase(&c.clase))
                                on:click=move |_| editar.set(Some(pc.clone()))
                                aria-label=format!("Editar {}", c.nombre)
                            >
                                <div class="char-band">
                                    <Emblem cls=c.clase.clone() size=50 />
                                    <div class="who">
                                        <b>{c.nombre.clone()}</b>
                                        <span>{c.clase.to_uppercase()}</span>
                                    </div>
                                    <div class="lvl">
                                        <small>"NV"</small>
                                        <b class="num">{c.nivel}</b>
                                    </div>
                                </div>
                                <div class="char-body">
                                    <div style="display:flex;gap:6px;flex-wrap:wrap">
                                        <span class="chip">{c.rol.clone()}</span>
                                        {(!c.notas.is_empty())
                                            .then(|| {
                                                view! {
                                                    <span
                                                        class="chip outline"
                                                        style="max-width:100%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap"
                                                    >
                                                        {c.notas.clone()}
                                                    </span>
                                                }
                                            })}
                                    </div>
                                    <div class="char-stats">
                                        <div>
                                            <small>"Builds"</small>
                                            <b class="num">{n_builds}</b>
                                        </div>
                                        <div>
                                            <small>"Equipos"</small>
                                            <b class="num">{n_equipos}</b>
                                        </div>
                                        <div>
                                            <small>"Lágrimas (mes)"</small>
                                            <b class="num">{fmt(lag)}</b>
                                        </div>
                                    </div>
                                </div>
                            </button>
                        }
                    })
                    .collect_view();
                let huecos = (n..6)
                    .map(|_| {
                        view! {
                            <button class="slot" on:click=move |_| editar.set(Some(nuevo(cuenta)))>
                                <span class="plus">
                                    <Icon d=ico::PLUS />
                                </span>
                                "Hueco libre"
                            </button>
                        }
                    })
                    .collect_view();
                view! {
                    <section style="display:flex;flex-direction:column;gap:14px">
                        <div class="section-title">
                            <span class="diamond-num">
                                <span>{cuenta}</span>
                            </span>
                            <h2>{format!("Cuenta {cuenta}")}</h2>
                            <span class="rule"></span>
                            <span class="muted">{format!("{n} de 6")}</span>
                        </div>
                        <div class="cards">{tarjetas}{huecos}</div>
                    </section>
                }
            })
            .collect_view()
    };

    view! {
        <Cabecera
            kicker="Tu roster"
            titulo="Personajes"
            sub="Dos cuentas con 6 huecos cada una. Toca un personaje para editarlo o un hueco libre para añadir uno."
        >
            <button class="btn primary" on:click=anadir>
                <Icon d=ico::PLUS />
                "Añadir personaje"
            </button>
        </Cabecera>
        {cuentas}
        {move || editar.get().map(|p| view! { <FormPersonaje inicial=p al_cerrar=move |_| editar.set(None) /> })}
    }
}
