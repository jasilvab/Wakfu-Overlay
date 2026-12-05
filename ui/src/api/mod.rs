//! Puente con el back: llamar a comandos de Tauri y escuchar sus eventos.
//!
//! Cada función de la app tiene su archivo aquí (`api/almacen.rs`, `api/builds.rs`…) con
//! funciones tipadas que llaman a [`llamar`]. Los comandos están documentados en `docs/comandos/`.

pub mod almacen;
pub mod botin;
pub mod builds;
pub mod catalogo;
pub mod combate;
pub mod overlay;
pub mod pasadas;
pub mod wakfuli;

use serde::de::DeserializeOwned;
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = invoke, catch)]
    async fn tauri_invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"], js_name = listen, catch)]
    async fn tauri_listen(evento: &str, f: &Closure<dyn FnMut(JsValue)>) -> Result<JsValue, JsValue>;
}

/// ¿Corre dentro de la app de escritorio? (en un navegador normal no hay back)
pub fn hay_back() -> bool {
    web_sys::window()
        .and_then(|w| js_sys::Reflect::get(&w, &JsValue::from_str("__TAURI__")).ok())
        .is_some_and(|v| !v.is_undefined())
}

fn a_js<T: Serialize>(v: &T) -> Result<JsValue, String> {
    v.serialize(&serde_wasm_bindgen::Serializer::json_compatible()).map_err(|e| e.to_string())
}

fn texto_error(e: JsValue) -> String {
    e.as_string().unwrap_or_else(|| format!("{e:?}"))
}

/// Llama a un comando del back. `args` es un struct o mapa con los argumentos en snake_case.
pub async fn llamar<A: Serialize, R: DeserializeOwned>(cmd: &str, args: &A) -> Result<R, String> {
    if !hay_back() {
        return Err("Esta pantalla necesita la app de escritorio.".into());
    }
    let v = tauri_invoke(cmd, a_js(args)?).await.map_err(texto_error)?;
    serde_wasm_bindgen::from_value(v).map_err(|e| format!("respuesta de {cmd} inesperada: {e}"))
}

/// Llama a un comando sin argumentos.
pub async fn llamar0<R: DeserializeOwned>(cmd: &str) -> Result<R, String> {
    llamar(cmd, &serde_json::json!({})).await
}

/// Escucha un evento del back durante toda la vida de la página.
pub fn escuchar<T: DeserializeOwned + 'static>(evento: &'static str, mut f: impl FnMut(T) + 'static) {
    if !hay_back() {
        return;
    }
    let cb = Closure::<dyn FnMut(JsValue)>::new(move |ev: JsValue| {
        let carga = js_sys::Reflect::get(&ev, &JsValue::from_str("payload")).unwrap_or(JsValue::NULL);
        match serde_wasm_bindgen::from_value::<T>(carga) {
            Ok(v) => f(v),
            Err(e) => web_sys::console::warn_1(&format!("evento {evento}: {e}").into()),
        }
    });
    wasm_bindgen_futures::spawn_local(async move {
        let _ = tauri_listen(evento, &cb).await;
        cb.forget(); // vive mientras viva la página
    });
}

/// Manda un mensaje a la terminal del back (para errores y comprobaciones).
pub fn registro(msg: impl Into<String>) {
    let msg = msg.into();
    wasm_bindgen_futures::spawn_local(async move {
        let _: Result<(), String> = llamar("app_registro", &serde_json::json!({ "msg": msg })).await;
    });
}

/// Base de las URLs de imágenes y datos del proyecto (protocolo wo:// del back).
pub fn recurso(ruta: &str) -> String {
    let win = web_sys::window().and_then(|w| w.navigator().user_agent().ok()).unwrap_or_default().contains("Windows");
    if win {
        format!("http://wo.localhost/{ruta}")
    } else {
        format!("wo://localhost/{ruta}")
    }
}
