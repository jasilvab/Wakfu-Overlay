//! Fechas en texto "AAAA-MM-DD" (día local), semanas ISO y nombres en español.

const MESES_CORTOS: [&str; 12] = ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic"];
const MESES: [&str; 12] =
    ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];

/// Hoy en hora local: "2026-11-12".
pub fn hoy() -> String {
    let d = js_sys::Date::new_0();
    format!("{:04}-{:02}-{:02}", d.get_full_year(), d.get_month() + 1, d.get_date())
}

/// Día local de una marca de tiempo unix (segundos): ("2026-11-12", "03:19").
pub fn fecha_de_ts(ts: i64) -> (String, String) {
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ts as f64 * 1000.0));
    (
        format!("{:04}-{:02}-{:02}", d.get_full_year(), d.get_month() + 1, d.get_date()),
        format!("{:02}:{:02}", d.get_hours(), d.get_minutes()),
    )
}

fn partes(fecha: &str) -> Option<(i64, u32, u32)> {
    let mut it = fecha.trim().split('-');
    let y = it.next()?.parse().ok()?;
    let m = it.next()?.parse().ok().filter(|m| (1..=12).contains(m))?;
    let d = it.next().map(|d| d.get(..2).unwrap_or(d).parse().ok()).unwrap_or(Some(1)).filter(|d| (1..=31).contains(d))?;
    Some((y, m, d))
}

/// Días desde el 1970-01-01 (algoritmo de H. Hinnant).
fn dias_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = i64::from(m);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn texto(z: i64) -> String {
    let (y, m, d) = civil(z);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Suma (o resta) días a una fecha.
pub fn sumar_dias(fecha: &str, n: i64) -> String {
    match partes(fecha) {
        Some((y, m, d)) => texto(dias_civil(y, m, d) + n),
        None => fecha.to_string(),
    }
}

/// Día de la semana: lunes = 0 … domingo = 6.
pub fn dia_semana(fecha: &str) -> Option<u32> {
    let (y, m, d) = partes(fecha)?;
    Some((dias_civil(y, m, d) + 3).rem_euclid(7) as u32)
}

/// Semana ISO de una fecha: "2026-W46".
pub fn semana_iso(fecha: &str) -> String {
    let Some((y, m, d)) = partes(fecha) else { return String::new() };
    let z = dias_civil(y, m, d);
    let jueves = z - (z + 3).rem_euclid(7) + 3;
    let (ay, _, _) = civil(jueves);
    let semana = (jueves - dias_civil(ay, 1, 1)) / 7 + 1;
    format!("{ay}-W{semana:02}")
}

/// "11 nov" (vacío → "—").
pub fn fmt_dia(fecha: &str) -> String {
    match partes(fecha) {
        Some((_, m, d)) => format!("{d} {}", MESES_CORTOS[(m - 1) as usize]),
        None => "—".into(),
    }
}

/// "noviembre de 2026" para un mes "2026-11".
pub fn nombre_mes(mes: &str) -> String {
    match partes(mes) {
        Some((y, m, _)) => format!("{} de {y}", MESES[(m - 1) as usize]),
        None => mes.to_string(),
    }
}

/// Días de un mes "2026-11".
pub fn dias_mes(mes: &str) -> u32 {
    match partes(mes) {
        Some((y, m, _)) => {
            let (sy, sm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
            (dias_civil(sy, sm, 1) - dias_civil(y, m, 1)) as u32
        }
        None => 30,
    }
}

/// El mes "AAAA-MM" desplazado `delta` meses.
pub fn mover_mes(mes: &str, delta: i32) -> String {
    match partes(mes) {
        Some((y, m, _)) => {
            let total = y * 12 + i64::from(m) - 1 + i64::from(delta);
            format!("{:04}-{:02}", total.div_euclid(12), total.rem_euclid(12) + 1)
        }
        None => mes.to_string(),
    }
}
