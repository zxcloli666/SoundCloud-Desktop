use std::ffi::c_void;
use std::ptr;

use x11_dl::xlib::{Display, Xlib};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ClientMessageEvent, ConnectionExt as _, EventMask, MapState,
};
use x11rb::rust_connection::RustConnection;

use crate::types::SurfaceError;

pub(crate) struct X11Atoms {
    pub net_wm_state: Atom,
    pub state_above: Atom,
    pub state_sticky: Atom,
    pub state_skip_taskbar: Atom,
    pub state_skip_pager: Atom,
    pub net_supported: Atom,
    pub kde_blur: Atom,
}

impl X11Atoms {
    pub(crate) fn load(conn: &RustConnection) -> Result<Self, SurfaceError> {
        Ok(Self {
            net_wm_state: intern(conn, b"_NET_WM_STATE")?,
            state_above: intern(conn, b"_NET_WM_STATE_ABOVE")?,
            state_sticky: intern(conn, b"_NET_WM_STATE_STICKY")?,
            state_skip_taskbar: intern(conn, b"_NET_WM_STATE_SKIP_TASKBAR")?,
            state_skip_pager: intern(conn, b"_NET_WM_STATE_SKIP_PAGER")?,
            net_supported: intern(conn, b"_NET_SUPPORTED")?,
            kde_blur: intern(conn, b"_KDE_NET_WM_BLUR_BEHIND_REGION")?,
        })
    }
}

pub(crate) fn intern(conn: &RustConnection, name: &[u8]) -> Result<Atom, SurfaceError> {
    conn.intern_atom(false, name)
        .map_err(|e| SurfaceError::Platform(e.to_string()))?
        .reply()
        .map(|r| r.atom)
        .map_err(|e| SurfaceError::Platform(e.to_string()))
}

pub(crate) fn check_supported_atom(
    conn: &RustConnection,
    root: u32,
    prop: Atom,
    target: Atom,
) -> bool {
    let Ok(cookie) = conn.get_property(false, root, prop, AtomEnum::ATOM, 0, 1024) else {
        return false;
    };
    let Ok(reply) = cookie.reply() else {
        return false;
    };
    reply
        .value32()
        .is_some_and(|mut iter| iter.any(|atom| atom == target))
}

pub(crate) fn send_wm_state(
    conn: &RustConnection,
    root: u32,
    window: u32,
    net_wm_state: Atom,
    action: u32,
    atom1: Atom,
    atom2: Atom,
) -> Result<(), SurfaceError> {
    let ev = ClientMessageEvent::new(32, window, net_wm_state, [action, atom1, atom2, 1, 0]);
    conn.send_event(
        false,
        root,
        EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
        ev,
    )
    .map_err(|e| SurfaceError::Platform(e.to_string()))?;
    conn.flush()
        .map_err(|e| SurfaceError::Platform(e.to_string()))
}

pub(crate) struct XlibSync {
    display: *mut Display,
    xlib: Option<Xlib>,
}

impl XlibSync {
    pub(crate) fn new(display: Option<*mut c_void>) -> Self {
        let display: *mut Display = display.map_or(ptr::null_mut(), <*mut c_void>::cast);
        let xlib = if display.is_null() {
            None
        } else {
            Xlib::open().ok()
        };
        Self { display, xlib }
    }

    pub(crate) fn sync(&self) {
        if let Some(xlib) = &self.xlib {
            unsafe {
                (xlib.XSync)(self.display, 0);
            }
        }
    }
}

pub(crate) fn window_ready_for_size(
    conn: &RustConnection,
    window: u32,
    width: u32,
    height: u32,
) -> bool {
    let viewable = conn
        .get_window_attributes(window)
        .ok()
        .and_then(|c| c.reply().ok())
        .is_some_and(|a| a.map_state == MapState::VIEWABLE);
    if !viewable {
        return false;
    }
    conn.get_geometry(window)
        .ok()
        .and_then(|c| c.reply().ok())
        .is_some_and(|g| {
            u32::from(g.width).abs_diff(width) <= 2 && u32::from(g.height).abs_diff(height) <= 2
        })
}
