//! Pantalla «Avisos de botín»: lo que cayó y alguna build busca (o ya tenías). Desde aquí se marca
//! la pieza como conseguida en su build y se dan los avisos por vistos.

use leptos::prelude::*;
use wakfu_modelo::botin::{Aviso, AvisoBuild, TipoAviso};

use crate::app::datos::datos;
use crate::comun::{fecha_de_ts, fmt_dia, hoy, ico, lanzar, rareza, Cabecera, Icon, Vacio};

/// "Hoy", "Ayer"… o la fecha corta.
fn cuando(a: &Aviso) -> String {
    let (fecha, _) = fecha_de_ts(a.ts);
    let h = hoy();
    let dia = if fecha == h { "Hoy".to_string() } else if fecha == crate::comun::sumar_dias(&h, -1) { "Ayer".to_string() } else { fmt_dia(&fecha) };
    format!("{dia} · {}", a.hora)
}

/// Fila de una build afectada, con el botón para marcar la pieza.
fn fila_build(aviso_id: String, b: AvisoBuild, tipo: TipoAviso) -> impl IntoView {
    let d = datos();
    let (nombre_r, color_r) = rareza(&b.rareza);
    // ¿la tiene ya según la build actual? (puede haber cambiado desde el aviso)
    let (bid, i, sub) = (b.build_id.clone(), b.indice, b.sublimacion);
    let tengo = Memo::new(move |_| {
        d.builds.with(|l| {
            l.iter()
                .find(|x| x.id == bid)
                .and_then(|x| if sub { x.sublimaciones.get(i).map(|s| s.tengo) } else { x.piezas.get(i).map(|p| p.tengo) })
        })
    });
    let existe = move || tengo.get().is_some();
    let marcar = move |v: bool| {
        let (bid, aid) = (b.build_id.clone(), aviso_id.clone());
        lanzar(async move {
            d.pieza_tengo(&bid, i, sub, v).await?;
            if v {
                d.aviso_visto(&aid).await?;
            }
            Ok(())
        });
    };
    let quien = b.personaje.clone().map(|p| format!(" · {p}")).unwrap_or_default();
    view! {
        <div class="aviso-build">
            <div style="min-width:0;flex:1">
                <b>{b.build.clone()}</b>
                <span class="muted">{format!("{}{quien}", if sub { "Sublimación".to_string() } else { b.ranura.clone() })}</span>
            </div>
            {(!nombre_r.is_empty())
                .then(|| view! { <span class="chip" style=format!("color:{color_r}")>{format!("Busca {}", nombre_r.to_lowercase())}</span> })}
            {move || {
                if !existe() {
                    return view! { <span class="muted" style="font-size:12px">"La build ya no tiene esa pieza"</span> }.into_any();
                }
                let t = tengo.get().unwrap_or(false);
                let m = marcar.clone();
                if t {
                    view! {
                        <button class="btn sm ghost" title="Desmarcar: aún no la tienes" on:click=move |_| m(false)>
                            <Icon d=ico::CHECK size=14 />
                            "La tienes"
                        </button>
                    }
                        .into_any()
                } else if tipo == TipoAviso::Necesitas {
                    view! {
                        <button class="btn sm primary" on:click=move |_| m(true)>
                            <Icon d=ico::CHECK size=14 />
                            "Ya la tengo"
                        </button>
                    }
                        .into_any()
                } else {
                    view! { <span class="muted" style="font-size:12px">"No la tienes"</span> }.into_any()
                }
            }}
        </div>
    }
}

fn tarjeta(a: Aviso) -> impl IntoView {
    let d = datos();
    let necesitas = a.tipo == TipoAviso::Necesitas;
    let id = a.id.clone();
    let id2 = a.id.clone();
    let visto = Memo::new(move |_| d.avisos.with(|l| l.iter().find(|x| x.id == id2).map(|x| x.visto).unwrap_or(true)));
    let marcar_visto = move |_| {
        let id = id.clone();
        lanzar(async move { d.aviso_visto(&id).await });
    };
    let mut builds = a.builds.clone();
    // primero las que lo buscan
    builds.sort_by_key(|b| b.tengo);
    let filas = builds.into_iter().map(|b| fila_build(a.id.clone(), b, a.tipo.clone())).collect_view();
    let cantidad = (a.cantidad > 1).then(|| view! { <span class="chip">{format!("×{}", a.cantidad)}</span> });
    view! {
        <article class=move || {
            format!("card aviso {}{}", if necesitas { "aviso-necesitas" } else { "aviso-repetido" }, if visto.get() { " aviso-visto" } else { "" })
        }>
            <div class="card-head">
                <div style="min-width:0">
                    <span class="kicker">{if necesitas { "Objeto que buscas" } else { "Repetido" }}</span>
                    <h3 style="display:flex;gap:8px;align-items:center;flex-wrap:wrap">{a.objeto.clone()}{cantidad}</h3>
                    <span class="muted">{cuando(&a)}</span>
                </div>
                {move || {
                    (!visto.get())
                        .then(|| {
                            view! {
                                <button class="btn sm ghost" on:click=marcar_visto.clone()>
                                    "Visto"
                                </button>
                            }
                        })
                }}
            </div>
            {(!necesitas)
                .then(|| {
                    view! {
                        <p class="muted" style="margin:0">
                            "Ninguna build lo busca y ya lo tienes: puedes destruirlo para sacar recursos para engarces."
                        </p>
                    }
                })}
            <div class="aviso-builds">{filas}</div>
        </article>
    }
}

#[component]
pub fn Vista() -> impl IntoView {
    let d = datos();
    let solo_nuevos = RwSignal::new(false);
    let sin_ver = move || d.avisos.with(|l| l.iter().filter(|a| !a.visto).count());

    let lista = move || {
        let mut l = d.avisos.get();
        l.sort_by(|a, b| b.ts.cmp(&a.ts));
        if solo_nuevos.get() {
            l.retain(|a| !a.visto);
        }
        if l.is_empty() {
            let (t, x) = if solo_nuevos.get() {
                ("Nada nuevo", "Has visto todos los avisos.")
            } else {
                (
                    "Sin avisos todavía",
                    "Cuando recojas en el juego un objeto que una de tus builds busca, aparecerá aquí y encima del juego. También te avisa si ya lo tenías.",
                )
            };
            return view! { <Vacio titulo=t texto=x /> }.into_any();
        }
        view! { <div class="avisos-lista">{l.into_iter().map(tarjeta).collect_view()}</div> }.into_any()
    };

    view! {
        <Cabecera
            kicker="Botín"
            titulo="Avisos de botín"
            sub="Sale de leer «Has recogido…» en wakfu.log y compararlo con tus builds. El log no dice la rareza: cada aviso dice cuál busca tu build."
        >
            <button
                class="btn"
                disabled=move || sin_ver() == 0
                on:click=move |_| lanzar(async move { d.avisos_vistos().await })
            >
                <Icon d=ico::CHECK />
                "Marcar todos como vistos"
            </button>
        </Cabecera>
        <div class="seg" role="tablist" style="align-self:flex-start">
            <button role="tab" aria-pressed=move || (!solo_nuevos.get()).to_string() on:click=move |_| solo_nuevos.set(false)>
                "Todos"
            </button>
            <button role="tab" aria-pressed=move || solo_nuevos.get().to_string() on:click=move |_| solo_nuevos.set(true)>
                {move || format!("Sin ver ({})", sin_ver())}
            </button>
        </div>
        {lista}
    }
}
