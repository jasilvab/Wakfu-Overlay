//! Pantalla «Equipos y amigos»: tus equipos (personajes de las dos cuentas y amigos), con lo que
//! habéis hecho juntos, y la lista de amigos.

mod formularios;

use std::collections::HashSet;

use leptos::prelude::*;
use wakfu_modelo::almacen::{Amigo, Equipo, Pasada, PREFIJO_AMIGO};

use crate::app::datos::datos;
use crate::comun::{fmt_dia, ico, personajes_pasada, por_orden, Cabecera, Emblem, Icon, Vacio};
use crate::features::mazmorras::{comun::nueva_pasada, FormPasada};
use formularios::{FormAmigo, FormEquipo};

/// Qué formulario está abierto.
#[derive(Clone)]
enum Formulario {
    Equipo(Equipo),
    Amigo(Amigo),
    Pasada(Pasada),
}

/// Nombre y clase de un miembro de equipo (personaje o amigo `f:<id>`).
struct Miembro {
    nombre: String,
    clase: Option<String>,
    amigo: bool,
}

fn miembro(id: &str) -> Option<Miembro> {
    let d = datos();
    match id.strip_prefix(PREFIJO_AMIGO) {
        Some(fid) => d.amigos.with(|l| l.iter().find(|a| a.id == fid).map(|a| Miembro { nombre: a.nombre.clone(), clase: a.clase.clone(), amigo: true })),
        None => d.personajes.with(|l| l.iter().find(|c| c.id == id).map(|c| Miembro { nombre: c.nombre.clone(), clase: Some(c.clase.clone()), amigo: false })),
    }
}

/// Cara de la clase o, si no se sabe, la inicial.
#[component]
pub fn Cara(nombre: String, clase: Option<String>, #[prop(default = 22)] size: u32) -> impl IntoView {
    match clase.filter(|c| !c.is_empty()) {
        Some(c) => view! { <Emblem cls=c size=size round=true /> }.into_any(),
        None => {
            let inicial = nombre.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
            let estilo = format!("width:{size}px;height:{size}px;font-size:{}px", size / 2);
            view! { <span class="avatar" style=estilo>{inicial}</span> }.into_any()
        }
    }
}

fn chip_miembro(m: Miembro) -> impl IntoView {
    view! {
        <span class="mchip">
            <Cara nombre=m.nombre.clone() clase=m.clase.clone() />
            {m.nombre.clone()}
            {m.amigo.then(|| view! { <span class="muted" style="font-size:11px">"amigo"</span> })}
        </span>
    }
}

/// «Tanque · DPS melé ×2».
fn resumen_roles(roles: &[String]) -> String {
    let mut vistos: Vec<&String> = Vec::new();
    for r in roles {
        if !vistos.contains(&r) {
            vistos.push(r);
        }
    }
    vistos
        .into_iter()
        .map(|r| match roles.iter().filter(|x| *x == r).count() {
            1 => r.clone(),
            n => format!("{r} ×{n}"),
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

#[component]
pub fn Vista() -> impl IntoView {
    let d = datos();
    let form = RwSignal::new(None::<Formulario>);

    let tarjeta = move |g: Equipo| {
        let miembros: Vec<Miembro> = g.miembros.iter().filter_map(|id| miembro(id)).collect();
        let n = miembros.len();
        let ids = g.personajes();
        let equipos = d.equipos.get();
        let mut juntos: Vec<Pasada> = d.pasadas.with(|l| {
            l.iter().filter(|r| !ids.is_empty() && { let rc = personajes_pasada(r, &equipos); ids.iter().all(|c| rc.contains(c)) }).cloned().collect()
        });
        juntos.sort_by(|a, b| b.fecha.cmp(&a.fecha));
        let ganadas: Vec<&Pasada> = juntos.iter().filter(|r| r.resultado != "derrota").collect();
        let hechas = ganadas.iter().filter_map(|r| r.mazmorra_id.as_ref()).collect::<HashSet<_>>().len();
        let moduladas = ganadas.iter().filter(|r| r.modo == "modulado").filter_map(|r| r.mazmorra_id.as_ref()).collect::<HashSet<_>>().len();
        let roles: Vec<String> =
            d.personajes.with(|l| ids.iter().filter_map(|id| l.iter().find(|c| &c.id == id)).map(|c| c.rol.clone()).filter(|r| !r.is_empty()).collect());
        let clases: Vec<String> = miembros.iter().filter_map(|m| m.clase.clone()).filter(|c| !c.is_empty()).collect();
        let mut repetidas: Vec<String> = Vec::new();
        for (i, c) in clases.iter().enumerate() {
            if clases[..i].contains(c) && !repetidas.contains(c) {
                repetidas.push(c.clone());
            }
        }
        let ultima = juntos.first().map(|r| r.fecha.clone());
        let pasada = Pasada { personajes: ids.clone(), amigos: g.amigos(), ..nueva_pasada() };
        let ge = g.clone();
        view! {
            <article class="card">
                <div class="card-head">
                    <div>
                        <h3>{g.nombre.clone()}</h3>
                        <span class={if n > 6 { "err-text" } else { "muted" }}>
                            {format!("{n} {}{}", if n == 1 { "miembro" } else { "miembros" }, if n > 6 { " · más de 6" } else { "" })}
                        </span>
                    </div>
                    <button class="icon-btn" aria-label=format!("Editar {}", g.nombre) on:click=move |_| form.set(Some(Formulario::Equipo(ge.clone())))>
                        <Icon d=ico::EDIT />
                    </button>
                </div>
                <div style="display:flex;flex-wrap:wrap;gap:6px">{miembros.into_iter().map(chip_miembro).collect_view()}</div>
                {(!roles.is_empty()).then(|| view! { <span class="muted" style="font-size:12.5px">{resumen_roles(&roles)}</span> })}
                {(!repetidas.is_empty())
                    .then(|| view! { <span class="muted" style="font-size:12.5px">{format!("Clases repetidas: {}", repetidas.join(", "))}</span> })}
                <div style="display:flex;gap:8px;flex-wrap:wrap">
                    <span class="chip">
                        <Icon d=ico::CHECK size=12 />
                        {format!("{hechas} {} juntos", if hechas == 1 { "mazmorra" } else { "mazmorras" })}
                    </span>
                    <span class="chip" style="color:var(--gold)">
                        <Icon d=ico::STAR size=12 />
                        {format!("{moduladas} en modulado")}
                    </span>
                    {ultima.map(|f| view! { <span class="chip outline">{format!("Última: {}", fmt_dia(&f))}</span> })}
                </div>
                {(!g.notas.is_empty()).then(|| view! { <span class="muted">{g.notas.clone()}</span> })}
                <button
                    class="btn sm"
                    style="align-self:flex-start"
                    disabled=ids.is_empty() && g.amigos().is_empty()
                    on:click=move |_| form.set(Some(Formulario::Pasada(pasada.clone())))
                >
                    <Icon d=ico::PLUS />
                    "Registrar pasada con este equipo"
                </button>
            </article>
        }
    };

    let equipos = move || {
        let mut l = d.equipos.get();
        l.sort_by(por_orden);
        if l.is_empty() {
            return view! { <Vacio titulo="Sin equipos" texto="Crea tu primer equipo eligiendo personajes de tus cuentas y amigos." /> }.into_any();
        }
        view! { <div class="cards">{l.into_iter().map(tarjeta).collect_view()}</div> }.into_any()
    };

    let amigos = move || {
        let mut l = d.amigos.get();
        l.sort_by(por_orden);
        if l.is_empty() {
            return view! { <p class="muted" style="margin:0">"Aún no tienes amigos guardados."</p> }.into_any();
        }
        let filas = l
            .into_iter()
            .map(|a| {
                let detalle = format!(
                    "{}{}",
                    a.clase.clone().filter(|c| !c.is_empty()).unwrap_or("Clase sin anotar".into()),
                    a.nivel.map(|n| format!(" · Nv. {n}")).unwrap_or_default()
                );
                let ae = a.clone();
                view! {
                    <div class="friend">
                        <Cara nombre=a.nombre.clone() clase=a.clase.clone() size=40 />
                        <div>
                            <b>{a.nombre.clone()}</b>
                            <span class="muted">{detalle}</span>
                            {(!a.notas.is_empty())
                                .then(|| view! { <span class="muted" style="display:block;font-size:12px">{a.notas.clone()}</span> })}
                        </div>
                        <button class="icon-btn" aria-label=format!("Editar {}", a.nombre) on:click=move |_| form.set(Some(Formulario::Amigo(ae.clone())))>
                            <Icon d=ico::EDIT />
                        </button>
                    </div>
                }
            })
            .collect_view();
        view! { <div class="cards">{filas}</div> }.into_any()
    };

    view! {
        <Cabecera
            kicker="Social"
            titulo="Equipos y amigos"
            sub="Arma tus propios equipos con cualquiera de tus personajes, de las dos cuentas, y con amigos. Al registrar una pasada eliges el equipo de un toque."
        >
            <button class="btn primary" on:click=move |_| form.set(Some(Formulario::Equipo(Equipo::default())))>
                <Icon d=ico::PLUS />
                "Nuevo equipo"
            </button>
        </Cabecera>
        {equipos}
        <div class="section-title">
            <h2>"Amigos"</h2>
            <span class="rule"></span>
            <button class="btn sm" on:click=move |_| form.set(Some(Formulario::Amigo(Amigo::default())))>
                <Icon d=ico::PLUS />
                "Añadir amigo"
            </button>
        </div>
        {amigos}
        {move || {
            let cerrar = move |_| form.set(None);
            form.get()
                .map(|f| match f {
                    Formulario::Equipo(g) => view! { <FormEquipo inicial=g al_cerrar=cerrar /> }.into_any(),
                    Formulario::Amigo(a) => view! { <FormAmigo inicial=a al_cerrar=cerrar /> }.into_any(),
                    Formulario::Pasada(p) => view! { <FormPasada inicial=p al_cerrar=cerrar /> }.into_any(),
                })
        }}
    }
}
