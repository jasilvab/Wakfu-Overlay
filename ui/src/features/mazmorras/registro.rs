//! Pestaña «Registro de pasadas»: la lista de pasadas, con filtros por personaje y por misión.

use leptos::prelude::*;
use wakfu_modelo::almacen::{MisionPasada, Pasada};

use super::comun::{clase_chip, clave_mision, equipo_de, etiqueta_mision, personajes_ordenados, MiniEquipo, TIPOS_MISION};
use super::Formulario;
use crate::app::datos::datos;
use crate::comun::{fmt_dia, personajes_pasada, por_orden, InsigniaEstasis, Opciones, Vacio};

#[component]
pub fn Registro(abrir: Callback<Formulario>) -> impl IntoView {
    let d = datos();
    let personaje = RwSignal::new(String::new());
    let mision = RwSignal::new(String::new());

    let opciones_pj = move || {
        let mut l = vec![(String::new(), "Todos los personajes".to_string())];
        l.extend(personajes_ordenados(&d).into_iter().map(|c| (c.id, c.nombre)));
        view! { <Opciones lista=l actual=personaje /> }
    };
    let opciones_mision = move || {
        let mut l = vec![(String::new(), "Cualquier misión".to_string())];
        l.extend(TIPOS_MISION.iter().map(|(t, n)| (clave_mision(&MisionPasada { tipo: *t, ..Default::default() }), n.to_string())));
        let mut q = d.misiones.get();
        q.sort_by(por_orden);
        l.extend(q.into_iter().map(|q| (format!("q:{}", q.id), q.nombre)));
        l.push(("ninguna".into(), "Sin misión".into()));
        view! { <Opciones lista=l actual=mision /> }
    };

    let lista = move || {
        let mut pasadas: Vec<Pasada> = d.pasadas.get();
        if pasadas.is_empty() {
            return view! {
                <Vacio
                    titulo="Aún no hay pasadas"
                    texto="Cada vez que termines una mazmorra, regístrala con quién fue, el día y para qué misión contó."
                />
            }
            .into_any();
        }
        pasadas.sort_by(|a, b| b.fecha.cmp(&a.fecha));
        let equipos = d.equipos.get();
        let personajes = d.personajes.get();
        let amigos = d.amigos.get();
        let mazmorras = d.mazmorras.get();
        let misiones = d.misiones.get();
        let (fp, fm) = (personaje.get(), mision.get());
        let filas: Vec<_> = pasadas
            .into_iter()
            .filter(|r| fp.is_empty() || personajes_pasada(r, &equipos).contains(&fp))
            .filter(|r| match fm.as_str() {
                "" => true,
                "ninguna" => r.misiones.is_empty(),
                k => r.misiones.iter().any(|m| clave_mision(m) == k),
            })
            .map(|r| {
                let ids = personajes_pasada(&r, &equipos);
                let equipo = equipo_de(&ids, &r.amigos, &equipos).map(|e| e.nombre.clone());
                let mut nombres: Vec<String> = ids.iter().filter_map(|id| personajes.iter().find(|c| &c.id == id)).map(|c| c.nombre.clone()).collect();
                nombres.extend(r.amigos.iter().filter_map(|id| amigos.iter().find(|a| &a.id == id)).map(|a| a.nombre.clone()));
                let mut quien = match &equipo {
                    Some(e) if !nombres.is_empty() => format!("{e} · {}", nombres.join(", ")),
                    Some(e) => e.clone(),
                    None if nombres.is_empty() => "Sin personajes".into(),
                    None => nombres.join(", "),
                };
                if !r.notas.is_empty() {
                    quien.push_str(&format!(" · {}", r.notas));
                }
                let m = r.mazmorra_id.as_ref().and_then(|id| mazmorras.iter().find(|m| &m.id == id));
                let titulo = match (m, &r.mazmorra_id) {
                    (Some(m), _) => m.nombre.clone(),
                    (None, Some(_)) => "Mazmorra borrada".into(),
                    (None, None) => "Sin mazmorra".into(),
                };
                let nivel = m.and_then(|m| m.nivel);
                let chips = r
                    .misiones
                    .iter()
                    .map(|m| view! { <span class=clase_chip(m.tipo)>{etiqueta_mision(m, &misiones)}</span> })
                    .collect_view();
                let derrota = r.resultado == "derrota";
                let estelas = r.estelas;
                let estasis = r.estasis;
                let modo = if r.modo == "modulado" { "Modulado" } else { "Normal" };
                let fecha = fmt_dia(&r.fecha);
                let pasada = r.clone();
                view! {
                    <button class="run" on:click=move |_| abrir.run(Formulario::Pasada(pasada.clone(), None))>
                        <span class="muted num" style="width:64px;font-weight:800">
                            {fecha}
                        </span>
                        <span style="flex:1 1 220px;min-width:0">
                            <b>
                                {titulo}
                                {nivel
                                    .map(|n| {
                                        view! {
                                            " "
                                            <span class="muted" style="font-weight:700">
                                                {format!("· {n}")}
                                            </span>
                                        }
                                    })}
                            </b>
                            <small>{quien}</small>
                        </span>
                        <MiniEquipo ids=ids />
                        {chips}
                        {(estelas > 0).then(|| view! { <span class="chip">{format!("{estelas} estela{}", if estelas > 1 { "s" } else { "" })}</span> })}
                        <span class="chip">{modo}</span>
                        <InsigniaEstasis s=estasis />
                        <span class={if derrota { "chip bad" } else { "chip good" }}>{if derrota { "Derrota" } else { "Victoria" }}</span>
                    </button>
                }
            })
            .collect();
        if filas.is_empty() {
            view! {
                <p class="muted" style="margin:0">
                    "Ninguna pasada coincide con esos filtros."
                </p>
            }
            .into_any()
        } else {
            view! { <div class="runs">{filas}</div> }.into_any()
        }
    };

    view! {
        <div class="filters">
            <select class="status-select" aria-label="Filtrar por personaje" on:change=move |ev| personaje.set(event_target_value(&ev))>
                {opciones_pj}
            </select>
            <select class="status-select" aria-label="Filtrar por misión" on:change=move |ev| mision.set(event_target_value(&ev))>
                {opciones_mision}
            </select>
        </div>
        {lista}
    }
}
