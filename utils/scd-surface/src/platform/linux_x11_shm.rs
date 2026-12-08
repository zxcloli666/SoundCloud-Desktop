use std::ptr;

use x11rb::connection::Connection;
use x11rb::protocol::shm::{self, ConnectionExt as _};
use x11rb::protocol::xproto::{ConnectionExt as _, ImageFormat};
use x11rb::rust_connection::RustConnection;

use crate::dirty::{PixelRect, copy_rgba_to_bgra_packed, copy_rgba_to_bgra_rect};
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

#[allow(clippy::too_many_arguments)]
pub(crate) fn put_image_chunks(
    conn: &RustConnection,
    window: u32,
    gc: u32,
    depth: u8,
    rgba_premul: &[u8],
    width: u32,
    bgra: &mut Vec<u8>,
    rect: PixelRect,
) -> Result<usize, SurfaceError> {
    let copied = copy_rgba_to_bgra_packed(rgba_premul, width, bgra, rect);
    let row_bytes = (rect.width as usize) * 4;
    let max_rows = (65_536usize / row_bytes.max(1)).clamp(1, 64) as u32;
    let mut row = 0u32;
    while row < rect.height {
        let chunk_h = max_rows.min(rect.height - row);
        let start = (row as usize) * row_bytes;
        let end = ((row + chunk_h) as usize) * row_bytes;
        conn.put_image(
            ImageFormat::Z_PIXMAP,
            window,
            gc,
            rect.width as u16,
            chunk_h as u16,
            rect.x as i16,
            (rect.y + row) as i16,
            0,
            depth,
            &bgra[start..end],
        )
        .map_err(|e| SurfaceError::Present(e.to_string()))?;
        row += chunk_h;
    }
    conn.flush()
        .map_err(|e| SurfaceError::Present(e.to_string()))?;
    Ok(copied)
}
