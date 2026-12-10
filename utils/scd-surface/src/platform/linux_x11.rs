use std::ffi::c_void;
use std::time::Instant;

use scd_paint::Rect;
use x11rb::connection::Connection;
use x11rb::protocol::shape::{ConnectionExt as _, SK, SO};
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt, CreateGCAux, PropMode};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

use crate::dirty::{PixelRect, logical_damage_to_pixels};
use crate::pacer::TimerPacer;
use crate::platform::linux_x11_helpers::{
    X11Atoms, XlibSync, check_supported_atom, send_wm_state, window_ready_for_size,
};
use crate::platform::linux_x11_shm::{X11ShmBuffer, put_image_chunks};
use crate::types::{
    SurfaceCapabilities, SurfaceError, SurfaceEventSink, WindowMaterial, WindowMode,
};

const NET_WM_STATE_REMOVE: u32 = 0;
const NET_WM_STATE_ADD: u32 = 1;
const WM_HINTS_INPUT_FLAG: u32 = 1;

pub(crate) struct X11Surface {
    conn: RustConnection,
    root: u32,
    window: u32,
    gc: u32,
    depth: u8,
    atoms: X11Atoms,
    kde_blur_supported: bool,
    shm_supported: bool,
    shm_buf: Option<X11ShmBuffer>,
    pacer: TimerPacer,
    mode: WindowMode,
    always_on_top: bool,
    material: WindowMaterial,
    bgra: Vec<u8>,
    last_size: (u32, u32),
    xlib_sync: XlibSync,
    needs_full_present: bool,
}

impl X11Surface {
    pub(crate) fn new(
        window: u32,
        xlib_display: Option<*mut c_void>,
        sink: SurfaceEventSink,
    ) -> Result<Self, SurfaceError> {
        let (conn, screen_num) = RustConnection::connect(None)
            .map_err(|e| SurfaceError::Platform(format!("X11 connect failed: {e}")))?;
        let root = conn.setup().roots[screen_num].root;
        let geom = conn
            .get_geometry(window)
            .map_err(|e| SurfaceError::Platform(e.to_string()))?
            .reply()
            .map_err(|e| SurfaceError::Platform(e.to_string()))?;
        let gc = conn
            .generate_id()
            .map_err(|e| SurfaceError::Platform(e.to_string()))?;
        conn.create_gc(gc, window, &CreateGCAux::new())
            .map_err(|e| SurfaceError::Platform(e.to_string()))?;

        let atoms = X11Atoms::load(&conn)?;
        let kde_blur_supported =
            check_supported_atom(&conn, root, atoms.net_supported, atoms.kde_blur);
        let shm_supported = X11ShmBuffer::probe(&conn);

        Ok(Self {
            conn,
            root,
            window,
            gc,
            depth: geom.depth,
            atoms,
            kde_blur_supported,
            shm_supported,
            shm_buf: None,
            pacer: TimerPacer::new(sink),
            mode: WindowMode::Normal,
            always_on_top: false,
            material: WindowMaterial::None,
            bgra: Vec::new(),
            last_size: (0, 0),
            xlib_sync: XlibSync::new(xlib_display),
            needs_full_present: true,
        })
    }

    pub(crate) fn mark_needs_full_present(&mut self) {
        self.needs_full_present = true;
    }

    pub(crate) fn present(
        &mut self,
        rgba_premul: &[u8],
        width: u32,
        height: u32,
        scale: f64,
        damage: Option<Rect>,
    ) -> Result<usize, SurfaceError> {
        let expected = (width as usize) * (height as usize) * 4;
        if width == 0 || height == 0 || rgba_premul.len() < expected {
            return Err(SurfaceError::Present("invalid frame buffer".into()));
        }
        let resized = self.last_size != (width, height);
        self.last_size = (width, height);
        let force_full = resized || self.needs_full_present || damage.is_none();
        if force_full {
            self.xlib_sync.sync();
        }
        let rect = if force_full {
            PixelRect::full(width, height)
        } else {
            logical_damage_to_pixels(damage, width, height, scale)
        };

        if self.shm_supported {
            let need_alloc = self
                .shm_buf
                .as_ref()
                .is_none_or(|b| !b.matches(width, height));
            if need_alloc {
                if let Some(old) = self.shm_buf.take() {
                    old.detach(&self.conn);
                }
                match X11ShmBuffer::allocate(&self.conn, width, height) {
                    Ok(buf) => self.shm_buf = Some(buf),
                    Err(_) => self.shm_supported = false,
                }
            }
        }

        let copied = if let Some(buf) = self.shm_buf.as_mut() {
            buf.present_rect(
                &self.conn,
                self.window,
                self.gc,
                self.depth,
                rgba_premul,
                rect,
            )?
        } else {
            put_image_chunks(
                &self.conn,
                self.window,
                self.gc,
                self.depth,
                rgba_premul,
                width,
                &mut self.bgra,
                rect,
            )?
        };
        if force_full && window_ready_for_size(&self.conn, self.window, width, height) {
            self.needs_full_present = false;
        }
        Ok(copied)
    }

    pub(crate) fn set_frame_pacing(&mut self, next_deadline: Option<Instant>) {
        self.pacer.set_deadline(next_deadline);
    }

    pub(crate) fn set_mode(&mut self, mode: WindowMode) -> Result<(), SurfaceError> {
        self.mode = mode;
        self.apply_mode_and_topmost()
    }

    pub(crate) fn set_always_on_top(&mut self, enabled: bool) -> Result<(), SurfaceError> {
        self.always_on_top = enabled;
        self.apply_mode_and_topmost()
    }

    pub(crate) fn reassert_topmost(&self) -> Result<(), SurfaceError> {
        if self.always_on_top || self.mode == WindowMode::OverlayNoFocus {
            send_wm_state(
                &self.conn,
                self.root,
                self.window,
                self.atoms.net_wm_state,
                NET_WM_STATE_ADD,
                self.atoms.state_above,
                self.atoms.state_sticky,
            )?;
        }
        Ok(())
    }

    fn apply_mode_and_topmost(&self) -> Result<(), SurfaceError> {
        let overlay = self.mode == WindowMode::OverlayNoFocus;
        let topmost = overlay || self.always_on_top;
        let action = if topmost {
            NET_WM_STATE_ADD
        } else {
            NET_WM_STATE_REMOVE
        };
        send_wm_state(
            &self.conn,
            self.root,
            self.window,
            self.atoms.net_wm_state,
            action,
            self.atoms.state_above,
            self.atoms.state_sticky,
        )?;
        let hints: [u32; 9] = [
            WM_HINTS_INPUT_FLAG,
            u32::from(!overlay),
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ];
        self.conn
            .change_property32(
                PropMode::REPLACE,
                self.window,
                AtomEnum::WM_HINTS,
                AtomEnum::WM_HINTS,
                &hints,
            )
            .map_err(|e| SurfaceError::Platform(e.to_string()))?;
        self.conn
            .flush()
            .map_err(|e| SurfaceError::Platform(e.to_string()))
    }

    pub(crate) fn set_skip_taskbar(&mut self, skip: bool) -> Result<(), SurfaceError> {
        let action = if skip {
            NET_WM_STATE_ADD
        } else {
            NET_WM_STATE_REMOVE
        };
        send_wm_state(
            &self.conn,
            self.root,
            self.window,
            self.atoms.net_wm_state,
            action,
            self.atoms.state_skip_taskbar,
            self.atoms.state_skip_pager,
        )
    }

    pub(crate) fn set_click_through(&mut self, enabled: bool) -> Result<(), SurfaceError> {
        if enabled {
            self.conn
                .shape_rectangles(
                    SO::SET,
                    SK::INPUT,
                    x11rb::protocol::xproto::ClipOrdering::UNSORTED,
                    self.window,
                    0,
                    0,
                    &[],
                )
                .map_err(|e| SurfaceError::Platform(e.to_string()))?;
        } else {
            self.conn
                .shape_mask(SO::SET, SK::INPUT, self.window, 0, 0, x11rb::NONE)
                .map_err(|e| SurfaceError::Platform(e.to_string()))?;
        }
        self.conn
            .flush()
            .map_err(|e| SurfaceError::Platform(e.to_string()))
    }

    pub(crate) fn set_material(&mut self, material: WindowMaterial) -> Result<(), SurfaceError> {
        self.material = material;
        let enable = self.kde_blur_supported
            && matches!(material, WindowMaterial::KdeBlur | WindowMaterial::Auto);
        if enable {
            let whole_window = [0u32];
            self.conn
                .change_property32(
                    PropMode::REPLACE,
                    self.window,
                    self.atoms.kde_blur,
                    AtomEnum::CARDINAL,
                    &whole_window,
                )
                .map_err(|e| SurfaceError::Platform(e.to_string()))?;
        } else {
            let _ = self.conn.delete_property(self.window, self.atoms.kde_blur);
        }
        self.conn
            .flush()
            .map_err(|e| SurfaceError::Platform(e.to_string()))
    }

    pub(crate) fn capabilities(&self) -> SurfaceCapabilities {
        let active_material = if self.kde_blur_supported
            && matches!(
                self.material,
                WindowMaterial::KdeBlur | WindowMaterial::Auto
            ) {
            WindowMaterial::KdeBlur
        } else {
            WindowMaterial::None
        };
        SurfaceCapabilities {
            backend: if self.shm_supported {
                "linux-x11-shm"
            } else {
                "linux-x11-argb"
            },
            pacer: "timer-fallback",
            on_top_no_focus: true,
            click_through: true,
            active_material,
            on_top_unavailable_reason: None,
        }
    }
}

impl Drop for X11Surface {
    fn drop(&mut self) {
        self.pacer.set_deadline(None);
        if let Some(buf) = self.shm_buf.take() {
            buf.detach(&self.conn);
        }
        let _ = self.conn.free_gc(self.gc);
        let _ = self.conn.flush();
    }
}
