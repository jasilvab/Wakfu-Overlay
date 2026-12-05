//! Plantillas de texto de los datos del juego (`actions.json`, títulos de tipos…).
//!
//! Ejemplos reales:
//! - `"[#charac HP] [#1] PdV"`
//! - `"[#charac DMG_IN_PERCENT] {[~3]?[#1] Dominio [#3]:[#1] Dominio en [#2] elemento{[>2]?s:}}"`
//! - `"Hacha{[~1]?s:} (Dos manos)"`
//!
//! Gramática (deducida de los datos):
//! - `[#N]`: valor del parámetro N (`params[2(N-1)] + params[2(N-1)+1] × nivel`).
//! - `[#charac X]`, `[elN]`, `[ecnbi]`…: marcas para el cliente; aquí se quitan.
//! - `{COND?SI:NO}` (anidable). COND es `[~N]` (existe el parámetro N), `[+N]`/`[-N]` (existe),
//!   `[opN]` (parámetro N op 1, p. ej. `[>2]`: «#2 > 1») o `[AopN]` (A op parámetro N, p. ej. `[4<3]`).

/// Valor del parámetro `n` (1, 2, 3…) a un nivel.
pub fn parametro(params: &[f64], n: usize, nivel: u32) -> Option<f64> {
    if n == 0 {
        return None;
    }
    let i = 2 * (n - 1);
    let base = *params.get(i)?;
    let por_nivel = params.get(i + 1).copied().unwrap_or(0.0);
    Some(base + por_nivel * nivel as f64)
}

/// Número sin decimales si es entero; si no, con hasta dos.
pub fn numero(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Rellena una plantilla con los parámetros de un efecto a un nivel.
pub fn rellenar(plantilla: &str, params: &[f64], nivel: u32) -> String {
    let chars: Vec<char> = plantilla.chars().collect();
    let mut i = 0;
    let texto = trozo(&chars, &mut i, params, nivel, &[]);
    let mut limpio = String::with_capacity(texto.len());
    let mut espacio = false;
    for c in texto.chars() {
        if c.is_whitespace() {
            if !espacio && !limpio.is_empty() {
                limpio.push(' ');
            }
            espacio = true;
        } else {
            limpio.push(c);
            espacio = false;
        }
    }
    limpio.trim().to_string()
}

/// Procesa hasta encontrar uno de los caracteres de `fin` (sin consumirlo) o el final.
fn trozo(c: &[char], i: &mut usize, params: &[f64], nivel: u32, fin: &[char]) -> String {
    let mut out = String::new();
    while *i < c.len() {
        let ch = c[*i];
        if fin.contains(&ch) {
            break;
        }
        match ch {
            '[' => {
                let (marca, siguiente) = leer_corchete(c, *i);
                *i = siguiente;
                if let Some(n) = marca.strip_prefix('#') {
                    if let Ok(n) = n.trim().parse::<usize>() {
                        if let Some(v) = parametro(params, n, nivel) {
                            out.push_str(&numero(v));
                        }
                    }
                    // "[#charac X]" y demás: se quitan
                }
                // "[el0]", "[ecnbi]"…: se quitan
            }
            '{' => {
                *i += 1;
                out.push_str(&condicional(c, i, params, nivel));
            }
            _ => {
                out.push(ch);
                *i += 1;
            }
        }
    }
    out
}

/// `[...]` empezando en `i`: (contenido, posición tras el `]`).
fn leer_corchete(c: &[char], i: usize) -> (String, usize) {
    let mut j = i + 1;
    let mut s = String::new();
    while j < c.len() && c[j] != ']' {
        s.push(c[j]);
        j += 1;
    }
    (s, (j + 1).min(c.len()))
}

/// Tras `{`: `COND?SI:NO}`. Deja `i` tras el `}`.
fn condicional(c: &[char], i: &mut usize, params: &[f64], nivel: u32) -> String {
    let mut cond = true;
    if *i < c.len() && c[*i] == '[' {
        let (marca, siguiente) = leer_corchete(c, *i);
        *i = siguiente;
        cond = evaluar(&marca, params, nivel);
    }
    if *i < c.len() && c[*i] == '?' {
        *i += 1;
    }
    let si = trozo(c, i, params, nivel, &[':', '}']);
    let mut no = String::new();
    if *i < c.len() && c[*i] == ':' {
        *i += 1;
        no = trozo(c, i, params, nivel, &['}']);
    }
    if *i < c.len() && c[*i] == '}' {
        *i += 1;
    }
    if cond {
        si
    } else {
        no
    }
}

fn evaluar(cond: &str, params: &[f64], nivel: u32) -> bool {
    let cond = cond.trim();
    let mut chars = cond.char_indices().peekable();
    // número a la izquierda (opcional)
    let mut fin_izq = 0;
    while let Some(&(p, ch)) = chars.peek() {
        if ch.is_ascii_digit() || ch == '.' {
            fin_izq = p + ch.len_utf8();
            chars.next();
        } else {
            break;
        }
    }
    let Some((p_op, op)) = chars.next() else {
        return false;
    };
    let resto = &cond[p_op + op.len_utf8()..];
    let Ok(n) = resto.trim().parse::<usize>() else {
        return false;
    };
    let valor = parametro(params, n, nivel);
    if fin_izq == 0 {
        return match op {
            '~' | '+' | '-' => valor.is_some(),
            '=' => valor.is_some_and(|v| (v - 1.0).abs() < 1e-9),
            '>' => valor.is_some_and(|v| v > 1.0),
            '<' => valor.is_some_and(|v| v < 1.0),
            _ => false,
        };
    }
    let Ok(izq) = cond[..fin_izq].parse::<f64>() else {
        return false;
    };
    let Some(v) = valor else {
        return false;
    };
    match op {
        '=' => (izq - v).abs() < 1e-9,
        '<' => izq < v,
        '>' => izq > v,
        _ => false,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn caracteristica_simple() {
        assert_eq!(rellenar("[#charac HP] [#1] PdV", &[81.0, 0.0, 1.0, 0.0], 104), "81 PdV");
        assert_eq!(rellenar("[#charac FEROCITY] [#1]% de golpe crítico", &[0.0, 0.06], 50), "3% de golpe crítico");
    }

    #[test]
    fn plural_y_elementos() {
        let p = "[#charac DMG_IN_PERCENT] {[~3]?[#1] Dominio [#3]:[#1] Dominio en [#2] elemento{[>2]?s:}}";
        assert_eq!(rellenar(p, &[23.0, 0.0, 1.0, 0.0], 104), "23 Dominio en 1 elemento");
        assert_eq!(rellenar(p, &[350.0, 0.0, 2.0, 0.0], 245), "350 Dominio en 2 elementos");
    }

    #[test]
    fn titulo_de_tipo_en_singular() {
        assert_eq!(rellenar("Hacha{[~1]?s:} (Dos manos)", &[], 0), "Hacha (Dos manos)");
        assert_eq!(rellenar("Bast{[~1]?ones:ón} (Una mano)", &[], 0), "Bastón (Una mano)");
        assert_eq!(rellenar("Bast{[~1]?ones:ón} (Una mano)", &[2.0], 0), "Bastones (Una mano)");
    }

    #[test]
    fn comparacion_con_numero_a_la_izquierda() {
        assert_eq!(rellenar("[#1] punto{[=1]?:s} de vida", &[1.0, 0.0], 0), "1 punto de vida");
        assert_eq!(rellenar("[#1] punto{[=1]?:s} de vida", &[5.0, 0.0], 0), "5 puntos de vida");
        assert_eq!(rellenar("a{[4<3]? lanzador:}", &[0.0, 0.0, 0.0, 0.0, 5.0, 0.0], 0), "a lanzador");
        assert_eq!(rellenar("{[99>3]?:x}", &[0.0, 0.0, 0.0, 0.0, 1.0, 0.0], 0), "");
    }
}
