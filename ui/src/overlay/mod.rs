//! Overlay de combate: módulos sueltos sobre el juego, sin panel de fondo y con texto contorneado.
//!
//! Se abre con `index.html?vista=overlay` (`&editar=1` arranca editando el diseño). En un navegador
//! normal no hay back: con `&demo=1` dibuja datos de ejemplo ([`demo`]) y con `&assets=URL` saca las
//! imágenes y la letra de esa URL en vez de `wo://`.
//!
//! - [`Estado`]: lo que se ve y la disposición (señales);
//! - un archivo por módulo: [`combate`], [`monstruos`], [`medidor`], [`caza`], [`enemigos`], [`avisos`];
//! - [`edicion`]: marco de cada módulo, «Editar diseño», arrastrar y escalar;
//! - [`menu`]: menú del clic derecho y de equipos; [`ajustes`]: `overlay.json`; [`zonas`]: zonas clicables;
//! - [`pista`]: pistas al pasar el ratón (`data-tip`, nunca `title`).

mod ajustes;
mod avisos;
mod caza;
mod combate;
mod demo;
mod edicion;
mod enemigos;
mod formato;
mod medidor;
mod menu;
mod monstruos;
mod pista;
mod zonas;

use std::cell::OnceCell;
use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use wakfu_modelo::botin::Aviso;
use wakfu_modelo::combate::{View, ViewReq};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use crate::api;

pub use ajustes::{Modulo, Opciones};
pub use menu::Menu;

/// Los módulos del overlay, en el orden en que se dibujan.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Id {
    Combate,
    Monstruos,
    Medidor,
    Caza,
    Enemigos,
    Avisos,
}

/// Desde dónde se coloca un módulo (y hacia dónde crece al escalarlo).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ancla {
    Izquierda,
    /// `x` es el borde derecho
    Derecha,
    /// `x` es el centro
    Centro,
}

impl Id {
    pub const TODOS: [Id; 6] = [Id::Combate, Id::Monstruos, Id::Medidor, Id::Caza, Id::Enemigos, Id::Avisos];

    /// clave en `overlay.json` (`modules.<clave>`)
    pub fn clave(self) -> &'static str {
        match self {
            Id::Combate => "combate",
            Id::Monstruos => "monstruos",
            Id::Medidor => "medidor",
            Id::Caza => "caza",
            Id::Enemigos => "enemigos",
            Id::Avisos => "avisos",
        }
    }

    pub fn titulo(self) -> &'static str {
        match self {
            Id::Combate => "Combate",
            Id::Monstruos => "Daño de monstruos",
            Id::Medidor => "Medidor",
            Id::Caza => "Caza Modulox",
            Id::Enemigos => "Enemigos",
            Id::Avisos => "Avisos de botín",
        }
    }

    pub fn ancla(self) -> Ancla {
        match self {
            Id::Enemigos => Ancla::Derecha,
            Id::Avisos => Ancla::Centro,
            _ => Ancla::Izquierda,
        }
    }

    pub fn desde_clave(clave: &str) -> Option<Id> {
        Id::TODOS.into_iter().find(|id| id.clave() == clave)
    }

    pub fn i(self) -> usize {
        self as usize
    }
}

/// Un arrastre de módulo en curso (modo edición).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Arrastre {
    pub id: Id,
    pub sx: f64,
    pub sy: f64,
    pub ox: f64,
    pub oy: f64,
    pub movido: bool,
}

/// Todo el estado del overlay. Son señales (Copy): se pasa por contexto ([`estado`]).
#[derive(Clone, Copy)]
pub struct Estado {
    /// disposición de cada módulo, en el orden de [`Id::TODOS`]
    pub modulos: [RwSignal<Modulo>; 6],
    /// el resto de `overlay.json`
    pub opciones: RwSignal<Opciones>,
    pub editar: RwSignal<bool>,
    pub vista: RwSignal<Option<View>>,
    /// combate fijado con ‹ › (None = seguir el último)
    pub fijado: RwSignal<Option<u64>>,
    /// pestaña del medidor (orden de `TABS`)
    pub pestana: RwSignal<usize>,
    /// personaje con el detalle abierto en el medidor
    pub abierto: RwSignal<Option<String>>,
    /// enemigo elegido para la tarjeta grande
    pub enemigo: RwSignal<Option<String>>,
    pub menu: RwSignal<Option<Menu>>,
    pub arrastre: RwSignal<Option<Arrastre>>,
    /// Wakfu en primer plano (fuera de Wakfu no se dibuja nada salvo editando)
    pub juego: RwSignal<bool>,
    /// avisos de botín a la vista, el más nuevo primero
    pub avisos: RwSignal<Vec<Aviso>>,
    /// tamaño de la ventana (ancho, alto)
    pub tam: RwSignal<(f64, f64)>,
    ultimo_combate: StoredValue<Option<u64>>,
    ocupado: StoredValue<bool>,
    otra_vez: StoredValue<bool>,
    guardado: StoredValue<Option<TimeoutHandle>>,
}

impl Estado {
    fn nuevo() -> Estado {
        let tam = tam_ventana();
        let base = ajustes::por_defecto(tam.0);
        Estado {
            modulos: base.map(RwSignal::new),
            opciones: RwSignal::new(Opciones::default()),
            editar: RwSignal::new(false),
            vista: RwSignal::new(None),
            fijado: RwSignal::new(None),
            pestana: RwSignal::new(0),
            abierto: RwSignal::new(None),
            enemigo: RwSignal::new(None),
            menu: RwSignal::new(None),
            arrastre: RwSignal::new(None),
            juego: RwSignal::new(true),
            avisos: RwSignal::new(Vec::new()),
            tam: RwSignal::new(tam),
            ultimo_combate: StoredValue::new(None),
            ocupado: StoredValue::new(false),
            otra_vez: StoredValue::new(false),
            guardado: StoredValue::new(None),
        }
    }

    /// La ventana cambió de tamaño. Si al arrancar no tenía tamaño (ventana aún oculta), los módulos
    /// anclados a la derecha o al centro que siguen en su sitio por defecto pasan al del tamaño real.
    fn redimensionar(&self) {
        let antes = self.tam.get_untracked();
        let ahora = tam_ventana();
        if antes.0 < 100.0 && ahora.0 >= 100.0 {
            let (viejo, nuevo) = (ajustes::por_defecto(antes.0), ajustes::por_defecto(ahora.0));
            for id in [Id::Enemigos, Id::Avisos] {
                self.modulo(id).update(|m| {
                    if m.x == viejo[id.i()].x {
                        m.x = nuevo[id.i()].x;
                    }
                });
            }
        }
        self.tam.set(ahora);
    }

    pub fn modulo(&self, id: Id) -> RwSignal<Modulo> {
        self.modulos[id.i()]
    }

    /// Guarda `overlay.json` 300 ms después del último cambio.
    pub fn guardar(&self) {
        if let Some(h) = self.guardado.get_value() {
            h.clear();
        }
        let e = *self;
        let h = set_timeout_with_handle(
            move || {
                let json = ajustes::a_json(&e);
                if demo::activo() {
                    web_sys::console::log_1(&format!("demo: overlay.json = {json}").into());
                    return;
                }
                spawn_local(async move {
                    if let Err(err) = api::overlay::guardar_ajustes(&json).await {
                        avisar_error(format!("guardar ajustes: {err}"));
                    }
                });
            },
            Duration::from_millis(300),
        )
        .ok();
        self.guardado.set_value(h);
    }

    /// Entra o sale del modo «Editar diseño» (al salir se guarda).
    pub fn poner_editar(&self, on: bool) {
        self.editar.set(on);
        self.menu.set(None);
        if !on {
            self.guardar();
        }
    }

    /// Vuelve a pedir la vista (si ya hay una petición en marcha, otra al terminar).
    pub fn refrescar(&self) {
        let e = *self;
        if e.ocupado.get_value() {
            e.otra_vez.set_value(true);
            return;
        }
        e.ocupado.set_value(true);
        spawn_local(async move { e.bucle_refresco().await });
    }

    async fn bucle_refresco(self) {
        loop {
            let opciones = self.opciones.get_untracked();
            let req = ViewReq {
                equipo: opciones.equipo.clone(),
                combate: self.fijado.get_untracked(),
                actual: self.vista.with_untracked(|v| v.as_ref().and_then(|v| v.fight.as_ref()).map(|f| f.id)),
                // solo tu equipo: el daño de los monstruos no se enseña
                solo_aliados: true,
            };
            let res = if demo::activo() { Ok(demo::vista()) } else { api::combate::vista(&req).await };
            match res {
                Ok(v) => self.aplicar_vista(v),
                Err(err) => web_sys::console::error_1(&err.into()),
            }
            if self.otra_vez.get_value() {
                self.otra_vez.set_value(false);
                continue;
            }
            break;
        }
        self.ocupado.set_value(false);
    }

    fn aplicar_vista(&self, v: View) {
        if v.following {
            self.fijado.set(None);
        }
        if self.opciones.with_untracked(|o| o.equipo.is_some()) && v.team.is_none() {
            self.opciones.update(|o| o.equipo = None);
            self.guardar();
        }
        let id = v.fight.as_ref().map(|f| f.id);
        if id != self.ultimo_combate.get_value() {
            self.ultimo_combate.set_value(id);
            self.abierto.set(None);
            self.enemigo.set(None);
        }
        self.vista.set(Some(v));
    }

    /// ‹ › del módulo de combate: pasar del último vuelve a seguir el combate actual.
    pub fn paso_combate(&self, d: i64) {
        let Some((ids, actual)) = self.vista.with_untracked(|v| {
            v.as_ref().and_then(|v| v.fight.as_ref().map(|f| (v.ids.clone(), f.id)))
        }) else {
            return;
        };
        let i = ids.iter().position(|&x| x == actual).map(|i| i as i64).unwrap_or(-1);
        let j = i + d;
        if j < 0 {
            return;
        }
        self.fijado.set(if j as usize >= ids.len().saturating_sub(1) { None } else { ids.get(j as usize).copied() });
        self.refrescar();
    }

    /// A−/A+/rueda: escala entre 0,7 y 1,6 en pasos de 0,1.
    pub fn escalar(&self, id: Id, d: f64) {
        self.modulo(id).update(|m| m.scale = (((m.scale + d) * 10.0).round() / 10.0).clamp(0.7, 1.6));
        self.guardar();
    }
}

/// El estado del overlay (dentro de [`Overlay`]).
pub fn estado() -> Estado {
    expect_context::<Estado>()
}

/// URL de un archivo de assets/: `wo://` o la base de `&assets=` en el navegador (`trim`: recortar el borde transparente).
pub fn imagen(ruta: &str, trim: bool) -> String {
    let r: String = js_sys::encode_uri(ruta).into();
    let mut url = match base_assets() {
        Some(base) => format!("{base}{r}"),
        None => api::recurso(&r),
    };
    if trim {
        url.push_str("?trim");
    }
    url
}

thread_local! {
    static PARAMS: OnceCell<Vec<(String, String)>> = const { OnceCell::new() };
}

/// Un parámetro de la URL (`?vista=overlay&demo=1&assets=…`).
pub fn parametro(nombre: &str) -> Option<String> {
    PARAMS.with(|p| {
        p.get_or_init(|| {
            let q = web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default();
            q.trim_start_matches('?')
                .split('&')
                .filter(|s| !s.is_empty())
                .map(|par| {
                    let (k, v) = par.split_once('=').unwrap_or((par, ""));
                    let dec = |s: &str| js_sys::decode_uri_component(s).ok().map(String::from).unwrap_or_else(|| s.to_string());
                    (dec(k), dec(v))
                })
                .collect()
        })
        .iter()
        .find(|(k, _)| k == nombre)
        .map(|(_, v)| v.clone())
    })
}

fn base_assets() -> Option<String> {
    if api::hay_back() {
        return None;
    }
    parametro("assets").filter(|b| !b.is_empty()).map(|b| if b.ends_with('/') { b } else { format!("{b}/") })
}

pub fn tam_ventana() -> (f64, f64) {
    let w = web_sys::window();
    let ancho = w.as_ref().and_then(|w| w.inner_width().ok()).and_then(|v| v.as_f64()).unwrap_or(1280.0);
    let alto = w.as_ref().and_then(|w| w.inner_height().ok()).and_then(|v| v.as_f64()).unwrap_or(720.0);
    (ancho, alto)
}

/// Errores a la terminal del back (y a la consola).
pub fn avisar_error(msg: String) {
    web_sys::console::warn_1(&msg.clone().into());
    if api::hay_back() {
        api::registro(msg);
    }
}

/// Fondo transparente y letra Fredoka solo en esta vista.
fn preparar_pagina() {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else { return };
    if let Some(html) = doc.document_element() {
        let _ = html.class_list().add_1("vista-overlay");
    }
    if let Some(body) = doc.body() {
        let _ = body.class_list().add_1("vista-overlay");
    }
    let fuentes: String = [500, 600, 700]
        .iter()
        .map(|w| {
            let url = imagen(&format!("fonts/Fredoka-{w}.ttf"), false);
            format!("@font-face{{font-family:Fredoka;font-weight:{w};src:url({url}) format(\"truetype\")}}")
        })
        .collect();
    if let (Ok(estilo), Some(head)) = (doc.create_element("style"), doc.head()) {
        estilo.set_text_content(Some(&fuentes));
        let _ = head.append_child(&estilo);
    }
}

/// Errores de la página y pánicos → registro del back.
fn registrar_errores() {
    let Some(w) = web_sys::window() else { return };
    let al_error = Closure::<dyn FnMut(web_sys::ErrorEvent)>::new(|e: web_sys::ErrorEvent| {
        avisar_error(format!("{} ({}:{})", e.message(), e.filename(), e.lineno()));
    });
    let _ = w.add_event_listener_with_callback("error", al_error.as_ref().unchecked_ref());
    al_error.forget();
    let al_rechazo = Closure::<dyn FnMut(web_sys::PromiseRejectionEvent)>::new(|e: web_sys::PromiseRejectionEvent| {
        let r = e.reason();
        avisar_error(r.as_string().unwrap_or_else(|| format!("{r:?}")));
    });
    let _ = w.add_event_listener_with_callback("unhandledrejection", al_rechazo.as_ref().unchecked_ref());
    al_rechazo.forget();
    let anterior = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        avisar_error(format!("pánico: {info}"));
        anterior(info);
    }));
}

/// Arranque: ajustes guardados, ¿en juego?, eventos, primera vista y la línea «lista: …».
async fn arrancar(e: Estado) {
    match api::overlay::ajustes().await {
        Ok(Some(txt)) => ajustes::cargar(&e, &txt),
        Ok(None) => {}
        Err(err) if api::hay_back() => avisar_error(format!("leer ajustes: {err}")),
        Err(_) => {}
    }
    if parametro("editar").is_some() {
        e.editar.set(true);
    }
    let juego = if api::hay_back() { api::overlay::en_juego().await.unwrap_or(true) } else { true };
    e.juego.set(juego);

    api::overlay::al_cambiar_juego(move |j| e.juego.set(j));
    api::combate::al_cambiar(move |_| e.refrescar());
    api::overlay::al_elegir_menu(move |id| match id.as_str() {
        "editar" => e.poner_editar(!e.editar.get_untracked()),
        "paso" => {
            e.opciones.update(|o| o.paso = !o.paso);
            e.guardar();
        }
        _ => {}
    });
    api::overlay::al_cambiar_pantalla(move |nombre| {
        e.opciones.update(|o| o.pantalla = Some(nombre));
        e.guardar();
        set_timeout(move || e.tam.set(tam_ventana()), Duration::from_millis(300));
    });
    api::botin::al_avisar(move |aviso| avisos::mostrar(e, aviso));
    if demo::activo() {
        for a in demo::avisos().into_iter().rev() {
            avisos::mostrar(e, a);
        }
    }

    if !e.ocupado.get_value() {
        e.ocupado.set_value(true);
        e.bucle_refresco().await;
    }
    let letra = esperar_letra().await;
    let (ancho, alto) = tam_ventana();
    let combate = e.vista.with_untracked(|v| {
        v.as_ref()
            .and_then(|v| v.fight.as_ref())
            .map(|f| format!("combate {}/{} con {} filas", f.n, f.total, f.tabs.first().map_or(0, |t| t.len())))
            .unwrap_or_else(|| "sin combates".into())
    });
    let equipos = e.vista.with_untracked(|v| v.as_ref().map_or(0, |v| v.teams.len()));
    let msg = format!(
        "lista: {}×{}, letra {}, {combate}, {equipos} equipos",
        ancho as i64,
        alto as i64,
        if letra { "Fredoka" } else { "del sistema" }
    );
    web_sys::console::info_1(&msg.clone().into());
    if api::hay_back() {
        api::registro(msg);
    }
}

/// Espera a la letra (como mucho 3 s) y dice si Fredoka está cargada.
async fn esperar_letra() -> bool {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else { return false };
    let fuentes = doc.fonts();
    if let Ok(lista) = fuentes.ready() {
        let espera = js_sys::Promise::new(&mut |res, _| {
            if let Some(w) = web_sys::window() {
                let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&res, 3000);
            }
        });
        let _ = wasm_bindgen_futures::JsFuture::from(js_sys::Promise::race(&js_sys::Array::of2(&lista, &espera))).await;
    }
    fuentes.check("600 14px Fredoka").unwrap_or(false)
}

/// Raíz del overlay.
#[component]
pub fn Overlay() -> impl IntoView {
    preparar_pagina();
    registrar_errores();
    let e = Estado::nuevo();
    provide_context(e);

    let al_redimensionar = window_event_listener(leptos::ev::resize, move |_| e.redimensionar());
    on_cleanup(move || al_redimensionar.remove());

    // fuera de Wakfu no se dibuja nada (salvo editando el diseño)
    let dibujar = Memo::new(move |_| e.juego.get() || e.editar.get());
    let pista = pista::nueva();
    Effect::new(move |_| {
        if !dibujar.get() {
            e.menu.set(None);
            pista::quitar(pista);
        }
    });
    zonas::vigilar(e);
    spawn_local(arrancar(e));

    view! {
        <div
            class="ov-raiz"
            id="stage"
            on:click=move |ev| edicion::al_clic(e, ev)
            on:contextmenu=move |ev| edicion::al_menu_contextual(e, ev)
            on:pointerover=move |ev| pista::al_entrar(pista, ev)
            on:pointerleave=move |_| pista::quitar(pista)
            on:pointerdown=move |ev| {
                pista::quitar(pista);
                edicion::al_pulsar(e, ev)
            }
            on:pointermove=move |ev| edicion::al_mover(e, ev)
            on:pointerup=move |ev| edicion::al_soltar(e, ev)
            on:wheel=move |ev| edicion::al_rueda(e, ev)
        >
            <Show when=move || dibujar.get()>
                <Show when=move || e.editar.get()>
                    <div class="ov-dim"></div>
                </Show>
                {Id::TODOS.map(|id| view! { <edicion::Marco id=id /> }).collect_view()}
                <Show when=move || e.editar.get()>
                    <edicion::Herramientas />
                </Show>
                {move || e.menu.get().map(|m| view! { <menu::VistaMenu menu=m /> })}
                <pista::VistaPista pista=pista />
            </Show>
        </div>
    }
}
