use std::time::Instant;

use scd_paint::Rect;
use tao::event_loop::EventLoopProxy;
use x11rb::connection::Connection;
use x11rb::protocol::shape::{ConnectionExt as _, SK, SO};
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt, CreateGCAux, ImageFormat, PropMode};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

use crate::dirty::{PixelRect, copy_rgba_to_bgra_packed, logical_damage_to_pixels};
use crate::pacer::TimerPacer;
use crate::platform::linux_x11_shm::{X11Atoms, X11ShmBuffer, check_supported_atom, send_wm_state};
use crate::types::{SurfaceCapabilities, SurfaceError, SurfaceEvent, WindowMaterial, WindowMode};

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
    material: WindowMaterial,
    bgra: Vec<u8>,
    last_size: (u32, u32),
}

impl X11Surface {
    pub(crate) fn new(
        window: u32,
        proxy: EventLoopProxy<SurfaceEvent>,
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
            pacer: TimerPacer::new(proxy),
            material: WindowMaterial::None,
            bgra: Vec::new(),
            last_size: (0, 0),
        })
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
        let rect = if resized {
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
            if let Some(buf) = self.shm_buf.as_mut() {
                return buf.present_rect(
                    &self.conn,
                    self.window,
                    self.gc,
                    self.depth,
                    rgba_premul,
                    rect,
                );
            }
        }

        let copied = copy_rgba_to_bgra_packed(rgba_premul, width, &mut self.bgra, rect);
        let row_bytes = (rect.width as usize) * 4;
        let max_rows = (65_536usize / row_bytes.max(1)).clamp(1, 64) as u32;
        let mut row = 0u32;
        while row < rect.height {
            let chunk_h = max_rows.min(rect.height - row);
            let start = (row as usize) * row_bytes;
            let end = ((row + chunk_h) as usize) * row_bytes;
            self.conn
                .put_image(
                    ImageFormat::Z_PIXMAP,
                    self.window,
                    self.gc,
                    rect.width as u16,
                    chunk_h as u16,
                    rect.x as i16,
                    (rect.y + row) as i16,
                    0,
                    self.depth,
                    &self.bgra[start..end],
                )
                .map_err(|e| SurfaceError::Present(e.to_string()))?;
            row += chunk_h;
        }
        self.conn
            .flush()
            .map_err(|e| SurfaceError::Present(e.to_string()))?;
        Ok(copied)
    }

    pub(crate) fn set_frame_pacing(&mut self, next_deadline: Option<Instant>) {
        self.pacer.set_deadline(next_deadline);
    }

    pub(crate) fn set_mode(&mut self, mode: WindowMode) -> Result<(), SurfaceError> {
        let overlay = mode == WindowMode::OverlayNoFocus;
        let action = if overlay {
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
