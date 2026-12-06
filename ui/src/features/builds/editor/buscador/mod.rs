//! Buscador de equipables para una ranura: filtros a la izquierda y resultados a la derecha.
//!
//! - [`filtros`]: nombre, nivel mínimo y máximo (con franjas de un toque), rareza, categoría,
//!   características con su mínimo y el orden;
//! - [`resultados`]: las piezas, con lo que buscas resaltado y la diferencia con la que llevas.
//!
//! La búsqueda la hace el back (`catalogo_buscar`); aquí solo se arma el [`Filtro`].

mod filtros;
mod resultados;

use leptos::prelude::*;
use wakfu_modelo::catalogo::{Filtro, MinimoStat, ObjetoResumen, Orden};

use super::piezas::{indice, pieza_de};
use super::Borrador;
use crate::comun::{avisar_error, Modal};
use crate::features::builds::catalogo::{cat, nombre_ranura};
use crate::features::builds::fuente;

/// Piezas por página («Ver más» pide otras tantas).
const PAGINA: usize = 60;

/// Franja de nivel de 15 en 15 (1–20, 21–35 … 231–245), como los objetos y las mazmorras.
pub fn franja(nivel: u32) -> (u32, u32) {
    if nivel <= 20 {
        return (1, 20);
    }
    let i = (nivel.min(245) - 21) / 15;
    (21 + 15 * i, 35 + 15 * i)
}

/// Mínimo escrito por la persona: un número (los decimales se redondean). Vacío o no válido = `None`.
pub fn minimo(texto: &str) -> Option<i32> {
    let v = texto.trim().replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite())?;
    Some(v.round().clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32)
}

/// Lo que eligió la persona en los filtros (texto tal como lo escribe).
#[derive(Clone, Copy)]
pub struct Filtros {
    pub texto: RwSignal<String>,
    pub nivel_min: RwSignal<String>,
    pub nivel_max: RwSignal<String>,
    /// claves de rareza (vacío = todas)
    pub rarezas: RwSignal<Vec<String>>,
    /// tipos de objeto (vacío = todos los de la ranura)
    pub tipos: RwSignal<Vec<u32>>,
    /// características que debe tener: (clave, mínimo escrito; vacío = basta con que la tenga)
    pub stats: RwSignal<Vec<(String, String)>>,
    /// "" = nivel, "nombre" o la clave de una característica
    pub orden: RwSignal<String>,
    pub descendente: RwSignal<bool>,
    /// solo el dominio o la resistencia propios del elemento (sin el elemental ni el «en N elementos»)
    pub estricto: RwSignal<bool>,
    pub limite: RwSignal<usize>,
}

impl Filtros {
    fn nuevos(nivel: u32) -> Self {
        let (min, _) = franja(nivel);
        Filtros {
            texto: RwSignal::new(String::new()),
            nivel_min: RwSignal::new(min.to_string()),
            nivel_max: RwSignal::new(nivel.to_string()),
            rarezas: RwSignal::new(Vec::new()),
            tipos: RwSignal::new(Vec::new()),
            stats: RwSignal::new(Vec::new()),
            orden: RwSignal::new(String::new()),
            descendente: RwSignal::new(true),
            estricto: RwSignal::new(false),
            limite: RwSignal::new(PAGINA),
        }
    }

    /// Vuelve a los filtros de partida (la franja del personaje).
    pub fn limpiar(&self, nivel: u32) {
        let n = Filtros::nuevos(nivel);
        self.texto.set(String::new());
        self.nivel_min.set(n.nivel_min.get_untracked());
        self.nivel_max.set(n.nivel_max.get_untracked());
        self.rarezas.set(Vec::new());
        self.tipos.set(Vec::new());
        self.stats.set(Vec::new());
        self.orden.set(String::new());
        self.descendente.set(true);
        self.estricto.set(false);
    }

    /// Añade una característica a «debe tener»; si aún se ordena por nivel, pasa a ordenar por ella.
    pub fn anadir_stat(&self, clave: String) {
        if clave.is_empty() || self.stats.with_untracked(|l| l.iter().any(|(k, _)| *k == clave)) {
            return;
        }
        if self.orden.with_untracked(String::is_empty) {
            self.orden.set(clave.clone());
        }
        self.stats.update(|l| l.push((clave, String::new())));
    }

    /// El filtro para el back, sin el límite (para saber si cambió algo y volver a la primera página).
    fn filtro(&self, ranura: &str) -> Filtro {
        let numero = |s: RwSignal<String>| s.with(|t| t.trim().parse::<u32>().ok());
        let (mut con_stat, mut minimos) = (Vec::new(), Vec::new());
        self.stats.with(|l| {
            for (clave, min) in l {
                match minimo(min) {
                    Some(m) => minimos.push(MinimoStat { stat: clave.clone(), min: m }),
                    None => con_stat.push(clave.clone()),
                }
            }
        });
        let orden = self.orden.with(|o| match o.as_str() {
            "" => Orden::Nivel,
            "nombre" => Orden::Nombre,
            s => Orden::Stat(s.to_string()),
        });
        // por nombre, «mayor primero» (lo de partida) es de la A a la Z
        let descendente = if orden == Orden::Nombre { !self.descendente.get() } else { self.descendente.get() };
        Filtro {
            texto: self.texto.get(),
            ranura: Some(ranura.to_string()),
            tipos: self.tipos.get(),
            nivel_min: numero(self.nivel_min),
            nivel_max: numero(self.nivel_max),
            rarezas: self.rarezas.get(),
            con_stat,
            minimos,
            estricto: self.estricto.get(),
            orden,
            descendente,
            ..Default::default()
        }
    }
}

/// Lo que devolvió la última búsqueda.
#[derive(Clone, Default)]
pub struct Resultado {
    pub piezas: Vec<ObjetoResumen>,
    /// hay más piezas que las enseñadas
    pub hay_mas: bool,
    /// hay una búsqueda nueva en camino: la lista es la anterior (no se puede elegir de ella)
    pub cargando: bool,
}

#[component]
pub fn Buscador(ranura: String) -> impl IntoView {
    let br = expect_context::<Borrador>();
    let c = cat();
    let ranura = StoredValue::new(ranura);
    let f = Filtros::nuevos(br.nivel());
    let resultado = RwSignal::new(None::<Resultado>);
    let turno = StoredValue::new(0u64);
    let ultimo = StoredValue::new(None::<Filtro>);

    Effect::new(move |_| {
        let mut filtro = f.filtro(&ranura.get_value());
        // si cambió algún filtro, se vuelve a la primera página
        if ultimo.with_value(|u| u.as_ref() != Some(&filtro)) {
            ultimo.set_value(Some(filtro.clone()));
            f.limite.update_untracked(|l| *l = PAGINA);
        }
        let limite = f.limite.get();
        filtro.limite = Some(limite + 1);
        resultado.update(|r| {
            if let Some(r) = r {
                r.cargando = true;
            }
        });
        turno.update_value(|t| *t += 1);
        let mio = turno.get_value();
        leptos::task::spawn_local(async move {
            let r = fuente::buscar(&filtro).await;
            if turno.try_get_value() != Some(mio) {
                return;
            }
            let r = match r {
                Ok(mut piezas) => {
                    let hay_mas = piezas.len() > limite;
                    piezas.truncate(limite);
                    Resultado { piezas, hay_mas, cargando: false }
                }
                Err(e) => {
                    avisar_error(e);
                    Resultado::default()
                }
            };
            let _ = resultado.try_set(Some(r));
        });
    });

    let elegir = Callback::new(move |id: u32| {
        let r = ranura.get_value();
        leptos::task::spawn_local(async move {
            match fuente::objeto(id).await {
                Ok(Some(o)) => {
                    let dos_manos = c.tipos.with_untracked(|l| l.iter().any(|t| t.id == o.tipo && t.dos_manos));
                    c.poner(o.clone());
                    let nueva = pieza_de(&o, &r);
                    br.b.update(|x| {
                        match indice(&x.piezas, &r) {
                            Some(i) => x.piezas[i] = nueva,
                            None => x.piezas.push(nueva),
                        }
                        if r == "FIRST_WEAPON" && dos_manos {
                            x.piezas.retain(|p| p.ranura != "SECOND_WEAPON");
                        }
                        x.piezas.sort_by_key(|p| crate::features::builds::catalogo::orden_ranura(&p.ranura));
                    });
                    br.ranura.set(Some(r));
                    br.buscando.set(None);
                }
                Ok(None) => avisar_error("Esa pieza ya no está en el catálogo."),
                Err(e) => avisar_error(e),
            }
        });
    });

    view! {
        <Modal titulo=format!("Elegir {}", nombre_ranura(&ranura.get_value()).to_lowercase()) al_cerrar=move |_| br.buscando.set(None) ancho=true>
            <div class="busca">
                <filtros::Panel f=f ranura=ranura.get_value() />
                <resultados::Lista f=f ranura=ranura.get_value() resultado=resultado al_elegir=elegir />
            </div>
        </Modal>
    }
}

#[cfg(test)]
mod pruebas {
    use super::{franja, Filtros};
    use leptos::prelude::*;
    use wakfu_modelo::catalogo::MinimoStat;

    #[test]
    fn traduce_minimos_y_degrada_lo_que_no_es_numero_a_presencia() {
        Owner::new().with(|| {
            let f = Filtros::nuevos(104);
            f.stats.set(vec![
                ("pv".into(), " 81 ".into()),
                ("pa".into(), "".into()),
                ("pm".into(), "1.5".into()),
                ("pw".into(), "2147483648".into()),
                ("control".into(), "-2".into()),
                ("alcance".into(), "abc".into()),
            ]);

            let filtro = f.filtro("LEGS");
            // vacío o texto = basta con tenerla; los decimales se redondean y lo enorme se acota
            assert_eq!(filtro.con_stat, ["pa", "alcance"]);
            assert_eq!(
                filtro.minimos,
                vec![
                    MinimoStat { stat: "pv".into(), min: 81 },
                    MinimoStat { stat: "pm".into(), min: 2 },
                    MinimoStat { stat: "pw".into(), min: i32::MAX },
                    MinimoStat { stat: "control".into(), min: -2 },
                ]
            );
        });
    }

    #[test]
    fn minimos_escritos() {
        use super::minimo;
        assert_eq!(minimo(" 300 "), Some(300));
        assert_eq!(minimo("2,6"), Some(3));
        assert_eq!(minimo("-5"), Some(-5));
        assert_eq!(minimo(""), None);
        assert_eq!(minimo("mucho"), None);
        assert_eq!(minimo("1e20"), Some(i32::MAX));
    }

    #[test]
    fn franjas_de_quince() {
        assert_eq!(franja(1), (1, 20));
        assert_eq!(franja(20), (1, 20));
        assert_eq!(franja(21), (21, 35));
        assert_eq!(franja(230), (216, 230));
        assert_eq!(franja(231), (231, 245));
        assert_eq!(franja(245), (231, 245));
        assert_eq!(franja(999), (231, 245));
    }
}
