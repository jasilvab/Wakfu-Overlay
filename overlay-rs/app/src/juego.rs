//! ¿Está Wakfu en primer plano? El overlay solo se ve encima del juego.
//!
//! En Linux se pregunta al servidor X (Wakfu va por XWayland) cuál es la ventana activa y se
//! mira su clase y el programa que la abrió. Solo se leen propiedades: no se toca ninguna ventana.
//! Si no hay servidor X (o en Windows/macOS, por ahora), el overlay se ve siempre.

#[cfg(target_os = "linux")]
mod imp {
    use std::fs;

    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{Atom, AtomEnum, ConnectionExt, Window};
    use x11rb::rust_connection::RustConnection;

    pub struct Detector {
        conn: RustConnection,
        root: Window,
        active: Atom,
        pid: Atom,
        name: Atom,
        utf8: Atom,
        me: u32,
    }

    /// Lo que se sabe de la ventana activa (para el registro).
    #[derive(PartialEq, Eq, Clone, Debug)]
    pub struct Activa {
        pub clase: String,
        pub titulo: String,
        pub pid: u32,
        pub juego: bool,
    }

    impl Detector {
        pub fn new() -> Option<Self> {
            let (conn, screen) = x11rb::connect(None).ok()?;
            let root = conn.setup().roots.get(screen)?.root;
            let atom = |n: &str| conn.intern_atom(false, n.as_bytes()).ok()?.reply().ok().map(|r| r.atom);
            let (active, pid, name, utf8) = (atom("_NET_ACTIVE_WINDOW")?, atom("_NET_WM_PID")?, atom("_NET_WM_NAME")?, atom("UTF8_STRING")?);
            Some(Detector { conn, root, active, pid, name, utf8, me: std::process::id() })
        }

        fn prop(&self, w: Window, prop: Atom, ty: Atom) -> Option<x11rb::protocol::xproto::GetPropertyReply> {
            self.conn.get_property(false, w, prop, ty, 0, 2048).ok()?.reply().ok()
        }

        fn card(&self, w: Window, prop: Atom, ty: Atom) -> Option<u32> {
            self.prop(w, prop, ty)?.value32()?.next()
        }

        pub fn activa(&self) -> Option<Activa> {
            let w = self.card(self.root, self.active, AtomEnum::WINDOW.into())?;
            if w == 0 {
                return Some(Activa { clase: String::new(), titulo: String::new(), pid: 0, juego: false });
            }
            let clase = self
                .prop(w, AtomEnum::WM_CLASS.into(), AtomEnum::STRING.into())
                .map(|r| String::from_utf8_lossy(&r.value).split('\0').filter(|s| !s.is_empty()).collect::<Vec<_>>().join("."))
                .unwrap_or_default();
            let titulo = self.prop(w, self.name, self.utf8).map(|r| String::from_utf8_lossy(&r.value).into_owned()).unwrap_or_default();
            let pid = self.card(w, self.pid, AtomEnum::CARDINAL.into()).unwrap_or(0);
            let juego = pid != self.me && es_wakfu(&clase, pid);
            Some(Activa { clase, titulo, pid, juego })
        }
    }

    fn es_overlay(s: &str) -> bool {
        s.contains("wakfu-overlay") || s.contains("wakfu_overlay") || s.contains("wakfu overlay")
    }

    /// La clase de la ventana o la línea de órdenes del programa dicen «wakfu» (y no es este overlay).
    fn es_wakfu(clase: &str, pid: u32) -> bool {
        let c = clase.to_lowercase();
        if c.contains("wakfu") && !es_overlay(&c) {
            return true;
        }
        if pid == 0 {
            return false;
        }
        let cmd = fs::read(format!("/proc/{pid}/cmdline")).map(|b| String::from_utf8_lossy(&b).to_lowercase()).unwrap_or_default();
        cmd.contains("wakfu") && !es_overlay(&cmd)
    }
}

#[cfg(target_os = "linux")]
pub use imp::{Activa, Detector};

#[cfg(not(target_os = "linux"))]
pub struct Detector;

#[cfg(not(target_os = "linux"))]
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct Activa {
    pub clase: String,
    pub titulo: String,
    pub pid: u32,
    pub juego: bool,
}

#[cfg(not(target_os = "linux"))]
impl Detector {
    pub fn new() -> Option<Self> {
        None
    }
    pub fn activa(&self) -> Option<Activa> {
        None
    }
}
