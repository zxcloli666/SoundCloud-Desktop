use std::fs::File;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd};
use std::sync::atomic::{AtomicU64, Ordering};

use memmap2::MmapMut;
use wayland_client::protocol::{
    wl_buffer, wl_callback, wl_compositor, wl_region, wl_registry, wl_shm, wl_shm_pool,
    wl_subcompositor, wl_subsurface, wl_surface,
};
use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols_plasma::blur::client::{org_kde_kwin_blur, org_kde_kwin_blur_manager};
use wayland_protocols_wlr::layer_shell::v1::client::{zwlr_layer_shell_v1, zwlr_layer_surface_v1};

use crate::types::SurfaceError;

static SHM_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Default)]
pub(crate) struct RegistryState {
    pub(crate) compositor: Option<wl_compositor::WlCompositor>,
    pub(crate) subcompositor: Option<wl_subcompositor::WlSubcompositor>,
    pub(crate) shm: Option<wl_shm::WlShm>,
    pub(crate) layer_shell: Option<zwlr_layer_shell_v1::ZwlrLayerShellV1>,
    pub(crate) kde_blur_mgr: Option<org_kde_kwin_blur_manager::OrgKdeKwinBlurManager>,
    pub(crate) layer_configured: bool,
    pub(crate) slot_busy: [bool; 2],
    pub(crate) frame_pending: bool,
    pub(crate) frame_done_count: u64,
}

impl Dispatch<wl_registry::WlRegistry, ()> for RegistryState {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        {
            match interface.as_str() {
                "wl_compositor" => {
                    state.compositor = Some(registry.bind(name, version.min(4), qh, ()));
                }
                "wl_subcompositor" => {
                    state.subcompositor = Some(registry.bind(name, 1, qh, ()));
                }
                "wl_shm" => state.shm = Some(registry.bind(name, 1, qh, ())),
                "zwlr_layer_shell_v1" => {
                    state.layer_shell = Some(registry.bind(name, version.min(4), qh, ()));
                }
                "org_kde_kwin_blur_manager" => {
                    state.kde_blur_mgr = Some(registry.bind(name, 1, qh, ()));
                }
                _ => {}
            }
        }
    }
}

impl Dispatch<zwlr_layer_surface_v1::ZwlrLayerSurfaceV1, ()> for RegistryState {
    fn event(
        state: &mut Self,
        surface: &zwlr_layer_surface_v1::ZwlrLayerSurfaceV1,
        event: zwlr_layer_surface_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zwlr_layer_surface_v1::Event::Configure { serial, .. } = event {
            surface.ack_configure(serial);
            state.layer_configured = true;
        }
    }
}

impl Dispatch<wl_buffer::WlBuffer, usize> for RegistryState {
    fn event(
        state: &mut Self,
        _: &wl_buffer::WlBuffer,
        event: wl_buffer::Event,
        slot_idx: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if matches!(event, wl_buffer::Event::Release) && *slot_idx < 2 {
            state.slot_busy[*slot_idx] = false;
        }
    }
}

impl Dispatch<wl_callback::WlCallback, ()> for RegistryState {
    fn event(
        state: &mut Self,
        _: &wl_callback::WlCallback,
        event: wl_callback::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if matches!(event, wl_callback::Event::Done { .. }) {
            state.frame_pending = false;
            state.frame_done_count = state.frame_done_count.saturating_add(1);
        }
    }
}

wayland_client::delegate_noop!(RegistryState: ignore wl_compositor::WlCompositor);
wayland_client::delegate_noop!(RegistryState: ignore wl_subcompositor::WlSubcompositor);
wayland_client::delegate_noop!(RegistryState: ignore wl_subsurface::WlSubsurface);
wayland_client::delegate_noop!(RegistryState: ignore wl_surface::WlSurface);
wayland_client::delegate_noop!(RegistryState: ignore wl_region::WlRegion);
wayland_client::delegate_noop!(RegistryState: ignore wl_shm::WlShm);
wayland_client::delegate_noop!(RegistryState: ignore wl_shm_pool::WlShmPool);
wayland_client::delegate_noop!(RegistryState: ignore zwlr_layer_shell_v1::ZwlrLayerShellV1);
wayland_client::delegate_noop!(RegistryState: ignore org_kde_kwin_blur_manager::OrgKdeKwinBlurManager);
wayland_client::delegate_noop!(RegistryState: ignore org_kde_kwin_blur::OrgKdeKwinBlur);

pub(crate) struct ShmSlot {
    _file: File,
    pub(crate) mmap: MmapMut,
    pool: wl_shm_pool::WlShmPool,
    pub(crate) buffer: wl_buffer::WlBuffer,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) initialized: bool,
}

impl ShmSlot {
    pub(crate) fn allocate(
        shm: &wl_shm::WlShm,
        qh: &QueueHandle<RegistryState>,
        width: u32,
        height: u32,
        slot_idx: usize,
    ) -> Result<Self, SurfaceError> {
        let byte_len = (width as usize) * (height as usize) * 4;
        let file = create_shm_file(byte_len)?;
        let mmap =
            unsafe { MmapMut::map_mut(&file).map_err(|e| SurfaceError::Present(e.to_string()))? };
        let pool = shm.create_pool(file.as_fd(), byte_len as i32, qh, ());
        let buffer = pool.create_buffer(
            0,
            width as i32,
            height as i32,
            (width * 4) as i32,
            wl_shm::Format::Argb8888,
            qh,
            slot_idx,
        );
        Ok(Self {
            _file: file,
            mmap,
            pool,
            buffer,
            width,
            height,
            initialized: false,
        })
    }

    pub(crate) fn destroy(self) {
        self.buffer.destroy();
        self.pool.destroy();
    }
}

pub(crate) fn drain_wayland_queue(
    conn: &Connection,
    queue: &mut wayland_client::EventQueue<RegistryState>,
    state: &mut RegistryState,
) {
    let _ = queue.dispatch_pending(state);
    if let Some(guard) = conn.prepare_read() {
        if fd_is_readable(conn.as_fd()) {
            let _ = guard.read();
        }
        let _ = queue.dispatch_pending(state);
    }
}

pub(crate) fn fd_is_readable(fd: BorrowedFd<'_>) -> bool {
    let mut pfd = libc::pollfd {
        fd: fd.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    let rc = unsafe { libc::poll(&mut pfd, 1, 0) };
    rc > 0 && (pfd.revents & libc::POLLIN) != 0
}

pub(crate) fn ensure_double_shm(
    slots: &mut [Option<ShmSlot>; 2],
    state: &mut RegistryState,
    qh: &QueueHandle<RegistryState>,
    width: u32,
    height: u32,
) -> Result<bool, SurfaceError> {
    let matches = slots[0]
        .as_ref()
        .is_some_and(|s| s.width == width && s.height == height)
        && slots[1]
            .as_ref()
            .is_some_and(|s| s.width == width && s.height == height);
    if matches {
        return Ok(false);
    }
    for slot in slots.iter_mut() {
        if let Some(old) = slot.take() {
            old.destroy();
        }
    }
    state.slot_busy = [false, false];
    let shm = state
        .shm
        .as_ref()
        .ok_or_else(|| SurfaceError::Present("missing wl_shm global".into()))?;
    slots[0] = Some(ShmSlot::allocate(shm, qh, width, height, 0)?);
    slots[1] = Some(ShmSlot::allocate(shm, qh, width, height, 1)?);
    Ok(true)
}

fn create_shm_file(len: usize) -> Result<File, SurfaceError> {
    let base = std::env::var_os("XDG_RUNTIME_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let pid = std::process::id();
    let seq = SHM_SEQ.fetch_add(1, Ordering::Relaxed);
    let path = base.join(format!("scd-surface-{pid}-{seq}.shm"));
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| SurfaceError::Present(e.to_string()))?;
    let _ = std::fs::remove_file(&path);
    file.set_len(len as u64)
        .map_err(|e| SurfaceError::Present(e.to_string()))?;
    Ok(file)
}
