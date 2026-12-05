//! Plan de farmeo: las piezas de unas builds agrupadas por dónde se consiguen (mazmorra, jefes sin
//! mazmorra reconocida, fabricación, fragmentos u otros), con lo que ya tienes tachado.
//!
//! El origen de cada pieza viene de Wakfuli (`obtencion`: `how`, `mobs` por método y `frag`); un
//! monstruo se asigna a una mazmorra por sus jefes anotados o por la familia, y los jefes sin
//! reconocer se deducen de los otros monstruos del mismo objeto. Igual que la app anterior.

use std::collections::HashMap;

use leptos::prelude::*;
use serde_json::{json, Value};
use wakfu_modelo::almacen::{Mazmorra, FRANJAS_MODULOX};
use wakfu_modelo::builds::Build;

use crate::app::datos::datos;
use crate::comun::{franja_modulox, ico, lanzar, norm, rareza, Icon};
use crate::features::mazmorras::comun::OpcionesMazmorra;
use crate::features::mazmorras::farmeo::mazmorra_de;

/// Rarezas que solo caen desde la estasis 3.
const RAREZAS_ESTASIS: [&str; 3] = ["LEGENDARY", "EPIC", "RELIC"];

/// Una pieza (o sublimación) de una build.
#[derive(Clone)]
struct Entrada {
    build_id: String,
    build: String,
    indice: usize,
    sublimacion: bool,
    nombre: String,
    nivel: Option<u32>,
    rareza: String,
    tengo: bool,
    /// métodos de obtención ("boss", "crafting"…)
    metodos: Vec<String>,
    /// (método, monstruo)
    monstruos: Vec<(String, String)>,
    /// fragmentos: (nombre, cantidad)
    fragmentos: Vec<(String, Option<u64>)>,
}

fn entradas(b: &Build) -> Vec<Entrada> {
    let leer = |o: Option<&Value>| {
        let metodos: Vec<String> = o.and_then(|o| o.get("how")).and_then(Value::as_array).map(|l| l.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
        let mut monstruos = Vec::new();
        if let Some(m) = o.and_then(|o| o.get("mobs")).and_then(Value::as_object) {
            for (k, l) in m {
                for n in l.as_array().into_iter().flatten().filter_map(Value::as_str) {
                    if !monstruos.iter().any(|(_, x): &(String, String)| x == n) {
                        monstruos.push((k.clone(), n.to_string()));
                    }
                }
            }
        }
        let fragmentos = o
            .and_then(|o| o.get("frag"))
            .and_then(Value::as_array)
            .map(|l| l.iter().map(|f| (f.get("name").and_then(Value::as_str).unwrap_or("?").to_string(), f.get("qty").and_then(Value::as_u64))).collect())
            .unwrap_or_default();
        (metodos, monstruos, fragmentos)
    };
    let mut v = Vec::new();
    for (i, p) in b.piezas.iter().enumerate() {
        let (metodos, monstruos, fragmentos) = leer(p.obtencion.as_ref());
        v.push(Entrada {
            build_id: b.id.clone(),
            build: b.nombre.clone(),
            indice: i,
            sublimacion: false,
            nombre: p.nombre.clone(),
            nivel: p.nivel,
            rareza: p.rareza.clone(),
            tengo: p.tengo,
            metodos,
            monstruos,
            fragmentos,
        });
    }
    for (i, s) in b.sublimaciones.iter().enumerate() {
        let (metodos, monstruos, fragmentos) = leer(s.obtencion.as_ref());
        v.push(Entrada {
            build_id: b.id.clone(),
            build: b.nombre.clone(),
            indice: i,
            sublimacion: true,
            nombre: s.nombre.clone(),
            nivel: None,
            rareza: s.rareza.clone(),
            tengo: s.tengo,
            metodos,
            monstruos,
            fragmentos,
        });
    }
    v
}

fn nombre_metodo(m: &str) -> &str {
    match m {
        "boss" => "Jefe",
        "dominant_monsters" => "Dominantes",
        "monsters" => "Monstruos",
        "ultimate_boss" => "Jefe definitivo",
        "crafting" => "Fabricación",
        "fragments" => "Fragmentos",
        "other" => "Otro",
        "archmonster" => "Archimonstruo",
        "chest" => "Cofre",
        "quest" => "Misión",
        "shop" => "Tienda",
        "pvp" => "JcJ",
        otro => otro,
    }
}

#[derive(Default)]
struct Indice {
    /// mazmorra → (monstruos que la reconocen (método, nombre), entradas con alternativas)
    por_mazmorra: Vec<(Mazmorra, Vec<(String, String, bool)>, Vec<(Entrada, Vec<String>)>)>,
    /// jefe sin mazmorra → (método, entradas)
    sueltos: Vec<(String, String, Vec<Entrada>)>,
    fabricar: Vec<Entrada>,
    fragmentos: Vec<Entrada>,
    otros: Vec<Entrada>,
}

fn indexar(builds: &[Build], mazmorras: &[Mazmorra]) -> Indice {
    let todas: Vec<Entrada> = builds.iter().flat_map(entradas).collect();
    // jefes desconocidos que salen junto a monstruos de una sola mazmorra
    let mut aprendidos: HashMap<String, Mazmorra> = HashMap::new();
    for e in &todas {
        let mut halladas: Vec<&Mazmorra> = Vec::new();
        let mut sueltos = Vec::new();
        for (_, m) in &e.monstruos {
            match mazmorra_de(m, e.nivel, mazmorras) {
                Some(d) if !halladas.iter().any(|x| x.id == d.id) => halladas.push(d),
                Some(_) => {}
                None => sueltos.push(norm(m)),
            }
        }
        if let [d] = halladas[..] {
            for s in sueltos {
                aprendidos.entry(s).or_insert_with(|| d.clone());
            }
        }
    }
    let mut ix = Indice::default();
    for e in todas {
        let mut sitios: Vec<(Mazmorra, Vec<(String, String, bool)>)> = Vec::new();
        let mut sin_sitio: Vec<(String, String)> = Vec::new();
        for (k, m) in &e.monstruos {
            let (d, deducido) = match mazmorra_de(m, e.nivel, mazmorras) {
                Some(d) => (Some(d.clone()), false),
                None => (aprendidos.get(&norm(m)).cloned(), true),
            };
            match d {
                Some(d) => match sitios.iter_mut().find(|s| s.0.id == d.id) {
                    Some(s) => s.1.push((k.clone(), m.clone(), deducido)),
                    None => sitios.push((d, vec![(k.clone(), m.clone(), deducido)])),
                },
                None => sin_sitio.push((k.clone(), m.clone())),
            }
        }
        let alternativas: Vec<String> = e.metodos.iter().filter(|h| *h == "crafting" || *h == "fragments").cloned().collect();
        if !sitios.is_empty() {
            for (d, mobs) in sitios {
                match ix.por_mazmorra.iter_mut().find(|g| g.0.id == d.id) {
                    Some(g) => {
                        for m in mobs {
                            if !g.1.iter().any(|x| x.1 == m.1) {
                                g.1.push(m);
                            }
                        }
                        g.2.push((e.clone(), alternativas.clone()));
                    }
                    None => ix.por_mazmorra.push((d, mobs, vec![(e.clone(), alternativas.clone())])),
                }
            }
        } else if let Some((k, m)) = sin_sitio.iter().find(|(k, _)| k == "boss" || k == "ultimate_boss").or(sin_sitio.first()) {
            match ix.sueltos.iter_mut().find(|g| &g.0 == m) {
                Some(g) => g.2.push(e.clone()),
                None => ix.sueltos.push((m.clone(), k.clone(), vec![e.clone()])),
            }
        } else if e.metodos.iter().any(|h| h == "crafting") {
            ix.fabricar.push(e);
        } else if e.metodos.iter().any(|h| h == "fragments") || !e.fragmentos.is_empty() {
            ix.fragmentos.push(e);
        } else {
            ix.otros.push(e);
        }
    }
    ix
}

fn pieza(e: Entrada, con_build: bool, extra: Option<String>) -> impl IntoView {
    let d = datos();
    let (nr, cr) = rareza(&e.rareza);
    let mut etiquetas: Vec<String> = Vec::new();
    if e.sublimacion {
        etiquetas.push("sublimación".into());
    }
    if con_build {
        etiquetas.push(e.build.clone());
    }
    if let Some(x) = extra.filter(|x| !x.is_empty()) {
        etiquetas.push(x);
    }
    let titulo = format!("{}{}", if nr.is_empty() { String::new() } else { format!("{nr} · ") }, if e.tengo { "La tienes. Toca para desmarcar." } else { "Toca cuando la consigas." });
    let t = e.tengo;
    let (bid, i, sub) = (e.build_id.clone(), e.indice, e.sublimacion);
    view! {
        <button
            class=if t { "piece have" } else { "piece" }
            style=format!("--r:{cr}")
            aria-pressed=t.to_string()
            title=titulo
            on:click=move |_| {
                let bid = bid.clone();
                lanzar(async move { d.pieza_tengo(&bid, i, sub, !t).await.map(|_| ()) })
            }
        >
            {if t { view! { <Icon d=ico::CHECK size=12 w=3.0 /> }.into_any() } else { view! { <i class="rdot"></i> }.into_any() }}
            <span>{e.nombre.clone()}</span>
            {etiquetas.into_iter().map(|t| view! { <small>{t}</small> }).collect_view()}
        </button>
    }
}

fn alternativas_texto(a: &[String]) -> Option<String> {
    (!a.is_empty()).then(|| format!("o {}", a.iter().map(|x| if x == "crafting" { "fabricar" } else { "fragmentos" }).collect::<Vec<_>>().join(" / ")))
}

#[component]
pub fn PlanFarmeo(builds: Vec<Build>, #[prop(optional)] con_build: bool) -> impl IntoView {
    let d = datos();
    let solo_faltan = RwSignal::new(true);
    let builds = StoredValue::new(builds);

    let asignar = move |jefe: String, mid: String| {
        if mid.is_empty() {
            return;
        }
        let m = d.mazmorras.with_untracked(|l| l.iter().find(|x| x.id == mid).cloned());
        if let Some(m) = m {
            let mut jefes = m.jefes.clone();
            if !jefes.iter().any(|j| norm(j) == norm(&jefe)) {
                jefes.push(jefe);
            }
            lanzar(async move { d.actualizar::<Mazmorra>(&m.id, json!({ "jefes": jefes })).await.map(|_| ()) });
        }
    };

    let cuerpo = move || {
        let solo = solo_faltan.get();
        // las piezas al día (la lista de builds puede ser de antes de marcar una)
        let ids: Vec<String> = builds.with_value(|l| l.iter().map(|b| b.id.clone()).collect());
        let actuales: Vec<Build> = d.builds.with(|l| l.iter().filter(|b| ids.contains(&b.id)).cloned().collect());
        let actuales = if actuales.is_empty() { builds.get_value() } else { actuales };
        let ix = d.mazmorras.with(|m| indexar(&actuales, m));
        let sin_origen = actuales.iter().all(|b| b.piezas.iter().all(|p| p.obtencion.is_none()) && b.sublimaciones.iter().all(|s| s.obtencion.is_none()));
        let filtra = |l: Vec<Entrada>| -> Vec<Entrada> { l.into_iter().filter(|e| !solo || !e.tengo).collect() };

        let mut grupos: Vec<_> = ix
            .por_mazmorra
            .into_iter()
            .map(|(m, mobs, l)| (m, mobs, l.into_iter().filter(|(e, _)| !solo || !e.tengo).collect::<Vec<_>>()))
            .filter(|g| !g.2.is_empty())
            .collect();
        grupos.sort_by(|a, b| b.2.len().cmp(&a.2.len()).then(a.0.nivel.unwrap_or(0).cmp(&b.0.nivel.unwrap_or(0))));
        let sueltos: Vec<_> = ix.sueltos.into_iter().map(|(n, k, l)| (n, k, filtra(l))).filter(|g| !g.2.is_empty()).collect();
        let (fabricar, fragmentos, otros) = (filtra(ix.fabricar), filtra(ix.fragmentos), filtra(ix.otros));
        let vacio = grupos.is_empty() && sueltos.is_empty() && fabricar.is_empty() && fragmentos.is_empty() && otros.is_empty();

        let aviso = if sin_origen {
            Some("Estas builds no traen el origen de las piezas (solo las importadas de Wakfuli lo tienen).")
        } else if vacio {
            Some(if solo { "Ya tienes todo lo que piden estas builds." } else { "Sin piezas." })
        } else {
            None
        };

        let filas_mazmorra = grupos
            .into_iter()
            .map(|(m, mobs, l)| {
                let modulox = m.nivel.and_then(franja_modulox).map(|f| format!("Modulox {}–{}", FRANJAS_MODULOX[f].0, FRANJAS_MODULOX[f].1));
                let texto_mobs = mobs
                    .iter()
                    .map(|(k, n, deducido)| format!("{}{n}{}", if k == "boss" || k == "ultimate_boss" { "jefe " } else { "" }, if *deducido { " (deducido)" } else { "" }))
                    .collect::<Vec<_>>()
                    .join(", ");
                let sub = [Some(texto_mobs).filter(|x| !x.is_empty()), modulox].into_iter().flatten().collect::<Vec<_>>().join(" · ");
                let estasis = l.iter().any(|(e, _)| !e.tengo && RAREZAS_ESTASIS.contains(&e.rareza.as_str()));
                let n = l.len();
                view! {
                    <div class="farm-row">
                        <div class="row-name">
                            <span class="lvl-pill num">{m.nivel.map(|n| n.to_string()).unwrap_or("?".into())}</span>
                            <div style="flex:1;min-width:0">
                                <b>{m.nombre.clone()}</b>
                                <small>{sub}</small>
                            </div>
                            <span class="chip num">{format!("{n} {}", if n == 1 { "pieza" } else { "piezas" })}</span>
                        </div>
                        {estasis.then(|| view! { <span class="farm-hint">"Hay legendarios, épicos o reliquias: necesitas estasis 3 o más."</span> })}
                        <div class="pieces">{l.into_iter().map(|(e, alt)| pieza(e, con_build, alternativas_texto(&alt))).collect_view()}</div>
                    </div>
                }
            })
            .collect_view();

        let fila_sueltos = (!sueltos.is_empty()).then(|| {
            let l = sueltos
                .into_iter()
                .map(|(nombre, metodo, l)| {
                    let n2 = nombre.clone();
                    view! {
                        <div class="loose">
                            <div class="loose-head">
                                <span>
                                    <b>{nombre.clone()}</b>
                                    " "
                                    <span class="muted">{nombre_metodo(&metodo).to_string()}</span>
                                </span>
                                <select class="status-select" aria-label=format!("Mazmorra de {nombre}") on:change=move |ev| asignar(n2.clone(), event_target_value(&ev))>
                                    <option value="">"¿De qué mazmorra es?"</option>
                                    <OpcionesMazmorra actual=Signal::derive(String::new) />
                                </select>
                            </div>
                            <div class="pieces">{l.into_iter().map(|e| pieza(e, con_build, None)).collect_view()}</div>
                        </div>
                    }
                })
                .collect_view();
            view! {
                <div class="farm-row">
                    <div class="row-name">
                        <span class="lvl-pill">"?"</span>
                        <div style="flex:1;min-width:0">
                            <b>"Jefes sin mazmorra reconocida"</b>
                            <small>"Elige de qué mazmorra es cada uno; la app lo recuerda para todas tus builds."</small>
                        </div>
                    </div>
                    {l}
                </div>
            }
        });

        let bloque = |icono: AnyView, titulo: &'static str, texto: &'static str, l: Vec<Entrada>, extra: fn(&Entrada) -> Option<String>| {
            (!l.is_empty()).then(|| {
                let n = l.len();
                view! {
                    <div class="farm-row">
                        <div class="row-name">
                            <span class="lvl-pill">{icono}</span>
                            <div style="flex:1;min-width:0">
                                <b>{titulo}</b>
                                <small>{texto}</small>
                            </div>
                            <span class="chip num">{n}</span>
                        </div>
                        <div class="pieces">{l.into_iter().map(|e| { let x = extra(&e); pieza(e, con_build, x) }).collect_view()}</div>
                    </div>
                }
            })
        };

        view! {
            {aviso.map(|t| view! { <p class="muted" style="margin:0">{t}</p> })}
            {filas_mazmorra}
            {fila_sueltos}
            {bloque(
                view! { <Icon d=ico::TOWER size=15 /> }.into_any(),
                "Fabricación",
                "Con oficios: la receta está en la enciclopedia del objeto.",
                fabricar,
                |_| None,
            )}
            {bloque(
                "×".into_any(),
                "Fragmentos",
                "Se juntan fragmentos y se canjean por la pieza.",
                fragmentos,
                |e| Some(e.fragmentos.iter().map(|(n, q)| format!("{}{n}", q.map(|q| format!("{q} × ")).unwrap_or_default())).collect::<Vec<_>>().join(", ")),
            )}
            {bloque(
                "…".into_any(),
                "Otros orígenes",
                "Tienda, misiones, eventos o cofres: Wakfuli no da más detalle.",
                otros,
                |e| Some(e.metodos.iter().filter(|h| *h != "other").map(|h| nombre_metodo(h).to_string()).collect::<Vec<_>>().join(", ")),
            )}
        }
    };

    view! {
        <div class="farm">
            <label class="check" style="min-height:32px;align-self:flex-start">
                <input type="checkbox" prop:checked=move || solo_faltan.get() on:change=move |ev| solo_faltan.set(event_target_checked(&ev)) />
                "Solo lo que me falta"
            </label>
            {cuerpo}
        </div>
    }
}
