use std::ptr;

use x11rb::connection::Connection;
use x11rb::protocol::shm::{self, ConnectionExt as _};
use x11rb::protocol::xproto::ImageFormat;
use x11rb::rust_connection::RustConnection;

use crate::dirty::{PixelRect, copy_rgba_to_bgra_rect};
use crate::types::SurfaceError;

pub(crate) struct X11ShmBuffer {
    seg: shm::Seg,
    addr: *mut u8,
    byte_len: usize,
    width: u32,
    height: u32,
    initialized: bool,
}

impl X11ShmBuffer {
    pub(crate) fn probe(conn: &RustConnection) -> bool {
        conn.shm_query_version()
            .ok()
            .and_then(|c| c.reply().ok())
            .is_some()
    }

    pub(crate) fn allocate(
        conn: &RustConnection,
        width: u32,
        height: u32,
    ) -> Result<Self, SurfaceError> {
        let byte_len = (width as usize) * (height as usize) * 4;
        if byte_len == 0 {
            return Err(SurfaceError::Present("empty shm dimensions".into()));
        }
        let shmid = unsafe { libc::shmget(libc::IPC_PRIVATE, byte_len, libc::IPC_CREAT | 0o600) };
        if shmid < 0 {
            return Err(SurfaceError::Present("shmget failed".into()));
        }
        let ptr = unsafe { libc::shmat(shmid, ptr::null(), 0) };
        if ptr == (-1isize as *mut libc::c_void) || ptr.is_null() {
            unsafe {
                libc::shmctl(shmid, libc::IPC_RMID, ptr::null_mut());
            }
            return Err(SurfaceError::Present("shmat failed".into()));
        }
        let seg = conn
            .generate_id()
            .map_err(|e| SurfaceError::Present(e.to_string()))?;
        let attached = conn
            .shm_attach(seg, shmid as u32, false)
            .map_err(|e| SurfaceError::Present(e.to_string()))
            .and_then(|cookie| {
                cookie
                    .check()
                    .map_err(|e| SurfaceError::Present(e.to_string()))
            });
        unsafe {
            libc::shmctl(shmid, libc::IPC_RMID, ptr::null_mut());
        }
        if let Err(e) = attached {
            unsafe {
                libc::shmdt(ptr);
            }
            return Err(e);
        }
        Ok(Self {
            seg,
            addr: ptr.cast::<u8>(),
            byte_len,
            width,
            height,
            initialized: false,
        })
    }

    pub(crate) fn matches(&self, width: u32, height: u32) -> bool {
        self.width == width && self.height == height
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn present_rect(
        &mut self,
        conn: &RustConnection,
        window: u32,
        gc: u32,
        depth: u8,
        rgba_premul: &[u8],
        rect: PixelRect,
    ) -> Result<usize, SurfaceError> {
        let upload = if self.initialized {
            rect
        } else {
            PixelRect::full(self.width, self.height)
        };
        let dst = unsafe { std::slice::from_raw_parts_mut(self.addr, self.byte_len) };
        let stride = (self.width as usize) * 4;
        let copied = copy_rgba_to_bgra_rect(rgba_premul, self.width, dst, stride, upload);
        conn.shm_put_image(
            window,
            gc,
            self.width as u16,
            self.height as u16,
            upload.x as u16,
            upload.y as u16,
            upload.width as u16,
            upload.height as u16,
            upload.x as i16,
            upload.y as i16,
            depth,
            ImageFormat::Z_PIXMAP.into(),
            false,
            self.seg,
            0,
        )
        .map_err(|e| SurfaceError::Present(e.to_string()))?;
        conn.flush()
            .map_err(|e| SurfaceError::Present(e.to_string()))?;
        self.initialized = true;
        Ok(copied)
    }

    pub(crate) fn detach(self, conn: &RustConnection) {
        let _ = conn.shm_detach(self.seg);
        let _ = conn.flush();
        unsafe {
            libc::shmdt(self.addr.cast::<libc::c_void>());
        }
    }
}

pub(crate) struct X11Atoms {
    pub net_wm_state: x11rb::protocol::xproto::Atom,
    pub state_above: x11rb::protocol::xproto::Atom,
    pub state_sticky: x11rb::protocol::xproto::Atom,
    pub state_skip_taskbar: x11rb::protocol::xproto::Atom,
    pub state_skip_pager: x11rb::protocol::xproto::Atom,
    pub net_supported: x11rb::protocol::xproto::Atom,
    pub kde_blur: x11rb::protocol::xproto::Atom,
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

pub(crate) fn intern(
    conn: &RustConnection,
    name: &[u8],
) -> Result<x11rb::protocol::xproto::Atom, SurfaceError> {
    use x11rb::protocol::xproto::ConnectionExt as _;
    conn.intern_atom(false, name)
        .map_err(|e| SurfaceError::Platform(e.to_string()))?
        .reply()
        .map(|r| r.atom)
        .map_err(|e| SurfaceError::Platform(e.to_string()))
}

pub(crate) fn check_supported_atom(
    conn: &RustConnection,
    root: u32,
    prop: x11rb::protocol::xproto::Atom,
    target: x11rb::protocol::xproto::Atom,
) -> bool {
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _};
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
    net_wm_state: x11rb::protocol::xproto::Atom,
    action: u32,
    atom1: x11rb::protocol::xproto::Atom,
    atom2: x11rb::protocol::xproto::Atom,
) -> Result<(), SurfaceError> {
    use x11rb::protocol::xproto::{ClientMessageEvent, ConnectionExt as _, EventMask};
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
