//! Formato de números, duraciones, iniciales y colores (igual que el overlay anterior).

const RESERVA: [&str; 6] = ["#4F8EF7", "#F2994A", "#27AE60", "#EB5757", "#9B51E0", "#2DB7C4"];

/// Redondeo de JavaScript (`Math.round`: las mitades hacia arriba).
pub fn redondear(x: f64) -> i64 {
    (x + 0.5).floor() as i64
}

/// 12500 → "12.500"
pub fn miles(n: i64) -> String {
    let digitos = n.unsigned_abs().to_string();
    let mut s = String::with_capacity(digitos.len() + digitos.len() / 3 + 1);
    if n < 0 {
        s.push('-');
    }
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i) % 3 == 0 {
            s.push('.');
        }
        s.push(c);
    }
    s
}

/// 95 → "1:35"
pub fn duracion(s: i64) -> String {
    let s = s.max(0);
    format!("{}:{:02}", s / 60, s % 60)
}

/// "Jalató blanco" → "JB", "Logolidas" → "LO"
pub fn iniciales(nombre: &str) -> String {
    let palabras: Vec<&str> = nombre.split_whitespace().collect();
    let s: String = if palabras.len() > 1 {
        palabras.iter().take(2).filter_map(|p| p.chars().next()).collect()
    } else {
        nombre.trim().chars().take(2).collect()
    };
    s.to_uppercase()
}

/// Color de reserva a partir del nombre (para quien no tiene clase).
pub fn color_nombre(nombre: &str) -> &'static str {
    let suma: u64 = nombre.chars().map(|c| c as u64).sum();
    RESERVA[(suma % RESERVA.len() as u64) as usize]
}

/// Aclara un color "#RRGGBB" mezclándolo con blanco (k = 0…1).
pub fn aclarar(hex: &str, k: f64) -> String {
    let Ok(n) = u32::from_str_radix(hex.trim_start_matches('#'), 16) else {
        return "#fff".into();
    };
    let mezcla = |c: u32| redondear(c as f64 + (255.0 - c as f64) * k);
    format!("rgb({},{},{})", mezcla(n >> 16), mezcla((n >> 8) & 255), mezcla(n & 255))
}

/// Porcentaje redondeado de `parte` sobre `total` (total 0 cuenta como 1).
pub fn pct(parte: i64, total: i64) -> i64 {
    let t = if total == 0 { 1 } else { total };
    redondear(100.0 * parte as f64 / t as f64)
}
