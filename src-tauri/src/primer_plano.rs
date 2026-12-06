//! Decide si el overlay se ve a partir de cada lectura de la ventana activa (cada 250 ms).
//!
//! No basta con «¿la ventana activa es Wakfu?»: el overlay desaparecería sin motivo mientras juegas.
//!
//! - **Tocar el overlay** puede quitarle la activación a Wakfu (KWin en Wayland, ventanas sin
//!   gestor…). Mientras el ratón está sobre el overlay, o lo estuvo hace poco, sigues en el juego.
//!   Si la activación pasó a «ninguna ventana» (lo que hace KWin), sigues en el juego hasta que se
//!   active otra ventana; si pasó a una ventana real de otro programa, solo cuenta el margen.
//! - **Parpadeos**: la activación a veces pasa un instante por otra ventana (o por ninguna) y
//!   vuelve a Wakfu. Para salir del juego hacen falta [`LECTURAS_PARA_SALIR`] lecturas seguidas
//!   fuera de él; para entrar basta una.
//!
//! Solo es lógica: no habla con ninguna ventana (eso lo hace `hilos::vigilar_juego`).

/// Lecturas seguidas fuera de Wakfu antes de ocultar el overlay (× 250 ms).
pub const LECTURAS_PARA_SALIR: u32 = 3;

/// Id de ventana cuando no hay ninguna activa (en XWayland, lo que queda al activarse una ventana
/// de Wayland, como el propio overlay en KWin).
const SIN_VENTANA: u32 = 0;

/// Resultado de una lectura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lectura {
    /// el overlay debe verse
    pub juego: bool,
    /// `Some(v)` si cambió lo que se ve (hay que avisar a la interfaz)
    pub cambio: Option<bool>,
    /// esta lectura se dio por buena gracias a un toque en el overlay (la primera vez)
    pub por_toque: bool,
}

#[derive(Debug, Default)]
pub struct Vigia {
    visto: Option<bool>,
    /// ventana que se activó al tocar el overlay: mientras siga activa, se sigue en el juego
    por_overlay: Option<u32>,
    /// lecturas seguidas fuera de Wakfu
    fuera: u32,
}

impl Vigia {
    pub fn new() -> Self {
        Self::default()
    }

    /// Lo que se ve ahora (None antes de la primera lectura).
    #[cfg(test)]
    pub fn visto(&self) -> Option<bool> {
        self.visto
    }

    /// `es_wakfu`: la ventana activa es el juego. `ventana`: su id (0 = ninguna).
    /// `tocando`: el ratón está o estuvo hace poco sobre el overlay.
    pub fn leer(&mut self, es_wakfu: bool, ventana: u32, tocando: bool) -> Lectura {
        let mut por_toque = false;
        let juego = if es_wakfu {
            self.por_overlay = None;
            self.fuera = 0;
            true
        } else if self.visto == Some(true) && ventana == SIN_VENTANA && self.por_overlay == Some(SIN_VENTANA) {
            // la activación sigue «en ninguna» desde que se tocó el overlay
            self.fuera = 0;
            true
        } else if self.visto == Some(true) && tocando {
            // Solo se recuerda la ventana si es «ninguna» (lo que hace KWin al tocar el overlay).
            // Una ventana real de otro programa (Alt+Tab con el ratón encima) solo tiene el margen
            // del toque: al caducar, se sale con normalidad.
            por_toque = self.por_overlay.is_none();
            self.por_overlay = (ventana == SIN_VENTANA).then_some(SIN_VENTANA);
            self.fuera = 0;
            true
        } else {
            self.por_overlay = None;
            if self.visto == Some(true) {
                self.fuera += 1;
                self.fuera < LECTURAS_PARA_SALIR
            } else {
                false
            }
        };
        if !juego {
            self.fuera = 0;
        }
        let cambio = (self.visto != Some(juego)).then_some(juego);
        self.visto = Some(juego);
        Lectura { juego, cambio, por_toque }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const WAKFU: u32 = 10;
    const OTRA: u32 = 20;
    const NINGUNA: u32 = 0;

    fn en_juego() -> Vigia {
        let mut v = Vigia::new();
        assert_eq!(v.leer(true, WAKFU, false).cambio, Some(true));
        v
    }

    #[test]
    fn entrar_es_inmediato() {
        let mut v = Vigia::new();
        assert_eq!(v.leer(false, OTRA, false), Lectura { juego: false, cambio: Some(false), por_toque: false });
        assert_eq!(v.leer(true, WAKFU, false), Lectura { juego: true, cambio: Some(true), por_toque: false });
    }

    #[test]
    fn un_parpadeo_no_oculta() {
        let mut v = en_juego();
        assert!(v.leer(false, NINGUNA, false).juego);
        assert!(v.leer(true, WAKFU, false).juego);
        // el contador vuelve a empezar tras volver a Wakfu
        assert!(v.leer(false, OTRA, false).juego);
        assert!(v.leer(false, OTRA, false).juego);
        assert_eq!(v.visto(), Some(true));
    }

    #[test]
    fn salir_de_verdad_oculta_tras_varias_lecturas() {
        let mut v = en_juego();
        for _ in 1..LECTURAS_PARA_SALIR {
            let l = v.leer(false, OTRA, false);
            assert!(l.juego && l.cambio.is_none());
        }
        assert_eq!(v.leer(false, OTRA, false), Lectura { juego: false, cambio: Some(false), por_toque: false });
        // y sigue oculto sin repetir el aviso
        assert_eq!(v.leer(false, OTRA, false).cambio, None);
    }

    #[test]
    fn tocar_el_overlay_mantiene_el_juego_mientras_siga_esa_ventana() {
        let mut v = en_juego();
        let l = v.leer(false, NINGUNA, true);
        assert!(l.juego && l.por_toque);
        // el ratón ya se fue, pero la activación sigue en la ventana que salió al tocarlo
        for _ in 0..20 {
            let l = v.leer(false, NINGUNA, false);
            assert!(l.juego && !l.por_toque && l.cambio.is_none());
        }
        // si luego se activa otra ventana distinta, sí se sale (con el margen de parpadeo)
        for _ in 1..LECTURAS_PARA_SALIR {
            assert!(v.leer(false, OTRA, false).juego);
        }
        assert!(!v.leer(false, OTRA, false).juego);
    }

    #[test]
    fn tocar_no_hace_aparecer_el_overlay_fuera_del_juego() {
        let mut v = Vigia::new();
        assert!(!v.leer(false, OTRA, true).juego);
        assert!(!v.leer(false, OTRA, true).juego);
    }

    #[test]
    fn foco_ajeno_estable_se_oculta_tras_expirar_el_toque() {
        let mut v = en_juego();
        assert!(v.leer(false, OTRA, true).juego);
        for _ in 1..LECTURAS_PARA_SALIR {
            assert!(v.leer(false, OTRA, false).juego);
        }
        assert_eq!(v.leer(false, OTRA, false).cambio, Some(false));
    }

    #[test]
    fn una_interaccion_interrumpe_la_racha_de_lecturas_fuera() {
        let mut v = en_juego();
        for _ in 1..LECTURAS_PARA_SALIR {
            assert!(v.leer(false, OTRA, false).juego);
        }
        assert!(v.leer(false, NINGUNA, true).juego);
        assert!(v.leer(false, NINGUNA, false).juego);
        for _ in 1..LECTURAS_PARA_SALIR {
            assert_eq!(v.leer(false, OTRA, false).cambio, None);
        }
        assert_eq!(v.leer(false, OTRA, false).cambio, Some(false));
    }

    #[test]
    fn volver_a_wakfu_tras_ocultarse_avisa_una_vez() {
        let mut v = en_juego();
        for _ in 0..LECTURAS_PARA_SALIR {
            v.leer(false, OTRA, false);
        }
        assert_eq!(v.visto(), Some(false));
        assert_eq!(v.leer(true, WAKFU, false).cambio, Some(true));
        assert_eq!(v.leer(true, WAKFU, false).cambio, None);
    }

    #[test]
    fn volver_a_wakfu_olvida_la_ventana_del_toque() {
        let mut v = en_juego();
        assert!(v.leer(false, NINGUNA, true).juego);
        assert!(v.leer(true, WAKFU, false).juego);
        for _ in 1..LECTURAS_PARA_SALIR {
            assert!(v.leer(false, NINGUNA, false).juego);
        }
        assert!(!v.leer(false, NINGUNA, false).juego);
    }
}
