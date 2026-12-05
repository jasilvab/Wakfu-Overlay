//! Formato de números como en la app anterior (`toLocaleString("es-ES")`).

/// Cualquier número que se pueda enseñar con [`fmt`].
pub trait Numero {
    fn a_f64(self) -> f64;
}

macro_rules! numero {
    ($($t:ty),*) => { $(impl Numero for $t { fn a_f64(self) -> f64 { self as f64 } })* };
}
numero!(i32, i64, u32, u64, usize, f32, f64);

/// Redondea y separa los miles con punto como en es-ES: `8615`, `12.345`, `1.234.567`
/// (igual que el navegador, los números de 4 cifras no llevan punto).
pub fn fmt(n: impl Numero) -> String {
    let v = n.a_f64();
    if !v.is_finite() {
        return "0".into();
    }
    let r = (v + 0.5).floor();
    let neg = r < 0.0;
    let cifras = format!("{}", r.abs() as u64);
    let con_puntos = if cifras.len() <= 4 {
        cifras
    } else {
        let mut out = String::new();
        for (i, ch) in cifras.chars().enumerate() {
            if i > 0 && (cifras.len() - i) % 3 == 0 {
                out.push('.');
            }
            out.push(ch);
        }
        out
    };
    if neg && r != 0.0 {
        format!("-{con_puntos}")
    } else {
        con_puntos
    }
}

/// Un número con decimales como lo escribe JavaScript (`1.4`, `6.8`, `4`): sin ceros de más.
pub fn num_js(x: f64) -> String {
    let s = format!("{:.6}", x);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".into()
    } else {
        s.to_string()
    }
}

/// Un decimal con coma (`12,5`): el porcentaje del medidor.
pub fn fijo1(x: f64) -> String {
    format!("{:.1}", x).replace('.', ",")
}

/// La primera letra en mayúscula («fuego» → «Fuego»).
pub fn capitalizar(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(p) => p.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}
