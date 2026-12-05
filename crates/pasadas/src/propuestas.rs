//! De los hechos a las propuestas de pasada (port de `buildProposals` de la app anterior):
//! junta las salas seguidas del mismo equipo, propone las misiones que encajan y avisa si ya
//! estaba registrada.

use std::collections::BTreeMap;

use chrono::NaiveDateTime;

use wakfu_modelo::almacen::{
    AliadoDetectado, BotinDetectado, CazaDetectada, CombateDetectado, Deteccion, Mazmorra, MisionPasada, Pasada, PropuestaPasada,
    SubidaNivel, TipoMision, TipoPropuesta,
};

use crate::hechos::{franja_de_rango, Caza, CombateLeido, Hechos};
use crate::reconocer::{leer_combate, norm};
use crate::Contexto;

/// Minutos entre salas: más separados ya no son la misma pasada.
const MINUTOS_ENTRE_SALAS: i64 = 25;

/// Una pasada en construcción (una o varias salas).
struct Grupo<'a> {
    combates: Vec<&'a CombateLeido>,
    inicio: NaiveDateTime,
    fin: NaiveDateTime,
    personajes: Vec<String>,
    amigos: Vec<String>,
    otros: Vec<String>,
    mazmorra: Option<&'a Mazmorra>,
    jefe: Option<String>,
    lagrimas: u32,
    fichas: Vec<(String, u32)>,
    caza: Option<&'a Caza>,
    motivos: Vec<String>,
    notable: bool,
}

fn mismo_conjunto(a: &[String], b: &[String]) -> bool {
    a.len() == b.len() && a.iter().all(|x| b.contains(x))
}

fn hm(t: &NaiveDateTime) -> String {
    t.format("%H:%M").to_string()
}

fn dia(t: &NaiveDateTime) -> String {
    t.format("%Y-%m-%d").to_string()
}

fn sin_repetir(v: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for x in v {
        if !out.contains(&x) {
            out.push(x);
        }
    }
    out
}

fn caza_modelo(c: &Caza) -> CazaDetectada {
    CazaDetectada { min: c.min, max: c.max, jefe: c.jefe.clone(), en_combate: c.en_combate }
}

fn combate_modelo(f: &CombateLeido) -> CombateDetectado {
    CombateDetectado {
        combate_id: f.id.clone(),
        fecha: dia(&f.inicio),
        inicio: hm(&f.inicio),
        fin: hm(&f.fin),
        aliados: f.aliados.iter().map(|(n, b)| AliadoDetectado { nombre: n.clone(), raza: *b }).collect(),
        monstruos: f.monstruos.clone(),
        botin: f.botin.clone(),
        caza: f.caza.as_ref().map(caza_modelo),
    }
}

/// Todas las propuestas (y las subidas de nivel) a partir de los hechos.
pub fn proponer(h: &Hechos, ctx: &Contexto<'_>) -> Deteccion {
    let id_personaje = |n: &str| ctx.personajes.iter().find(|c| norm(&c.nombre) == norm(n)).map(|c| c.id.clone());
    let id_amigo = |n: &str| ctx.amigos.iter().find(|c| norm(&c.nombre) == norm(n)).map(|c| c.id.clone());

    let mut grupos: Vec<Grupo<'_>> = Vec::new();
    for f in &h.combates {
        let l = leer_combate(f, ctx.mazmorras);
        let personajes: Vec<String> = f.aliados.iter().filter_map(|(n, _)| id_personaje(n)).collect();
        let amigos: Vec<String> = f.aliados.iter().filter_map(|(n, _)| id_amigo(n)).collect();
        let otros: Vec<String> =
            f.aliados.iter().filter(|(n, _)| id_personaje(n).is_none() && id_amigo(n).is_none()).map(|(n, _)| n.clone()).collect();
        let notable = l.mazmorra.is_some() || l.jefe.is_some() || l.lagrimas > 0 || !l.fichas.is_empty();
        let caza_en_combate = f.caza.as_ref().filter(|c| c.en_combate);

        // las salas de una mazmorra son combates seguidos con el mismo equipo: van en una pasada
        if let Some(ult) = grupos.last_mut() {
            let mismo_equipo = ult.fin.date() == f.inicio.date()
                && mismo_conjunto(&ult.personajes, &personajes)
                && (f.inicio - ult.fin).num_minutes() < MINUTOS_ENTRE_SALAS;
            let compatible = match (l.mazmorra, ult.mazmorra) {
                (Some(a), Some(b)) => a.id == b.id,
                _ => true,
            };
            if mismo_equipo && compatible {
                ult.combates.push(f);
                ult.fin = f.fin;
                ult.mazmorra = ult.mazmorra.or(l.mazmorra);
                if l.jefe.is_some() {
                    ult.jefe = l.jefe;
                }
                ult.lagrimas += l.lagrimas;
                ult.fichas.extend(l.fichas);
                ult.caza = caza_en_combate.or(ult.caza).or(f.caza.as_ref());
                ult.motivos.extend(l.motivos);
                ult.notable |= notable;
                continue;
            }
        }
        grupos.push(Grupo {
            combates: vec![f],
            inicio: f.inicio,
            fin: f.fin,
            personajes,
            amigos,
            otros,
            mazmorra: l.mazmorra,
            jefe: l.jefe,
            lagrimas: l.lagrimas,
            fichas: l.fichas,
            caza: f.caza.as_ref(),
            motivos: l.motivos,
            notable,
        });
    }

    let sin_proponer = grupos.iter().filter(|g| !g.notable).map(|g| g.combates.len()).sum();
    let mut props: Vec<(NaiveDateTime, PropuestaPasada)> = grupos.into_iter().filter(|g| g.notable).map(propuesta_de_grupo).collect();

    // misión de lágrimas entregada: el log no dice quién, solo cuántos personajes
    for q in h.misiones.iter().filter(|q| q.hecha && es_mision_lagrimas(&q.nombre)) {
        let entregas: Vec<_> = h
            .entregas
            .iter()
            .filter(|x| es_lagrima(&x.objeto) && x.cuando.date() == q.cuando.date() && (x.cuando - q.cuando).num_seconds().abs() < 5 * 60)
            .collect();
        let cada_uno = entregas.last().map(|e| e.cada_uno.clone()).unwrap_or_default();
        let anterior = props.iter().rev().find(|(fin, p)| p.fecha == dia(&q.cuando) && *fin <= q.cuando + chrono::Duration::seconds(60));
        let personajes: Vec<String> =
            anterior.map(|(_, p)| p.personajes.iter().take(q.veces as usize).cloned().collect()).unwrap_or_default();
        let mut motivos =
            vec![format!("Misión «{}» completada por {} {}", q.nombre, q.veces, if q.veces == 1 { "personaje" } else { "personajes" })];
        if !cada_uno.is_empty() {
            motivos.push(format!("Entregaron {} lágrimas", cada_uno.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")));
        }
        let lagrimas = (!cada_uno.is_empty()).then(|| (cada_uno.iter().sum::<u32>() as f64 / cada_uno.len() as f64).round() as u32);
        let p = PropuestaPasada {
            clave: format!("q:{}T{}:{}", dia(&q.cuando), hm(&q.cuando), q.nombre),
            tipo: TipoPropuesta::Mision,
            fecha: dia(&q.cuando),
            inicio: hm(&q.cuando),
            fin: hm(&q.cuando),
            personajes,
            motivos,
            misiones: vec![MisionPasada { tipo: TipoMision::Lagrimas, lagrimas, ..Default::default() }],
            notas: vec![format!("El log no dice qué personajes la completaron: elige los {}.", q.veces)],
            ..Default::default()
        };
        props.push((q.cuando, p));
    }

    props.sort_by_key(|a| std::cmp::Reverse(a.0));
    let mut propuestas: Vec<PropuestaPasada> = props.into_iter().map(|(_, p)| p).collect();
    for p in &mut propuestas {
        p.ya_registrada = pasada_parecida(p, ctx).map(|r| r.id.clone());
        p.visto = ctx.vistos.iter().find(|v| v.id == p.clave).map(|v| v.estado);
        p.borrador = borrador(p);
    }

    Deteccion {
        leido: chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),
        combates_leidos: h.combates.len(),
        propuestas,
        sin_proponer,
        subidas_nivel: subidas_de_nivel(h, ctx),
    }
}

fn es_lagrima(objeto: &str) -> bool {
    let n = norm(objeto);
    n.contains("lagrima") || n.contains("larme") || n.contains("tear")
}

fn es_mision_lagrimas(nombre: &str) -> bool {
    let n = norm(nombre);
    n.contains("lagrimas") || n.contains("larmes") || n.contains("tears")
}

fn propuesta_de_grupo(g: Grupo<'_>) -> (NaiveDateTime, PropuestaPasada) {
    let ultimo = g.combates.last().map(|c| c.id.clone()).unwrap_or_default();
    let mut fichas: BTreeMap<String, u32> = BTreeMap::new();
    for (k, v) in &g.fichas {
        *fichas.entry(k.clone()).or_insert(0) += v;
    }
    let caza_en_combate = g.caza.is_some_and(|c| c.en_combate);
    let mut misiones = Vec::new();
    if caza_en_combate || !fichas.is_empty() {
        let franja = g.caza.and_then(|c| c.max.and(franja_de_rango(c.min, c.max)));
        misiones.push(MisionPasada { tipo: TipoMision::Modulox, franja: franja.map(|f| f as u32), ..Default::default() });
    }
    if g.lagrimas > 0 {
        let cada = (g.lagrimas as f64 / g.personajes.len().max(1) as f64).round() as u32;
        misiones.push(MisionPasada { tipo: TipoMision::Lagrimas, lagrimas: Some(cada), ..Default::default() });
    }
    let mut notas = Vec::new();
    if g.lagrimas > 0 {
        notas.push(format!(
            "Cayeron {} lágrimas en total entre el grupo; el log no dice a quién, así que se reparten por igual.",
            g.lagrimas
        ));
    }
    if !fichas.is_empty() && !caza_en_combate {
        notas.push("Cayeron fichas Modulox: suele ser la caza del día. Confirma la franja.".to_string());
    }
    if !g.otros.is_empty() {
        notas.push(format!("También estaban: {} (no están en tus personajes ni amigos).", g.otros.join(", ")));
    }
    let p = PropuestaPasada {
        clave: format!("f:{ultimo}"),
        tipo: TipoPropuesta::Pasada,
        fecha: dia(&g.inicio),
        inicio: hm(&g.inicio),
        fin: hm(&g.fin),
        personajes: g.personajes,
        amigos: g.amigos,
        otros: g.otros,
        combates: g.combates.iter().map(|c| combate_modelo(c)).collect(),
        mazmorra_id: g.mazmorra.map(|d| d.id.clone()),
        mazmorra: g.mazmorra.map(|d| d.nombre.clone()),
        nivel_mazmorra: g.mazmorra.and_then(|d| d.nivel),
        jefe: g.jefe,
        lagrimas: g.lagrimas,
        fichas: fichas.into_iter().map(|(objeto, cantidad)| BotinDetectado { objeto, cantidad }).collect(),
        caza: g.caza.map(caza_modelo),
        motivos: sin_repetir(g.motivos),
        misiones,
        notas,
        ..Default::default()
    };
    (g.fin, p)
}

/// Personajes de una pasada guardada (las muy antiguas guardaban el equipo).
fn personajes_de_pasada(r: &Pasada, ctx: &Contexto<'_>) -> Vec<String> {
    if !r.personajes.is_empty() {
        return r.personajes.clone();
    }
    r.equipo_id.as_ref().and_then(|g| ctx.equipos.iter().find(|e| &e.id == g)).map(|e| e.personajes()).unwrap_or_default()
}

/// ¿Ya hay una pasada registrada que parece esta? (mismo día, misma mazmorra —o ninguna— y algún personaje en común)
pub fn pasada_parecida<'a>(p: &PropuestaPasada, ctx: &Contexto<'a>) -> Option<&'a Pasada> {
    ctx.pasadas.iter().find(|r| {
        r.fecha == p.fecha
            && match &p.mazmorra_id {
                Some(d) => r.mazmorra_id.as_ref() == Some(d),
                None => r.mazmorra_id.is_none(),
            }
            && personajes_de_pasada(r, ctx).iter().any(|c| p.personajes.contains(c))
    })
}

/// La pasada lista para revisar y guardar.
pub fn borrador(p: &PropuestaPasada) -> Pasada {
    let horas = if p.fin != p.inicio { format!("{}–{}", p.inicio, p.fin) } else { p.inicio.clone() };
    Pasada {
        id: String::new(),
        fecha: p.fecha.clone(),
        mazmorra_id: p.mazmorra_id.clone(),
        personajes: p.personajes.clone(),
        amigos: p.amigos.clone(),
        equipo_id: None,
        misiones: p.misiones.clone(),
        modo: "modulado".into(),
        estasis: None,
        estelas: 0,
        resultado: "victoria".into(),
        notas: format!("Detectada en el log ({horas})"),
    }
}

/// Personajes cuyo nivel en los logs es mayor que el guardado.
fn subidas_de_nivel(h: &Hechos, ctx: &Contexto<'_>) -> Vec<SubidaNivel> {
    let mut ultimo: BTreeMap<String, u32> = BTreeMap::new();
    for n in &h.niveles {
        let e = ultimo.entry(norm(&n.nombre)).or_insert(0);
        *e = (*e).max(n.nivel);
    }
    ctx.personajes
        .iter()
        .filter_map(|c| {
            let nuevo = *ultimo.get(&norm(&c.nombre))?;
            (nuevo > c.nivel).then(|| SubidaNivel {
                personaje_id: c.id.clone(),
                nombre: c.nombre.clone(),
                nivel_actual: c.nivel,
                nivel_nuevo: nuevo,
            })
        })
        .collect()
}
