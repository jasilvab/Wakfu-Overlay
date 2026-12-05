"""Datos estáticos del juego: clases (breed), elementos y palabras de ruido."""

# El número "breed" aparece en las líneas "join the fight" de wakfu.log.
BREEDS = {
    1: "Feca", 2: "Osamodas", 3: "Anutrof", 4: "Sram", 5: "Xelor", 6: "Zurcarák",
    7: "Aniripsa", 8: "Yopuka", 9: "Ocra", 10: "Sadida", 11: "Sacrógrito", 12: "Pandawa",
    13: "Tymador", 14: "Zobal", 15: "Uginak", 16: "Steamer", 18: "Selatrop", 19: "Hipermago",
}

CLASS_COLORS = {
    "Feca": "#C9A227", "Osamodas": "#6FA35A", "Anutrof": "#D8B04A", "Sram": "#8E7CC3",
    "Xelor": "#4A7FD6", "Zurcarák": "#E0883B", "Aniripsa": "#E36FA8", "Yopuka": "#E04B3A",
    "Ocra": "#5DAF6B", "Sadida": "#3E9E57", "Sacrógrito": "#B5332B", "Pandawa": "#4FB3A6",
    "Tymador": "#9C6B3F", "Zobal": "#C76AD8", "Uginak": "#A0703E", "Steamer": "#3FA5C9",
    "Selatrop": "#3BC0B0", "Hipermago": "#5A6FE0",
}

# Normaliza el elemento (ES/FR/EN/PT) a una clave común.
ELEMENTS = {
    "fuego": "fuego", "feu": "fuego", "fire": "fuego", "fogo": "fuego",
    "agua": "agua", "eau": "agua", "water": "agua", "água": "agua",
    "tierra": "tierra", "terre": "tierra", "earth": "tierra", "terra": "tierra",
    "aire": "aire", "air": "aire", "ar": "aire",
    "luz": "luz", "lumière": "luz", "light": "luz",
    "estasis": "estasis", "stase": "estasis", "stasis": "estasis", "estase": "estasis",
    "neutral": "neutral", "neutre": "neutral", "neutro": "neutral",
}

ELEMENT_COLORS = {
    "fuego": "#F06A3C", "agua": "#4AA8F0", "tierra": "#8BB94A", "aire": "#B28CF0",
    "luz": "#F2D24C", "estasis": "#7C5CBF", "neutral": "#A0A4AB",
}

# Etiquetas entre paréntesis que NO son la fuente del daño.
NOISE_TAGS = {
    "crítico", "critique", "critical", "critical hit", "crítica",
    "bloqueo", "block", "parade", "anticipación", "anticipation",
    "espalda", "dos", "backstab", "lateral", "sidestab",
}


def is_noise(tag: str) -> bool:
    t = tag.strip().strip("¡!").strip().lower()
    return t in NOISE_TAGS or (tag.startswith("¡") and tag.endswith("!"))


def element_of(tag: str) -> str | None:
    """'neutral - robo de vida' -> 'neutral'; 'agua' -> 'agua'; otra cosa -> None."""
    head = tag.split(" - ")[0].strip().lower()
    return ELEMENTS.get(head)
