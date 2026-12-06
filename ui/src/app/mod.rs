//! Marco de la app: barra lateral (marca, secciones con contadores y la nota de guardado) y el
//! contenido de la pantalla elegida. La pantalla va en el `#` de la URL (`#mazmorras`), como antes.

pub mod datos;
pub mod demo;
mod franja;

use leptos::prelude::*;

use crate::comun::{ico, Icon, ZonaAvisos};
use crate::features;
use datos::{Datos, Estado};
use franja::FranjaOverlay;

/// Pantallas de la app, en el orden de la barra lateral.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pantalla {
    Combates,
    Personajes,
    Builds,
    Equipos,
    Mazmorras,
    Misiones,
    Lagrimas,
    Avisos,
}

impl Pantalla {
    pub const TODAS: [Pantalla; 8] = [
        Pantalla::Combates,
        Pantalla::Personajes,
        Pantalla::Builds,
        Pantalla::Equipos,
        Pantalla::Mazmorras,
        Pantalla::Misiones,
        Pantalla::Lagrimas,
        Pantalla::Avisos,
    ];

    /// La barra lateral agrupada por intención: lo que pasa ahora, tu roster y tu progreso.
    pub const GRUPOS: [(&'static str, &'static [Pantalla]); 3] = [
        ("En vivo", &[Pantalla::Combates, Pantalla::Avisos]),
        ("Roster", &[Pantalla::Personajes, Pantalla::Builds, Pantalla::Equipos]),
        ("Progreso", &[Pantalla::Mazmorras, Pantalla::Misiones, Pantalla::Lagrimas]),
    ];

    pub fn titulo(self) -> &'static str {
        match self {
            Pantalla::Combates => "Combates",
            Pantalla::Personajes => "Personajes",
            Pantalla::Builds => "Builds y combos",
            Pantalla::Equipos => "Equipos y amigos",
            Pantalla::Mazmorras => "Mazmorras",
            Pantalla::Misiones => "Misiones",
            Pantalla::Lagrimas => "Lágrimas",
            Pantalla::Avisos => "Avisos de botín",
        }
    }

    /// Lo que va en el `#` de la URL (los mismos que la app anterior).
    pub fn clave(self) -> &'static str {
        match self {
            Pantalla::Combates => "combates",
            Pantalla::Personajes => "personajes",
            Pantalla::Builds => "builds",
            Pantalla::Equipos => "grupos",
            Pantalla::Mazmorras => "mazmorras",
            Pantalla::Misiones => "misiones",
            Pantalla::Lagrimas => "lagrimas",
            Pantalla::Avisos => "avisos",
        }
    }

    fn icono(self) -> &'static str {
        match self {
            Pantalla::Combates => ico::COMBATES,
            Pantalla::Personajes => ico::PERSONAJES,
            Pantalla::Builds => ico::BUILDS,
            Pantalla::Equipos => ico::EQUIPOS,
            Pantalla::Mazmorras => ico::MAZMORRAS,
            Pantalla::Misiones => ico::MISIONES,
            Pantalla::Lagrimas => ico::LAGRIMAS,
            Pantalla::Avisos => ico::AVISOS,
        }
    }

    /// La pantalla del `#` actual (Personajes si no hay o no se conoce).
    fn de_la_url() -> Pantalla {
        let h = web_sys::window().and_then(|w| w.location().hash().ok()).unwrap_or_default();
        let h = h.trim_start_matches('#');
        Pantalla::TODAS.into_iter().find(|p| p.clave() == h).unwrap_or(Pantalla::Personajes)
    }

    /// Contador de la barra lateral.
    fn contador(self, d: &Datos) -> String {
        let n = |x: usize| if x == 0 { String::new() } else { x.to_string() };
        match self {
            Pantalla::Combates => n(d.combates.with(Vec::len)),
            Pantalla::Personajes => format!("{}/12", d.personajes.with(Vec::len)),
            Pantalla::Builds => n(d.builds.with(Vec::len)),
            Pantalla::Equipos => n(d.equipos.with(Vec::len)),
            Pantalla::Mazmorras => n(d.pasadas.with(Vec::len)),
            Pantalla::Misiones => n(d.misiones.with(Vec::len)),
            Pantalla::Lagrimas => String::new(),
            Pantalla::Avisos => n(d.avisos.with(|l| l.iter().filter(|a| !a.visto).count())),
        }
    }
}

#[component]
pub fn App() -> impl IntoView {
    let d = Datos::iniciar();
    demo::fuentes_de_prueba();
    let pantalla = RwSignal::new(Pantalla::de_la_url());
    let _escucha = window_event_listener_untyped("hashchange", move |_| pantalla.set(Pantalla::de_la_url()));
    let estado = d.estado;

    let enlace = move |p: Pantalla| {
        let avisos = p == Pantalla::Avisos;
        view! {
            <a href=format!("#{}", p.clave()) aria-current=move || (pantalla.get() == p).then_some("page")>
                <Icon d=p.icono() size=19 w=2.0 />
                {p.titulo()}
                <span class="count num" class:alerta=avisos>
                    {move || p.contador(&d)}
                </span>
            </a>
        }
    };
    let grupos = Pantalla::GRUPOS
        .into_iter()
        .map(|(nombre, pantallas)| {
            view! {
                <div class="nav-grupo">
                    <span class="nav-label">{nombre}</span>
                    <div class="nav">{pantallas.iter().copied().map(enlace).collect_view()}</div>
                </div>
            }
        })
        .collect_view();

    view! {
        <div class="app">
            <nav class="side" aria-label="Secciones">
                <div class="brand">
                    <span class="brand-mark">
                        <svg
                            viewBox="0 0 24 24"
                            width="17"
                            height="17"
                            fill="none"
                            stroke="#032A26"
                            stroke-width="2.6"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            aria-hidden="true"
                        >
                            <path d=ico::SWORD />
                        </svg>
                    </span>
                    <div>
                        <b>"Wakfu Companion"</b>
                        <small>"Tu capa sobre Wakfu"</small>
                    </div>
                </div>
                {grupos}
                <div class="side-foot">
                    <strong>
                        <span class="dot" class:off=move || estado.get() != Estado::Activo></span>
                        {move || match estado.get() {
                            Estado::Activo => "Guardado activo",
                            Estado::Conectando => "Conectando…",
                            Estado::Demo => "Modo demostración",
                            Estado::SinBack | Estado::Error => "Sin guardado",
                        }}
                    </strong>
                    <span>"Al juego no se le escribe nada: los combates salen de leer wakfu.log y tus notas se guardan aquí."</span>
                </div>
            </nav>
            <main class="main">
                <FranjaOverlay />
                {move || {
                    let texto = match estado.get() {
                        Estado::Demo => "Modo demostración: son datos de ejemplo y los cambios se pierden al recargar.",
                        Estado::SinBack => "Esta página necesita la app de escritorio Wakfu Companion: aquí no hay datos ni guardado.",
                        Estado::Error => "No se pudieron leer tus datos. Cierra y vuelve a abrir la app.",
                        _ => return None,
                    };
                    Some(view! { <div class="banner"><span class="dot off"></span>{texto}</div> })
                }}
                {move || match pantalla.get() {
                    Pantalla::Combates => features::combates::Vista().into_any(),
                    Pantalla::Personajes => features::personajes::Vista().into_any(),
                    Pantalla::Builds => features::builds::Vista().into_any(),
                    Pantalla::Equipos => features::equipos::Vista().into_any(),
                    Pantalla::Mazmorras => features::mazmorras::Vista().into_any(),
                    Pantalla::Misiones => features::misiones::Vista().into_any(),
                    Pantalla::Lagrimas => features::lagrimas::Vista().into_any(),
                    Pantalla::Avisos => features::avisos::Vista().into_any(),
                }}
            </main>
            <ZonaAvisos />
        </div>
    }
}
