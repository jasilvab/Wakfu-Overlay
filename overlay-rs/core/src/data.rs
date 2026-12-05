//! Datos fijos del juego: clases (breed), elementos y etiquetas que no son fuente de daño.

/// El número "breed" aparece en las líneas "join the fight" de wakfu.log.
pub fn breed_name(breed: i32) -> Option<&'static str> {
    Some(match breed {
        1 => "Feca",
        2 => "Osamodas",
        3 => "Anutrof",
        4 => "Sram",
        5 => "Xelor",
        6 => "Zurcarák",
        7 => "Aniripsa",
        8 => "Yopuka",
        9 => "Ocra",
        10 => "Sadida",
        11 => "Sacrógrito",
        12 => "Pandawa",
        13 => "Tymador",
        14 => "Zobal",
        15 => "Uginak",
        16 => "Steamer",
        18 => "Selatrop",
        19 => "Hipermago",
        _ => return None,
    })
}

pub fn class_color(class: &str) -> Option<&'static str> {
    Some(match class {
        "Feca" => "#C9A227",
        "Osamodas" => "#6FA35A",
        "Anutrof" => "#D8B04A",
        "Sram" => "#8E7CC3",
        "Xelor" => "#4A7FD6",
        "Zurcarák" => "#E0883B",
        "Aniripsa" => "#E36FA8",
        "Yopuka" => "#E04B3A",
        "Ocra" => "#5DAF6B",
        "Sadida" => "#3E9E57",
        "Sacrógrito" => "#B5332B",
        "Pandawa" => "#4FB3A6",
        "Tymador" => "#9C6B3F",
        "Zobal" => "#C76AD8",
        "Uginak" => "#A0703E",
        "Steamer" => "#3FA5C9",
        "Selatrop" => "#3BC0B0",
        "Hipermago" => "#5A6FE0",
        _ => return None,
    })
}

/// Normaliza el elemento (ES/FR/EN/PT) a una clave común.
fn element_key(word: &str) -> Option<&'static str> {
    Some(match word {
        "fuego" | "feu" | "fire" | "fogo" => "fuego",
        "agua" | "eau" | "water" | "água" => "agua",
        "tierra" | "terre" | "earth" | "terra" => "tierra",
        "aire" | "air" | "ar" => "aire",
        "luz" | "lumière" | "light" => "luz",
        "estasis" | "stase" | "stasis" | "estase" => "estasis",
        "neutral" | "neutre" | "neutro" => "neutral",
        _ => return None,
    })
}

/// 'neutral - robo de vida' -> 'neutral'; 'agua' -> 'agua'; otra cosa -> None.
pub fn element_of(tag: &str) -> Option<&'static str> {
    let head = tag.split(" - ").next().unwrap_or("").trim().to_lowercase();
    element_key(&head)
}

const NOISE_TAGS: &[&str] = &[
    "crítico",
    "critique",
    "critical",
    "critical hit",
    "crítica",
    "bloqueo",
    "block",
    "parade",
    "anticipación",
    "anticipation",
    "espalda",
    "dos",
    "backstab",
    "lateral",
    "sidestab",
];

/// Etiquetas entre paréntesis que NO son la fuente del daño.
pub fn is_noise(tag: &str) -> bool {
    let t = tag.trim().trim_matches(|c| c == '¡' || c == '!').trim().to_lowercase();
    NOISE_TAGS.contains(&t.as_str()) || (tag.starts_with('¡') && tag.ends_with('!'))
}
