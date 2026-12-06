//! Almacén compartido de la app: una señal por colección de la base de datos, siempre al día.
//!
//! - Al arrancar se piden todas las colecciones (`almacen_listar`, y los avisos con `botin_avisos`).
//! - Cuando el back emite `datos` con el nombre de una colección, se vuelve a pedir esa.
//! - Las escrituras pasan por aquí ([`Datos::guardar`], [`Datos::actualizar`]…): llaman al comando y
//!   ponen enseguida el resultado en la señal (luego llega `datos` y se recarga igualmente).
//! - Con `?demo=1` (navegador, sin back) se cargan los datos de ejemplo de [`super::demo`] y las
//!   escrituras se hacen solo en memoria.
//!
//! Desde cualquier pantalla: `let d = datos(); d.personajes.get()`, `lanzar(async move { d.guardar(p).await })`.

use std::cell::OnceCell;

use leptos::prelude::*;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use wakfu_modelo::almacen::*;
use wakfu_modelo::botin::Aviso;
use wakfu_modelo::builds::Build;

use super::demo;
use crate::api;
use crate::comun::{avisar_error, norm};

/// Cómo está la conexión con el guardado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estado {
    /// pidiendo los datos al back
    Conectando,
    /// datos cargados del back
    Activo,
    /// datos de ejemplo (`?demo=1`)
    Demo,
    /// sin back (navegador normal)
    SinBack,
    /// falló la carga
    Error,
}

/// Las colecciones de la app, cada una en su señal.
#[derive(Clone, Copy)]
pub struct Datos {
    pub personajes: RwSignal<Vec<Personaje>>,
    pub builds: RwSignal<Vec<Build>>,
    pub combos: RwSignal<Vec<Combo>>,
    pub equipos: RwSignal<Vec<Equipo>>,
    pub amigos: RwSignal<Vec<Amigo>>,
    pub mazmorras: RwSignal<Vec<Mazmorra>>,
    pub pasadas: RwSignal<Vec<Pasada>>,
    pub misiones: RwSignal<Vec<Mision>>,
    pub diario: RwSignal<Vec<Diario>>,
    pub semanal: RwSignal<Vec<Semanal>>,
    pub ogrest: RwSignal<Vec<OgrestMes>>,
    pub combates: RwSignal<Vec<CombateGuardado>>,
    pub logs_vistos: RwSignal<Vec<LogVisto>>,
    pub avisos: RwSignal<Vec<Aviso>>,
    pub estado: RwSignal<Estado>,
    /// datos de ejemplo, escrituras solo en memoria
    pub demo: bool,
}

thread_local! {
    static DATOS: OnceCell<Datos> = const { OnceCell::new() };
}

/// El almacén de la app (lo crea [`Datos::iniciar`] al montar la app).
pub fn datos() -> Datos {
    DATOS.with(|d| *d.get().expect("el almacén se inicia al montar la app"))
}

/// Un documento de una colección.
pub trait Doc: Serialize + DeserializeOwned + Clone + Send + Sync + 'static {
    const COLECCION: Coleccion;
    fn id(&self) -> &str;
    fn poner_id(&mut self, id: String);
    fn senal(d: &Datos) -> RwSignal<Vec<Self>>;
    /// id nuevo en modo demostración (en el back lo pone el almacén)
    fn id_nuevo(&self) -> String;
}

fn aleatorio() -> String {
    format!("{:x}", (js_sys::Math::random() * 1e12) as u64)
}

macro_rules! doc {
    ($t:ty, $col:ident, $campo:ident, |$s:ident| $nuevo:expr) => {
        impl Doc for $t {
            const COLECCION: Coleccion = Coleccion::$col;
            fn id(&self) -> &str {
                &self.id
            }
            fn poner_id(&mut self, id: String) {
                self.id = id;
            }
            fn senal(d: &Datos) -> RwSignal<Vec<Self>> {
                d.$campo
            }
            fn id_nuevo(&self) -> String {
                let $s = self;
                $nuevo
            }
        }
    };
}

doc!(Personaje, Personajes, personajes, |_s| format!("c-{}", aleatorio()));
doc!(Build, Builds, builds, |_s| format!("b-{}", aleatorio()));
doc!(Combo, Combos, combos, |_s| format!("k-{}", aleatorio()));
doc!(Equipo, Equipos, equipos, |_s| format!("g-{}", aleatorio()));
doc!(Amigo, Amigos, amigos, |_s| format!("fr-{}", aleatorio()));
doc!(Mazmorra, Mazmorras, mazmorras, |_s| format!("d-{}", aleatorio()));
doc!(Pasada, Pasadas, pasadas, |_s| format!("r-{}", aleatorio()));
doc!(Mision, Misiones, misiones, |_s| format!("q-{}", aleatorio()));
doc!(Diario, Diario, diario, |s| s.fecha.clone());
doc!(Semanal, Semanal, semanal, |s| s.semana.clone());
doc!(OgrestMes, Ogrest, ogrest, |s| s.mes.clone());
doc!(CombateGuardado, Combates, combates, |s| format!("f{}", s.combate_id));
doc!(LogVisto, LogsVistos, logs_vistos, |_s| aleatorio());
doc!(Aviso, Avisos, avisos, |_s| format!("a-{}", aleatorio()));

/// Combina `cambios` dentro de `base` como `almacen_actualizar`: los objetos campo a campo, lo demás entero.
fn fusionar_json(base: &mut Value, cambios: &Value) {
    match (base, cambios) {
        (Value::Object(b), Value::Object(c)) => {
            for (k, v) in c {
                match b.get_mut(k) {
                    Some(actual) if actual.is_object() && v.is_object() => fusionar_json(actual, v),
                    _ => {
                        b.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        (b, c) => *b = c.clone(),
    }
}

fn reemplazar<T: Doc>(senal: RwSignal<Vec<T>>, doc: T) {
    senal.update(|l| match l.iter_mut().find(|x| x.id() == doc.id()) {
        Some(x) => *x = doc,
        None => l.push(doc),
    });
}

fn a_valor<T: Serialize>(v: &T) -> Result<Value, String> {
    serde_json::to_value(v).map_err(|e| e.to_string())
}

fn de_valor<T: DeserializeOwned>(v: Value) -> Result<T, String> {
    serde_json::from_value(v).map_err(|e| format!("Los datos no tienen el formato esperado: {e}"))
}

impl Datos {
    /// Crea el almacén, lo deja accesible con [`datos`] y empieza a cargar.
    pub fn iniciar() -> Datos {
        let demo = demo::activo();
        let d = Datos {
            personajes: RwSignal::new(Vec::new()),
            builds: RwSignal::new(Vec::new()),
            combos: RwSignal::new(Vec::new()),
            equipos: RwSignal::new(Vec::new()),
            amigos: RwSignal::new(Vec::new()),
            mazmorras: RwSignal::new(Vec::new()),
            pasadas: RwSignal::new(Vec::new()),
            misiones: RwSignal::new(Vec::new()),
            diario: RwSignal::new(Vec::new()),
            semanal: RwSignal::new(Vec::new()),
            ogrest: RwSignal::new(Vec::new()),
            combates: RwSignal::new(Vec::new()),
            logs_vistos: RwSignal::new(Vec::new()),
            avisos: RwSignal::new(Vec::new()),
            estado: RwSignal::new(Estado::Conectando),
            demo,
        };
        DATOS.with(|c| {
            let _ = c.set(d);
        });
        if demo {
            demo::cargar(&d);
            d.estado.set(Estado::Demo);
        } else if api::hay_back() {
            d.cargar_todo();
            api::almacen::al_cambiar_datos(move |col| {
                if let Some(c) = Coleccion::desde_nombre(&col) {
                    leptos::task::spawn_local(async move {
                        if let Err(e) = d.recargar(c).await {
                            avisar_error(e);
                        }
                    });
                }
            });
            api::botin::al_avisar(move |a| {
                d.avisos.update(|l| {
                    if !l.iter().any(|x| x.id == a.id) {
                        l.insert(0, a);
                    }
                })
            });
        } else {
            d.estado.set(Estado::SinBack);
        }
        d
    }

    fn cargar_todo(self) {
        leptos::task::spawn_local(async move {
            for c in Coleccion::TODAS {
                if let Err(e) = self.recargar(c).await {
                    self.estado.set(Estado::Error);
                    avisar_error(e);
                    return;
                }
            }
            self.estado.set(Estado::Activo);
        });
    }

    /// Vuelve a pedir una colección al back.
    pub async fn recargar(self, c: Coleccion) -> Result<(), String> {
        async fn una<T: Doc>(d: Datos) -> Result<(), String> {
            let l = api::almacen::listar::<T>(T::COLECCION.nombre()).await?;
            T::senal(&d).set(l);
            Ok(())
        }
        match c {
            Coleccion::Personajes => una::<Personaje>(self).await,
            Coleccion::Builds => una::<Build>(self).await,
            Coleccion::Combos => una::<Combo>(self).await,
            Coleccion::Equipos => una::<Equipo>(self).await,
            Coleccion::Amigos => una::<Amigo>(self).await,
            Coleccion::Mazmorras => una::<Mazmorra>(self).await,
            Coleccion::Pasadas => una::<Pasada>(self).await,
            Coleccion::Misiones => una::<Mision>(self).await,
            Coleccion::Diario => una::<Diario>(self).await,
            Coleccion::Semanal => una::<Semanal>(self).await,
            Coleccion::Ogrest => una::<OgrestMes>(self).await,
            Coleccion::Combates => una::<CombateGuardado>(self).await,
            Coleccion::LogsVistos => una::<LogVisto>(self).await,
            Coleccion::Avisos => {
                let l = api::botin::avisos().await?;
                self.avisos.set(l);
                Ok(())
            }
        }
    }

    // ───────────── escrituras genéricas ─────────────

    /// Crea (sin `id`) o reemplaza entero un documento (`almacen_guardar`).
    pub async fn guardar<T: Doc>(self, mut doc: T) -> Result<T, String> {
        let guardado = if self.demo {
            if doc.id().is_empty() {
                let id = doc.id_nuevo();
                doc.poner_id(id);
            }
            doc
        } else {
            api::almacen::guardar(T::COLECCION.nombre(), &doc).await?
        };
        reemplazar(T::senal(&self), guardado.clone());
        Ok(guardado)
    }

    /// Cambia algunos campos (`almacen_actualizar`): `cambios` con los nombres en español.
    pub async fn actualizar<T: Doc>(self, id: &str, cambios: Value) -> Result<T, String> {
        let nuevo: T = if self.demo {
            let actual = T::senal(&self)
                .with_untracked(|l| l.iter().find(|x| x.id() == id).cloned())
                .ok_or_else(|| format!("No encuentro «{id}» en {}", T::COLECCION.nombre()))?;
            let mut v = a_valor(&actual)?;
            fusionar_json(&mut v, &cambios);
            de_valor(v)?
        } else {
            api::almacen::actualizar(T::COLECCION.nombre(), id, &cambios).await?
        };
        reemplazar(T::senal(&self), nuevo.clone());
        Ok(nuevo)
    }

    /// Como [`Datos::actualizar`], pero si el documento aún no existe lo crea con esos campos.
    /// Para `diario`, `semanal` y `ogrest`, cuyo id es la fecha, la semana o el mes.
    pub async fn fusionar<T: Doc + Default>(self, id: &str, cambios: Value) -> Result<T, String> {
        let existe = T::senal(&self).with_untracked(|l| l.iter().any(|x| x.id() == id));
        if existe {
            return self.actualizar(id, cambios).await;
        }
        let mut v = a_valor(&T::default())?;
        fusionar_json(&mut v, &cambios);
        v["id"] = json!(id);
        self.guardar(de_valor::<T>(v)?).await
    }

    /// Borra un documento (`almacen_borrar`).
    pub async fn borrar<T: Doc>(self, id: &str) -> Result<bool, String> {
        let existia = if self.demo { true } else { api::almacen::borrar(T::COLECCION.nombre(), id).await? };
        T::senal(&self).update(|l| l.retain(|x| x.id() != id));
        Ok(existia)
    }

    // ───────────── builds y avisos de botín ─────────────

    /// Marca o desmarca una pieza (o sublimación) de una build (`almacen_pieza_tengo`).
    pub async fn pieza_tengo(self, build_id: &str, indice: usize, sublimacion: bool, tengo: bool) -> Result<Build, String> {
        let b = if self.demo {
            let mut b = self
                .builds
                .with_untracked(|l| l.iter().find(|b| b.id == build_id).cloned())
                .ok_or_else(|| format!("No encuentro «{build_id}» en builds"))?;
            let hueco = if sublimacion {
                b.sublimaciones.get_mut(indice).map(|s| &mut s.tengo)
            } else {
                b.piezas.get_mut(indice).map(|p| &mut p.tengo)
            };
            match hueco {
                Some(t) => *t = tengo,
                None => return Err(format!("La build «{}» no tiene la pieza número {indice}", b.nombre)),
            }
            b
        } else {
            api::almacen::pieza_tengo(build_id, indice, sublimacion, tengo).await?
        };
        reemplazar(self.builds, b.clone());
        Ok(b)
    }

    /// Marca un aviso de botín como visto (`botin_visto`).
    pub async fn aviso_visto(self, id: &str) -> Result<(), String> {
        if !self.demo {
            api::botin::visto(id).await?;
        }
        self.avisos.update(|l| l.iter_mut().filter(|a| a.id == id).for_each(|a| a.visto = true));
        Ok(())
    }

    /// Marca todos los avisos como vistos (`botin_vistos`).
    pub async fn avisos_vistos(self) -> Result<(), String> {
        if !self.demo {
            api::botin::vistos().await?;
        }
        self.avisos.update(|l| l.iter_mut().for_each(|a| a.visto = true));
        Ok(())
    }

    // ───────────── pasadas detectadas en los logs ─────────────

    /// Lee los logs y propone pasadas (`pasadas_detectar`).
    pub async fn detectar(self, desde: Option<String>) -> Result<Deteccion, String> {
        if self.demo {
            Ok(demo::deteccion())
        } else {
            api::pasadas::detectar(desde, None).await
        }
    }

    /// Guarda la pasada revisada de una propuesta (`pasadas_confirmar`).
    pub async fn confirmar(self, propuesta: &PropuestaPasada, pasada: Pasada) -> Result<Pasada, String> {
        if !self.demo {
            let p = api::pasadas::confirmar(propuesta, &pasada).await?;
            reemplazar(self.pasadas, p.clone());
            return Ok(p);
        }
        if pasada.personajes.is_empty() && pasada.amigos.is_empty() {
            return Err("Elige al menos un personaje antes de guardar la pasada.".into());
        }
        let p = self.guardar(pasada).await?;
        let visto = LogVisto {
            id: propuesta.clave.clone(),
            estado: EstadoVisto::Confirmada,
            pasada_id: Some(p.id.clone()),
            fecha: propuesta.fecha.clone(),
        };
        self.guardar(visto).await?;
        // aprende el jefe: la próxima vez esa mazmorra se reconoce sola
        if let (Some(jefe), Some(mid)) = (&propuesta.jefe, &p.mazmorra_id) {
            let m = self.mazmorras.with_untracked(|l| l.iter().find(|m| &m.id == mid).cloned());
            if let Some(m) = m.filter(|m| !m.jefes.iter().any(|j| norm(j) == norm(jefe))) {
                let mut jefes = m.jefes.clone();
                jefes.push(jefe.clone());
                self.actualizar::<Mazmorra>(&m.id, json!({ "jefes": jefes })).await?;
            }
        }
        Ok(p)
    }

    /// Descarta una propuesta (`pasadas_descartar`).
    pub async fn descartar(self, clave: &str, fecha: &str) -> Result<(), String> {
        let visto = if self.demo {
            LogVisto { id: clave.into(), estado: EstadoVisto::Descartada, pasada_id: None, fecha: fecha.into() }
        } else {
            api::pasadas::descartar(clave, fecha).await?
        };
        reemplazar(self.logs_vistos, visto);
        Ok(())
    }

    /// «Volver a pendientes» (`pasadas_reabrir`).
    pub async fn reabrir(self, clave: &str) -> Result<(), String> {
        if !self.demo {
            api::pasadas::reabrir(clave).await?;
        }
        self.logs_vistos.update(|l| l.retain(|v| v.id != clave));
        Ok(())
    }

    /// «Completar la que ya tengo» (`pasadas_completar`): no guarda.
    pub async fn completar(self, propuesta: &PropuestaPasada, pasada_id: &str) -> Result<Pasada, String> {
        if !self.demo {
            return api::pasadas::completar(propuesta, pasada_id).await;
        }
        let mut p =
            self.pasadas.with_untracked(|l| l.iter().find(|p| p.id == pasada_id).cloned()).ok_or("Esa pasada ya no existe.".to_string())?;
        for m in &propuesta.misiones {
            if !p.misiones.iter().any(|x| x.tipo == m.tipo) {
                p.misiones.push(m.clone());
            }
        }
        Ok(p)
    }

    /// «Actualizar niveles» (`pasadas_subir_niveles`).
    pub async fn subir_niveles(self, subidas: Vec<SubidaNivel>) -> Result<(), String> {
        if !self.demo {
            for p in api::pasadas::subir_niveles(&subidas).await? {
                reemplazar(self.personajes, p);
            }
            return Ok(());
        }
        for s in subidas {
            self.actualizar::<Personaje>(&s.personaje_id, json!({ "nivel": s.nivel_nuevo })).await?;
        }
        Ok(())
    }
}
