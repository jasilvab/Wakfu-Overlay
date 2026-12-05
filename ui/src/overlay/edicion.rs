//! Marco de cada módulo y modo «Editar diseño»: barra A−/A+/ocultar, barra de herramientas,
//! arrastrar, rueda para escalar y los eventos de ratón de la raíz.

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, MouseEvent, PointerEvent, WheelEvent};

use super::{ajustes, avisos, caza, combate, enemigos, estado, medidor, monstruos, Ancla, Arrastre, Estado, Id};

pub const GRIP: &str = r#"<svg width="8" height="12" viewBox="0 0 8 12" fill="currentColor" aria-hidden="true"><circle cx="2" cy="2" r="1.2"/><circle cx="6" cy="2" r="1.2"/><circle cx="2" cy="6" r="1.2"/><circle cx="6" cy="6" r="1.2"/><circle cx="2" cy="10" r="1.2"/><circle cx="6" cy="10" r="1.2"/></svg>"#;
pub const OJO_TACHADO: &str = r#"<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M3 3l18 18"/><path d="M10.6 5.1A10 10 0 0 1 12 5c6 0 9.5 7 9.5 7a17 17 0 0 1-3 3.8M6.2 6.3A17 17 0 0 0 2.5 12S6 19 12 19a9.6 9.6 0 0 0 4.4-1"/></svg>"#;
pub const CHECK: &str = r#"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 12l5 5L20 7"/></svg>"#;

/// Etiqueta morada de un módulo (con el asa de arrastre al editar).
#[component]
pub fn Etiqueta(#[prop(into)] texto: Signal<String>) -> impl IntoView {
    let e = estado();
    view! {
        <span class="ov-tag">
            <Show when=move || e.editar.get()>
                <span class="ov-grip" inner_html=GRIP></span>
            </Show>
            {move || texto.get()}
        </span>
    }
}

/// Posición limitada a la ventana (x, y).
pub fn limitar(id: Id, x: f64, y: f64, (ancho, alto): (f64, f64)) -> (f64, f64) {
    let x = match id.ancla() {
        Ancla::Izquierda => x.min(ancho - 60.0).max(0.0),
        Ancla::Derecha => x.min(ancho).max(80.0),
        Ancla::Centro => x.min(ancho - 60.0).max(60.0),
    };
    (x, y.min(alto - 40.0).max(0.0))
}

/// Un módulo colocado en la pantalla (con su barra de edición).
#[component]
pub fn Marco(id: Id) -> impl IntoView {
    let e = estado();
    let m = e.modulo(id);
    let visible = move || m.with(|m| m.show) && (id != Id::Avisos || e.editar.get() || e.avisos.with(|a| !a.is_empty()));
    let clase = move || {
        let mut c = String::from("ov-mod");
        match id.ancla() {
            Ancla::Derecha => c.push_str(" ov-right"),
            Ancla::Centro => c.push_str(" ov-centro"),
            Ancla::Izquierda => {}
        }
        if e.editar.get() {
            c.push_str(" ov-mod-edit");
        }
        if e.arrastre.with(|a| a.is_some_and(|a| a.id == id)) {
            c.push_str(" ov-mod-drag");
        }
        c
    };
    let estilo = move || {
        let md = m.get();
        let tam = e.tam.get();
        let (x, y) = limitar(id, md.x, md.y, tam);
        let opacidad = if e.editar.get() { 1.0 } else { e.opciones.with(|o| o.opacidad) };
        let (pos, escala) = match id.ancla() {
            Ancla::Izquierda => (format!("left:{x}px"), format!("scale({})", md.scale)),
            Ancla::Derecha => (format!("right:{}px", tam.0 - x), format!("scale({})", md.scale)),
            Ancla::Centro => (format!("left:{x}px"), format!("translateX(-50%) scale({})", md.scale)),
        };
        format!("{pos};top:{y}px;transform:{escala};opacity:{opacidad}")
    };
    view! {
        <Show when=visible>
            <div class=clase style=estilo data-mod=id.clave()>
                <Show when=move || e.editar.get()>
                    <BarraModulo id=id />
                </Show>
                {cuerpo(id)}
            </div>
        </Show>
    }
}

fn cuerpo(id: Id) -> AnyView {
    match id {
        Id::Combate => view! { <combate::Combate /> }.into_any(),
        Id::Monstruos => view! { <monstruos::Monstruos /> }.into_any(),
        Id::Medidor => view! { <medidor::Medidor /> }.into_any(),
        Id::Caza => view! { <caza::Caza /> }.into_any(),
        Id::Enemigos => view! { <enemigos::Enemigos /> }.into_any(),
        Id::Avisos => view! { <avisos::Avisos /> }.into_any(),
    }
}

/// Barra encima de cada módulo al editar: título, A−, A+ y ocultar.
#[component]
fn BarraModulo(id: Id) -> impl IntoView {
    let e = estado();
    view! {
        <div class="ov-edit-bar">
            <span>{id.titulo()}</span>
            <button class="ov-eb-btn" aria-label="Más pequeño" on:click=move |_| e.escalar(id, -0.1)>
                "A−"
            </button>
            <button class="ov-eb-btn" aria-label="Más grande" on:click=move |_| e.escalar(id, 0.1)>
                "A+"
            </button>
            <button
                class="ov-eb-btn"
                aria-label="Ocultar módulo"
                inner_html=OJO_TACHADO
                on:click=move |_| {
                    e.modulo(id).update(|m| m.show = false);
                    e.guardar();
                }
            ></button>
        </div>
    }
}

/// Barra de herramientas de «Editar diseño» (abajo, en el centro) y la pista de encima.
#[component]
pub fn Herramientas() -> impl IntoView {
    let e = estado();
    let chips = Id::TODOS
        .map(|id| {
            let m = e.modulo(id);
            let on = move || m.with(|m| m.show);
            view! {
                <button
                    class=move || if on() { "ov-tb-chip ov-tb-chip-on" } else { "ov-tb-chip" }
                    aria-pressed=move || on().to_string()
                    on:click=move |_| {
                        m.update(|m| m.show = !m.show);
                        e.guardar();
                    }
                >
                    {move || on().then(|| view! { <span class="ov-check" inner_html=CHECK></span> })}
                    {id.titulo()}
                </button>
            }
        })
        .collect_view();
    let restablecer = move |_| {
        let base = ajustes::por_defecto(e.tam.get_untracked().0);
        for id in Id::TODOS {
            e.modulo(id).set(base[id.i()]);
        }
        e.guardar();
    };
    view! {
        <div class="ov-hint">"Arrastra cada módulo · rueda del ratón para cambiar el tamaño · clic derecho para más opciones"</div>
        <div class="ov-toolbar">
            <span class="ov-tb-title">"Editar diseño"</span>
            <span class="ov-tb-sep"></span>
            {chips}
            <span class="ov-tb-sep"></span>
            <button class="ov-tb-btn" on:click=restablecer>
                "Restablecer"
            </button>
            <button class="ov-tb-btn ov-tb-main" on:click=move |_| e.poner_editar(false)>
                "Listo, fijar"
            </button>
        </div>
    }
}

// ── eventos de la raíz ───────────────────────────────────────────────────────

fn elemento(ev: &web_sys::Event) -> Option<Element> {
    ev.target().and_then(|t| t.dyn_into::<Element>().ok())
}

fn dentro(el: &Element, selector: &str) -> bool {
    el.closest(selector).ok().flatten().is_some()
}

/// Clic fuera del menú: lo cierra (salvo el botón que abre el de equipos).
pub fn al_clic(e: Estado, ev: MouseEvent) {
    let Some(el) = elemento(&ev) else { return };
    if e.menu.with_untracked(|m| m.is_some()) && !dentro(&el, ".ov-menu") && !dentro(&el, ".ov-team") {
        e.menu.set(None);
    }
}

/// Clic derecho sobre un módulo (o en cualquier parte editando): menú principal.
pub fn al_menu_contextual(e: Estado, ev: MouseEvent) {
    ev.prevent_default();
    let Some(el) = elemento(&ev) else { return };
    if e.editar.get_untracked() || dentro(&el, ".ov-mod") {
        super::menu::abrir(e, super::menu::Tipo::Principal, ev.client_x() as f64, ev.client_y() as f64);
    }
}

pub fn al_pulsar(e: Estado, ev: PointerEvent) {
    if !e.editar.get_untracked() || ev.button() != 0 {
        return;
    }
    let Some(el) = elemento(&ev) else { return };
    if dentro(&el, "button, .ov-menu, .ov-toolbar") {
        return;
    }
    let Some(id) = el.closest(".ov-mod").ok().flatten().and_then(|m| m.get_attribute("data-mod")).and_then(|c| Id::desde_clave(&c)) else {
        return;
    };
    let m = e.modulo(id).get_untracked();
    let (ox, oy) = limitar(id, m.x, m.y, e.tam.get_untracked());
    e.arrastre.set(Some(Arrastre { id, sx: ev.client_x() as f64, sy: ev.client_y() as f64, ox, oy, movido: false }));
    if let Some(raiz) = ev.current_target().and_then(|t| t.dyn_into::<Element>().ok()) {
        let _ = raiz.set_pointer_capture(ev.pointer_id());
    }
}

pub fn al_mover(e: Estado, ev: PointerEvent) {
    let Some(a) = e.arrastre.get_untracked() else { return };
    let dx = ev.client_x() as f64 - a.sx;
    let dy = ev.client_y() as f64 - a.sy;
    if !a.movido && dx.abs() + dy.abs() > 3.0 {
        e.arrastre.update_untracked(|a| {
            if let Some(a) = a {
                a.movido = true;
            }
        });
    }
    e.modulo(a.id).update(|m| {
        m.x = (a.ox + dx).round();
        m.y = (a.oy + dy).round();
    });
}

pub fn al_soltar(e: Estado, _ev: PointerEvent) {
    let Some(a) = e.arrastre.get_untracked() else { return };
    let tam = e.tam.get_untracked();
    e.modulo(a.id).update(|m| (m.x, m.y) = limitar(a.id, m.x, m.y, tam));
    if a.movido {
        e.guardar();
    }
    // después del clic que sigue al soltar
    set_timeout(move || e.arrastre.set(None), std::time::Duration::ZERO);
}

pub fn al_rueda(e: Estado, ev: WheelEvent) {
    if !e.editar.get_untracked() {
        return;
    }
    let Some(id) =
        elemento(&ev).and_then(|el| el.closest(".ov-mod").ok().flatten()).and_then(|m| m.get_attribute("data-mod")).and_then(|c| Id::desde_clave(&c))
    else {
        return;
    };
    ev.prevent_default();
    e.escalar(id, if ev.delta_y() < 0.0 { 0.1 } else { -0.1 });
}
