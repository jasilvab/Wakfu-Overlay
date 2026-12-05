//! Parámetros de la URL y rutas de los archivos de `assets/`.

/// Un parámetro de la URL de la página (`?demo=1&assets=…`), ya decodificado.
pub fn parametro(nombre: &str) -> Option<String> {
    let busqueda = web_sys::window()?.location().search().ok()?;
    busqueda.trim_start_matches('?').split('&').find_map(|par| {
        let (k, v) = par.split_once('=').unwrap_or((par, ""));
        (k == nombre).then(|| js_sys::decode_uri_component(v).ok().and_then(|s| s.as_string()).unwrap_or_else(|| v.to_string()))
    })
}

/// URL de un archivo de `assets/` (`"img/clases/9.png"`).
///
/// En la app de escritorio es el esquema `wo://` del back ([`crate::api::recurso`]). En un navegador
/// normal (pruebas) se puede servir `assets/` aparte y pasar su URL con `&assets=http://localhost:PUERTO/`.
pub fn recurso(ruta: &str) -> String {
    match parametro("assets").filter(|b| !b.is_empty()) {
        Some(base) if base.ends_with('/') => format!("{base}{ruta}"),
        Some(base) => format!("{base}/{ruta}"),
        None => crate::api::recurso(ruta),
    }
}
