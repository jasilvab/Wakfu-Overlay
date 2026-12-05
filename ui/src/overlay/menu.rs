//! Menú del clic derecho (y el de elegir cuenta y el de pantallas).

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use wakfu_modelo::combate::Pantalla;

use super::edicion::CHECK;
use super::{avisar_error, estado, Estado};
use crate::api;

#[derive(Clone, PartialEq, Debug)]
pub enum Tipo {
    Principal,
    Equipos,
    Pantallas(Vec<Pantalla>),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Menu {
    pub tipo: Tipo,
    pub x: f64,
    pub y: f64,
}

/// Abre un menú en (x, y) y, ya dibujado, lo mete dentro de la pantalla.
pub fn abrir(e: Estado, tipo: Tipo, x: f64, y: f64) {
    e.menu.set(Some(Menu { tipo, x, y }));
    request_animation_frame(move || {
        let Some(el) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.query_selector(".ov-raiz .ov-menu").ok().flatten()) else {
            return;
        };
        let r = el.get_bounding_client_rect();
        let (ancho, alto) = e.tam.get_untracked();
        e.menu.update(|m| {
            if let Some(m) = m {
                m.x = m.x.min(ancho - r.width() - 8.0).max(8.0);
                m.y = m.y.min(alto - r.height() - 8.0).max(8.0);
            }
        });
    });
}

/// Una opción del menú (con casilla si `marca` es Some).
fn opcion(texto: String, marca: Option<bool>, sub: Option<String>, titulo: Option<String>, accion: impl Fn() + 'static) -> impl IntoView {
    view! {
        <button class="ov-mi" data-tip=titulo on:click=move |_| accion()>
            {marca.map(|m| view! { <span class="ov-mi-check" inner_html={if m { CHECK } else { "" }}></span> })}
            {texto}
            {sub.map(|s| view! { <span class="ov-mi-sub">{s}</span> })}
        </button>
    }
}

fn poner_equipo(e: Estado, clave: Option<String>) {
    e.opciones.update(|o| o.equipo = clave);
    e.fijado.set(None);
    e.menu.set(None);
    e.guardar();
    e.refrescar();
}

fn opciones_equipos(e: Estado) -> impl IntoView {
    let elegido = e.opciones.with_untracked(|o| o.equipo.clone());
    let equipos = e.vista.with_untracked(|v| v.as_ref().map(|v| v.teams.clone()).unwrap_or_default());
    let lista = equipos
        .into_iter()
        .map(|t| {
            let texto = if t.names.len() <= 3 {
                t.names.join(" · ")
            } else {
                format!("{} personajes ({}…)", t.names.len(), t.names.iter().take(2).cloned().collect::<Vec<_>>().join(", "))
            };
            let marca = elegido.as_deref() == Some(t.key.as_str());
            let sub = t.live.then(|| "en combate".to_string());
            let clave = t.key.clone();
            opcion(texto, Some(marca), sub, Some(t.names.join(", ")), move || poner_equipo(e, Some(clave.clone())))
        })
        .collect_view();
    view! {
        <div class="ov-mh">"Cuenta a seguir"</div>
        {opcion(
            "Todas las cuentas".into(),
            Some(elegido.is_none()),
            Some("sigue el último combate".into()),
            None,
            move || poner_equipo(e, None),
        )}
        {lista}
    }
}

fn principal(e: Estado) -> impl IntoView {
    let o = e.opciones.get_untracked();
    let editar = e.editar.get_untracked();
    let opacidades = [1.0, 0.85, 0.7]
        .into_iter()
        .map(|v: f64| {
            opcion(format!("Opacidad {}%", (v * 100.0).round()), Some((o.opacidad - v).abs() < 0.01), None, None, move || {
                e.opciones.update(|o| o.opacidad = v);
                e.menu.set(None);
                e.guardar();
            })
        })
        .collect_view();
    let pantallas = move || {
        let (x, y) = e.menu.with_untracked(|m| m.as_ref().map_or((0.0, 0.0), |m| (m.x, m.y)));
        spawn_local(async move {
            let lista = api::overlay::pantallas().await.unwrap_or_default();
            abrir(e, Tipo::Pantallas(lista), x, y);
        });
    };
    view! {
        {opcion(if editar { "Terminar de editar" } else { "Editar diseño" }.into(), None, None, None, move || e.poner_editar(!editar))}
        <div class="ov-ms"></div>
        {opciones_equipos(e)}
        <div class="ov-ms"></div>
        {opcion("Solo aliados".into(), Some(o.solo_aliados), None, None, move || {
            e.opciones.update(|o| o.solo_aliados = !o.solo_aliados);
            e.menu.set(None);
            e.guardar();
            e.refrescar();
        })}
        {opcion("Mostrar nombres".into(), Some(o.nombres), None, None, move || {
            e.opciones.update(|o| o.nombres = !o.nombres);
            e.menu.set(None);
            e.guardar();
        })}
        {opcion("Dejar pasar los clics al juego".into(), Some(o.paso), None, None, move || {
            e.opciones.update(|o| o.paso = !o.paso);
            e.menu.set(None);
            e.guardar();
        })}
        {opacidades}
        {opcion("Cambiar de pantalla…".into(), None, None, None, pantallas)}
        <div class="ov-ms"></div>
        {opcion("Abrir la app".into(), None, None, None, move || {
            e.menu.set(None);
            spawn_local(async move {
                if let Err(err) = api::overlay::mostrar_app().await {
                    avisar_error(format!("abrir la app: {err}"));
                }
            });
        })}
        {opcion("Cerrar Wakfu Companion".into(), None, None, None, move || {
            spawn_local(async move {
                if let Err(err) = api::overlay::salir().await {
                    avisar_error(format!("salir: {err}"));
                }
            });
        })}
    }
}

fn opciones_pantallas(e: Estado, lista: Vec<Pantalla>) -> impl IntoView {
    let items = lista
        .into_iter()
        .map(|p| {
            let texto = if p.nombre.is_empty() { "Pantalla".to_string() } else { p.nombre.clone() };
            let nombre = p.nombre.clone();
            opcion(texto, Some(p.actual), Some(format!("{}×{}", p.ancho, p.alto)), None, move || {
                let nombre = nombre.clone();
                e.opciones.update(|o| o.pantalla = Some(nombre.clone()));
                e.menu.set(None);
                e.guardar();
                spawn_local(async move {
                    if let Err(err) = api::overlay::usar_pantalla(&nombre).await {
                        avisar_error(format!("cambiar de pantalla: {err}"));
                    }
                });
                set_timeout(move || e.tam.set(super::tam_ventana()), Duration::from_millis(300));
            })
        })
        .collect_view();
    view! {
        <div class="ov-mh">"Pantalla del overlay"</div>
        {items}
    }
}

#[component]
pub fn VistaMenu(menu: Menu) -> impl IntoView {
    let e = estado();
    let contenido = match menu.tipo {
        Tipo::Equipos => opciones_equipos(e).into_any(),
        Tipo::Pantallas(lista) => opciones_pantallas(e, lista).into_any(),
        Tipo::Principal => principal(e).into_any(),
    };
    view! {
        <div class="ov-menu" style=format!("left:{}px;top:{}px", menu.x, menu.y)>
            {contenido}
        </div>
    }
}
