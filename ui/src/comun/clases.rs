//! Clases del juego: color, emblema dibujado y número de clase (breed), y la pieza [`Emblem`].

use leptos::prelude::*;

use super::url::recurso;

/// Una clase del juego.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clase {
    /// nombre en español ("Ocra")
    pub nombre: &'static str,
    /// color de la clase ("#6CC27A")
    pub color: &'static str,
    /// emblema propio (no es arte de Ankama): trazo SVG de 24×24
    pub trazo: &'static str,
    /// número de clase del juego: la cara está en `assets/img/clases/<breed>.png`
    pub breed: u32,
}

/// Las 18 clases, en el orden de la app anterior.
pub const CLASES: [Clase; 18] = [
    Clase { nombre: "Feca", color: "#E3BE45", trazo: "M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6zM12 8v8M8 12h8", breed: 1 },
    Clase {
        nombre: "Osamodas",
        color: "#7FBF5A",
        trazo: "M6.5 11a2 2 0 1 0 0-4 2 2 0 0 0 0 4zM10 7a2 2 0 1 0 0-4 2 2 0 0 0 0 4zM14 7a2 2 0 1 0 0-4 2 2 0 0 0 0 4zM17.5 11a2 2 0 1 0 0-4 2 2 0 0 0 0 4zM12 21c-3 0-6-1.5-6-4s3-5 6-5 6 2.5 6 5-3 4-6 4z",
        breed: 2,
    },
    Clase {
        nombre: "Anutrof",
        color: "#D9B24A",
        trazo: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 6.5v11M14.5 9h-4a1.75 1.75 0 0 0 0 3.5h3a1.75 1.75 0 0 1 0 3.5h-4",
        breed: 3,
    },
    Clase {
        nombre: "Sram",
        color: "#A48FE0",
        trazo: "M12 3a7 7 0 0 0-7 7c0 2.6 1.4 4.2 3 5.2V19h8v-3.8c1.6-1 3-2.6 3-5.2a7 7 0 0 0-7-7zM9.5 10.5h.01M14.5 10.5h.01M10.5 19v2M13.5 19v2",
        breed: 4,
    },
    Clase { nombre: "Xelor", color: "#5C8FE6", trazo: "M6 3h12M6 21h12M7 3c0 5.5 10 6.5 10 18M17 3c0 5.5-10 6.5-10 18", breed: 5 },
    Clase { nombre: "Zurcarák", color: "#F0974A", trazo: "M5 5h14v14H5zM9 9h.01M15 9h.01M12 12h.01M9 15h.01M15 15h.01", breed: 6 },
    Clase { nombre: "Aniripsa", color: "#F07FB5", trazo: "M12 20s-7-4.5-7-10a4 4 0 0 1 7-2.5A4 4 0 0 1 19 10c0 5.5-7 10-7 10zM12 10v5M9.5 12.5h5", breed: 7 },
    Clase { nombre: "Yopuka", color: "#EE5A45", trazo: "M14.5 17.5L3 6V3h3l11.5 11.5M13 19l6-6M16 16l4 4M19 21l2-2", breed: 8 },
    Clase { nombre: "Ocra", color: "#6CC27A", trazo: "M6 3c6 3 6 15 0 18M6 3v18M6 12h14M16 8.5l4 3.5-4 3.5", breed: 9 },
    Clase { nombre: "Sadida", color: "#45B06A", trazo: "M5 21c0-9 5-16 15-17-1 10-8 15-15 17zM5 21l8-8", breed: 10 },
    Clase { nombre: "Sacrógrito", color: "#D9473F", trazo: "M12 3s6 7 6 11a6 6 0 0 1-12 0c0-4 6-11 6-11zM10 15a2 2 0 0 0 2 2", breed: 11 },
    Clase { nombre: "Pandawa", color: "#56C2B4", trazo: "M10 3h4v3a5 5 0 0 1 3 4.6V19a2 2 0 0 1-2 2H9a2 2 0 0 1-2-2v-8.4A5 5 0 0 1 10 6zM7 13h10", breed: 12 },
    Clase {
        nombre: "Tymador",
        color: "#D39A62",
        trazo: "M10 21a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM14.5 8.5l3-3M17.5 3.5v2M20.5 5.5h-2M19.8 3.2l-1.3 1.3",
        breed: 13,
    },
    Clase { nombre: "Zobal", color: "#C979DA", trazo: "M4 6c3-2 13-2 16 0 0 8-3 13-8 13S4 14 4 6zM8 10.5h2.5M13.5 10.5H16M10 15c1.3.8 2.7.8 4 0", breed: 14 },
    Clase { nombre: "Uginak", color: "#B98A55", trazo: "M4 20l3-15 5 5 5-5 3 15zM10 15h.01M14 15h.01M11 18h2", breed: 15 },
    Clase { nombre: "Steamer", color: "#47B3D6", trazo: "M12 8a2 2 0 1 0 0-4 2 2 0 0 0 0 4zM12 8v13M5 13a7 7 0 0 0 14 0M8 11H5M19 11h-3", breed: 16 },
    Clase { nombre: "Selatrop", color: "#3BC0B0", trazo: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8z", breed: 18 },
    Clase { nombre: "Hipermago", color: "#7C86F0", trazo: "M12 2l3 7 7 3-7 3-3 7-3-7-7-3 7-3z", breed: 19 },
];

/// Nombres de las clases (para los `<select>`).
pub const NOMBRES_CLASES: [&str; 18] = {
    let mut n = [""; 18];
    let mut i = 0;
    while i < 18 {
        n[i] = CLASES[i].nombre;
        i += 1;
    }
    n
};

/// La clase con ese nombre en español.
pub fn clase(nombre: &str) -> Option<&'static Clase> {
    CLASES.iter().find(|c| c.nombre == nombre)
}

/// La clase con ese número de clase del juego.
pub fn clase_por_breed(breed: i64) -> Option<&'static Clase> {
    CLASES.iter().find(|c| i64::from(c.breed) == breed)
}

/// Color de una clase; gris azulado si no se conoce.
pub fn color_clase(nombre: &str) -> &'static str {
    clase(nombre).map(|c| c.color).unwrap_or("#5E7890")
}

/// Cara de la clase: la imagen del juego (`assets/img/clases/<breed>.png`) y, si no carga, el emblema
/// dibujado sobre el color de la clase. Sin clase conocida, un hueco gris con un signo.
///
/// - `cls`: nombre de la clase ("" = sin clase);
/// - `size`: lado en píxeles (32 por defecto);
/// - `round`: redondo (si no, esquinas redondeadas al 30 %).
#[component]
pub fn Emblem(#[prop(into)] cls: String, #[prop(default = 32)] size: u32, #[prop(optional)] round: bool) -> impl IntoView {
    let k = clase(&cls);
    let roto = RwSignal::new(false);
    let img = k.map(|k| recurso(&format!("img/clases/{}.png", k.breed)));
    let con_img = img.is_some();
    let radio = if round { "50%".to_string() } else { format!("{}px", (f64::from(size) * 0.3).round()) };
    let estilo = format!("--c:{};width:{size}px;height:{size}px;border-radius:{radio}", k.map(|k| k.color).unwrap_or("#18304C"));
    let titulo = if cls.is_empty() { "Sin clase".to_string() } else { cls };
    let trazo = k.map(|k| k.trazo).unwrap_or("M12 8v.01M12 12v4");
    let lado_svg = (f64::from(size) * 0.6).round() as u32;
    let clase_css = move || {
        let mut c = String::from("emb");
        if k.is_none() {
            c.push_str(" none");
        }
        if con_img && !roto.get() {
            c.push_str(" has-img");
        }
        c
    };
    view! {
        <span class=clase_css style=estilo title=titulo>
            {move || match (&img, roto.get()) {
                (Some(src), false) => {
                    view! { <img src=src.clone() alt="" width=size height=size on:error=move |_| roto.set(true) /> }.into_any()
                }
                _ => {
                    view! {
                        <svg viewBox="0 0 24 24" width=lado_svg height=lado_svg aria-hidden="true">
                            <path d=trazo />
                        </svg>
                    }
                        .into_any()
                }
            }}
        </span>
    }
}
