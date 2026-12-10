use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use accesskit_windows::SubclassingAdapter;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use scd_paint::Rect;
use tao::window::Window;
use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::UI::Shell::{RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GWL_STYLE, GetWindowLongPtrW, HWND_NOTOPMOST, HWND_TOPMOST, LWA_ALPHA, SW_HIDE,
    SW_SHOW, SW_SHOWNOACTIVATE, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SetLayeredWindowAttributes, SetWindowLongPtrW, SetWindowPos, ShowWindow, WS_BORDER, WS_CAPTION,
    WS_DLGFRAME, WS_EX_APPWINDOW, WS_EX_CLIENTEDGE, WS_EX_DLGMODALFRAME, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_EX_WINDOWEDGE,
    WS_POPUP, WS_SYSMENU, WS_THICKFRAME,
};

use crate::a11y::{A11yShared, CallbackActionHandler, SharedActivation};
use crate::platform::windows_dcomp::{DCompPresenter, DCompSeed};
use crate::platform::windows_dwm::{WIN11_22H2_BUILD, apply_dwm_material, windows_build_number};
use crate::platform::windows_layered::LayeredPresenter;
use crate::platform::windows_pacer::{SUBCLASS_ID, SubclassFlags, WindowsPacer, subclass_proc};
use crate::types::{
    A11yAction, SurfaceCapabilities, SurfaceConfig, SurfaceError, SurfaceEventSink, WindowMaterial,
    WindowMode,
};

enum Presenter {
    DComp(DCompPresenter),
    Layered(LayeredPresenter),
}

pub(crate) struct PlatformSurface {
    hwnd: HWND,
    build: u32,
    presenter: Presenter,
    pacer: WindowsPacer,
    flags: Arc<SubclassFlags>,
    subclass_ptr: *const SubclassFlags,
    a11y: SubclassingAdapter,
    mode: WindowMode,
    always_on_top: bool,
    material: WindowMaterial,
    click_through: bool,
    skip_taskbar: bool,
    visible: bool,
    dark: bool,
}

impl PlatformSurface {
    pub(crate) fn new(
        window: &Window,
        config: &SurfaceConfig,
        sink: SurfaceEventSink,
        shared_a11y: Arc<Mutex<A11yShared>>,
        on_a11y: Arc<dyn Fn(A11yAction) + Send + Sync>,
        dcomp_seed: Option<DCompSeed>,
    ) -> Result<Self, SurfaceError> {
        let handle = window
            .window_handle()
            .map_err(|e| SurfaceError::WindowCreate(e.to_string()))?;
        let hwnd = match handle.as_raw() {
            RawWindowHandle::Win32(h) => HWND(h.hwnd.get() as *mut c_void),
            _ => return Err(SurfaceError::WindowCreate("expected Win32 handle".into())),
        };
        let build = windows_build_number();
        let size = window.inner_size();
        let presenter = match dcomp_seed {
            Some(seed) => Presenter::DComp(DCompPresenter::from_seed(
                seed,
                hwnd,
                size.width,
                size.height,
            )?),
            None => Presenter::Layered(LayeredPresenter::new(hwnd)),
        };

        let flags = Arc::new(SubclassFlags {
            no_activate: AtomicBool::new(config.mode == WindowMode::OverlayNoFocus),
            click_through: AtomicBool::new(config.click_through),
        });
        let subclass_ptr = Arc::into_raw(Arc::clone(&flags));
        let ok = unsafe {
            SetWindowSubclass(
                hwnd,
                Some(subclass_proc),
                SUBCLASS_ID,
                subclass_ptr as usize,
            )
        };
        if !ok.as_bool() {
            unsafe { drop(Arc::from_raw(subclass_ptr)) };
            return Err(SurfaceError::Platform("SetWindowSubclass failed".into()));
        }

        let a11y = SubclassingAdapter::new(
            hwnd,
            SharedActivation {
                shared: Arc::clone(&shared_a11y),
            },
            CallbackActionHandler {
                shared: shared_a11y,
                on_action: on_a11y,
            },
        );
        let pacer = WindowsPacer::new(sink);

        let mut this = Self {
            hwnd,
            build,
            presenter,
            pacer,
            flags,
            subclass_ptr,
            a11y,
            mode: config.mode,
            always_on_top: config.always_on_top,
            material: config.material,
            click_through: config.click_through,
            skip_taskbar: config.skip_taskbar,
            visible: config.visible,
            dark: config.dark,
        };
        this.apply_window_styles();
        this.apply_material();
        this.set_visible(config.visible);
        Ok(this)
    }

    pub(crate) fn present(
        &mut self,
        rgba_premul: &[u8],
        width: u32,
        height: u32,
        scale: f64,
        damage: Option<Rect>,
    ) -> Result<usize, SurfaceError> {
        match &mut self.presenter {
            Presenter::DComp(dc) => dc.present(rgba_premul, width, height, scale, damage),
            Presenter::Layered(lw) => lw.present(rgba_premul, width, height, scale, damage),
        }
    }

    pub(crate) fn set_frame_pacing(
        &mut self,
        next_deadline: Option<Instant>,
        _max_fps: Option<f32>,
    ) {
        self.pacer.set_pacing(next_deadline);
    }

    pub(crate) fn update_accessibility(&mut self, update: accesskit::TreeUpdate) {
        if let Some(events) = self.a11y.update_if_active(|| update) {
            events.raise();
        }
    }

    pub(crate) fn set_mode(&mut self, mode: WindowMode) -> Result<(), SurfaceError> {
        self.mode = mode;
        self.flags
            .no_activate
            .store(mode == WindowMode::OverlayNoFocus, Ordering::Relaxed);
        self.apply_window_styles();
        Ok(())
    }

    pub(crate) fn set_always_on_top(&mut self, enabled: bool) -> Result<(), SurfaceError> {
        self.always_on_top = enabled;
        self.apply_window_styles();
        Ok(())
    }

    pub(crate) fn reassert_topmost(&self) {
        if self.visible && self.is_topmost() {
            unsafe {
                let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
                let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, flags);
            }
        }
    }

    pub(crate) fn set_click_through(&mut self, enabled: bool) -> Result<(), SurfaceError> {
        self.click_through = enabled;
        self.flags.click_through.store(enabled, Ordering::Relaxed);
        self.apply_window_styles();
        Ok(())
    }

    pub(crate) fn set_material(&mut self, material: WindowMaterial) -> Result<(), SurfaceError> {
        self.material = material;
        self.apply_material();
        Ok(())
    }

    pub(crate) fn set_skip_taskbar(&mut self, skip: bool) {
        self.skip_taskbar = skip;
        self.apply_window_styles();
    }

    pub(crate) fn set_dark(&mut self, dark: bool) {
        self.dark = dark;
        self.apply_material();
    }

    pub(crate) fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
        let cmd = if !visible {
            SW_HIDE
        } else if self.mode == WindowMode::OverlayNoFocus {
            SW_SHOWNOACTIVATE
        } else {
            SW_SHOW
        };
        unsafe {
            let _ = ShowWindow(self.hwnd, cmd);
        }
        if visible && self.is_topmost() {
            self.reassert_topmost();
        }
    }

    pub(crate) fn capabilities(&self) -> SurfaceCapabilities {
        let is_dcomp = matches!(self.presenter, Presenter::DComp(_));
        let active_material = if self.build >= WIN11_22H2_BUILD && is_dcomp {
            match self.material {
                WindowMaterial::Acrylic | WindowMaterial::Auto => WindowMaterial::Acrylic,
                WindowMaterial::Mica => WindowMaterial::Mica,
                _ => WindowMaterial::None,
            }
        } else {
            WindowMaterial::None
        };
        SurfaceCapabilities {
            backend: if is_dcomp {
                "windows-dcomp-surface"
            } else {
                "windows-layered-indirect"
            },
            pacer: "windows-dwm-flush",
            on_top_no_focus: true,
            click_through: true,
            active_material,
            on_top_unavailable_reason: None,
        }
    }

    fn is_topmost(&self) -> bool {
        self.always_on_top || self.mode == WindowMode::OverlayNoFocus
    }

    fn apply_window_styles(&self) {
        unsafe {
            let mut style = GetWindowLongPtrW(self.hwnd, GWL_STYLE);
            let chrome =
                (WS_CAPTION.0 | WS_THICKFRAME.0 | WS_BORDER.0 | WS_DLGFRAME.0 | WS_SYSMENU.0)
                    as isize;
            style = (style & !chrome) | WS_POPUP.0 as isize;
            let _ = SetWindowLongPtrW(self.hwnd, GWL_STYLE, style);

            let is_dcomp = matches!(self.presenter, Presenter::DComp(_));
            let topmost = self.is_topmost();
            let mut ex = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
            let mut managed = (WS_EX_NOACTIVATE.0
                | WS_EX_TOPMOST.0
                | WS_EX_TOOLWINDOW.0
                | WS_EX_APPWINDOW.0
                | WS_EX_TRANSPARENT.0
                | WS_EX_WINDOWEDGE.0
                | WS_EX_CLIENTEDGE.0
                | WS_EX_DLGMODALFRAME.0) as isize;
            if is_dcomp {
                managed |= WS_EX_LAYERED.0 as isize;
            }
            ex &= !managed;
            ex |= if self.mode == WindowMode::OverlayNoFocus {
                (WS_EX_NOACTIVATE.0 | WS_EX_TOPMOST.0 | WS_EX_TOOLWINDOW.0) as isize
            } else if self.skip_taskbar {
                WS_EX_TOOLWINDOW.0 as isize
            } else {
                WS_EX_APPWINDOW.0 as isize
            };
            if topmost {
                ex |= WS_EX_TOPMOST.0 as isize;
            }
            if self.click_through {
                ex |= WS_EX_TRANSPARENT.0 as isize;
                if is_dcomp {
                    ex |= WS_EX_LAYERED.0 as isize;
                }
            }
            let _ = SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, ex);
            if is_dcomp && self.click_through {
                let _ = SetLayeredWindowAttributes(self.hwnd, COLORREF(0), 255, LWA_ALPHA);
            }
            let z = if topmost {
                HWND_TOPMOST
            } else {
                HWND_NOTOPMOST
            };
            let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED;
            let _ = SetWindowPos(self.hwnd, Some(z), 0, 0, 0, 0, flags);
        }
    }

    fn apply_material(&self) {
        apply_dwm_material(
            self.hwnd,
            self.build,
            self.dark,
            self.material,
            matches!(self.presenter, Presenter::DComp(_)),
        );
    }
}

impl Drop for PlatformSurface {
    fn drop(&mut self) {
        self.pacer.set_pacing(None);
        unsafe {
            let removed = RemoveWindowSubclass(self.hwnd, Some(subclass_proc), SUBCLASS_ID);
            if removed.as_bool() {
                drop(Arc::from_raw(self.subclass_ptr));
            }
        }
    }
}
