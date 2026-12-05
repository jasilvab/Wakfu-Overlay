//! Comandos de «almacen» (ver docs/comandos/almacen.md): leer y escribir las colecciones de la base
//! de datos, y el evento `datos` para volver a pedirlas cuando cambian.

use leptos::prelude::*;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use wakfu_modelo::almacen::ResumenImportacion;
use wakfu_modelo::builds::Build;

use super::{escuchar, llamar};

/// Convierte cada documento a `T`; los que no se entienden se saltan (y se avisa en la consola).
fn convertir<T: DeserializeOwned>(coleccion: &str, docs: Vec<Value>) -> Vec<T> {
    docs.into_iter()
        .filter_map(|v| match serde_json::from_value::<T>(v) {
            Ok(d) => Some(d),
            Err(e) => {
                web_sys::console::warn_1(&format!("{coleccion}: documento que no se entiende: {e}").into());
                None
            }
        })
        .collect()
}

fn a_tipo<T: DeserializeOwned>(v: Value) -> Result<T, String> {
    serde_json::from_value(v).map_err(|e| format!("Los datos guardados no tienen el formato esperado: {e}"))
}

/// `almacen_listar`: todos los documentos de una colección (`"personajes"`, `"pasadas"`…).
pub async fn listar<T: DeserializeOwned>(coleccion: &str) -> Result<Vec<T>, String> {
    let docs: Vec<Value> = llamar("almacen_listar", &json!({ "coleccion": coleccion })).await?;
    Ok(convertir(coleccion, docs))
}

/// `almacen_obtener`: un documento por id (`None` si no existe).
#[allow(dead_code)] // disponible para las pantallas que lo necesiten
pub async fn obtener<T: DeserializeOwned>(coleccion: &str, id: &str) -> Result<Option<T>, String> {
    let v: Option<Value> = llamar("almacen_obtener", &json!({ "coleccion": coleccion, "id": id })).await?;
    v.map(a_tipo).transpose()
}

/// `almacen_guardar`: crea (sin `id`) o reemplaza entero un documento. Devuelve el guardado.
pub async fn guardar<T: Serialize + DeserializeOwned>(coleccion: &str, doc: &T) -> Result<T, String> {
    let v: Value = llamar("almacen_guardar", &json!({ "coleccion": coleccion, "doc": doc })).await?;
    a_tipo(v)
}

/// `almacen_actualizar`: cambia solo algunos campos (con sus nombres en español). Devuelve el documento entero.
pub async fn actualizar<T: DeserializeOwned>(coleccion: &str, id: &str, cambios: &Value) -> Result<T, String> {
    let v: Value = llamar("almacen_actualizar", &json!({ "coleccion": coleccion, "id": id, "cambios": cambios })).await?;
    a_tipo(v)
}

/// `almacen_borrar`: borra un documento (devuelve si existía).
pub async fn borrar(coleccion: &str, id: &str) -> Result<bool, String> {
    llamar("almacen_borrar", &json!({ "coleccion": coleccion, "id": id })).await
}

/// `almacen_pieza_tengo`: marca o desmarca una pieza (o sublimación) de una build como conseguida.
pub async fn pieza_tengo(build_id: &str, indice: usize, sublimacion: bool, tengo: bool) -> Result<Build, String> {
    llamar("almacen_pieza_tengo", &json!({ "build_id": build_id, "indice": indice, "sublimacion": sublimacion, "tengo": tengo })).await
}

/// `almacen_importar_antiguo`: importa los datos de la app anterior (solo con la base vacía).
#[allow(dead_code)] // el arranque ya lo hace solo; queda para un botón de ajustes
pub async fn importar_antiguo(dir: Option<String>) -> Result<ResumenImportacion, String> {
    llamar("almacen_importar_antiguo", &json!({ "dir": dir })).await
}

/// Evento `datos`: cambió una colección (carga: su nombre, p. ej. `"pasadas"`).
pub fn al_cambiar_datos(f: impl FnMut(String) + 'static) {
    escuchar("datos", f);
}

/// Mantiene `senal` con la colección: la pide ahora y otra vez cada vez que llega `datos` con su nombre.
#[allow(dead_code)] // ayuda para pantallas que no usen el almacén compartido de `app::datos`
pub fn recargar_al_cambiar<T: DeserializeOwned + Send + Sync + 'static>(coleccion: &'static str, senal: RwSignal<Vec<T>>) {
    let pedir = move || {
        leptos::task::spawn_local(async move {
            match listar::<T>(coleccion).await {
                Ok(l) => senal.set(l),
                Err(e) => web_sys::console::warn_1(&format!("{coleccion}: {e}").into()),
            }
        })
    };
    pedir();
    al_cambiar_datos(move |c| {
        if c == coleccion {
            pedir();
        }
    });
}
