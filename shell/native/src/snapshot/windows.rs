use std::cell::RefCell;
use std::ffi::c_void;
use std::rc::Rc;

use tao::dpi::{PhysicalPosition, PhysicalSize};
use tao::event_loop::EventLoopProxy;
use tao::platform::windows::WindowExtWindows;
use tao::window::Window;
use webview2_com::CapturePreviewCompletedHandler;
use webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{InvalidateRect, UpdateWindow};
use windows::Win32::UI::Shell::{RemoveWindowSubclass, SHCreateMemStream, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    SWP_NOACTIVATE, SWP_NOZORDER, SWP_SHOWWINDOW, SetWindowPos,
};
use wry::{Rect, WebView, WebViewExtWindows};

use crate::UserEvent;
use crate::minimize::MinimizeEvent;
use crate::snapshot::store_pending_snapshot;
use crate::snapshot::windows_hooks::WinOcclusionWatcher;
use crate::snapshot::windows_paint::{read_stream_bytes, set_dwm_iconic_attrs};
use crate::snapshot::windows_subclass::{SharedState, subclass_proc};
use crate::snapshot::windows_zorder::is_window_occluded;

pub use crate::snapshot::windows_paint::SnapshotImage;

const SUBCLASS_ID: usize = 0x5343_4D49;
pub const OFFSCREEN_GAP_PX: i32 = 64;

pub struct PlatformSnapshotLayer {
    hwnd: HWND,
    state: Rc<RefCell<SharedState>>,
    subclass_installed: bool,
    occlusion: WinOcclusionWatcher,
}

impl PlatformSnapshotLayer {
    pub fn attach(
        window: &Window,
        proxy: &EventLoopProxy<UserEvent>,
        bg: (u8, u8, u8, u8),
    ) -> Self {
        let hwnd = HWND(window.hwnd() as *mut c_void);
        let state = Rc::new(RefCell::new(SharedState {
            showing: false,
            in_size_minimized: false,
            intercept_syscommand: false,
            bg,
            stored: None,
            proxy: proxy.clone(),
        }));
        let ref_data = Rc::as_ptr(&state) as usize;
        let installed =
            unsafe { SetWindowSubclass(hwnd, Some(subclass_proc), SUBCLASS_ID, ref_data) }
                .as_bool();
        let occlusion = WinOcclusionWatcher::attach(proxy);
        Self {
            hwnd,
            state,
            subclass_installed: installed,
            occlusion,
        }
    }

    pub fn set_can_intercept_minimize(&self, enabled: bool) {
        self.state.borrow_mut().intercept_syscommand = enabled;
    }

    pub fn capture_webview(webview: &WebView, seq: u64, proxy: &EventLoopProxy<UserEvent>) {
        let Some(stream) = (unsafe { SHCreateMemStream(None) }) else {
            let _ = proxy.send_event(UserEvent::Minimize(MinimizeEvent::SnapshotReady(seq)));
            return;
        };
        let done_proxy = proxy.clone();
        let read_stream = stream.clone();
        let handler = CapturePreviewCompletedHandler::create(Box::new(move |res| {
            if res.is_ok()
                && let Some(bytes) = read_stream_bytes(&read_stream)
                && let Some(img) = SnapshotImage::from_png(&bytes)
            {
                store_pending_snapshot(seq, img);
            }
            let _ = done_proxy.send_event(UserEvent::Minimize(MinimizeEvent::SnapshotReady(seq)));
            Ok(())
        }));
        let core = webview.webview();
        let call = unsafe {
            core.CapturePreview(
                COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
                &stream,
                &handler,
            )
        };
        if call.is_err() {
            let _ = proxy.send_event(UserEvent::Minimize(MinimizeEvent::SnapshotReady(seq)));
        }
    }

    pub fn set_snapshot(&mut self, image: SnapshotImage) {
        let mut st = self.state.borrow_mut();
        if image.is_uniform() && st.stored.is_some() {
            return;
        }
        st.stored = Some(image);
    }

    pub fn snapshot_dimensions(&self) -> Option<(u32, u32)> {
        self.state
            .borrow()
            .stored
            .as_ref()
            .map(SnapshotImage::dimensions)
    }

    pub fn show_snapshot(&mut self, _window: &Window, bg: (u8, u8, u8, u8)) {
        let has_stored = {
            let mut st = self.state.borrow_mut();
            st.bg = bg;
            st.showing = true;
            st.intercept_syscommand = false;
            st.stored.is_some()
        };
        if has_stored {
            set_dwm_iconic_attrs(self.hwnd, true);
        }
        unsafe {
            let _ = InvalidateRect(Some(self.hwnd), None, false);
            let _ = UpdateWindow(self.hwnd);
        }
    }

    pub fn show_interactive_image(
        &mut self,
        _window: &Window,
        image: SnapshotImage,
        bg: (u8, u8, u8, u8),
    ) {
        {
            let mut st = self.state.borrow_mut();
            st.stored = Some(image);
            st.bg = bg;
            st.showing = true;
            st.intercept_syscommand = false;
        }
        unsafe {
            let _ = InvalidateRect(Some(self.hwnd), None, false);
            let _ = UpdateWindow(self.hwnd);
        }
    }

    pub fn keep_on_top_after_webview_create(&mut self, _window: &Window) {
        unsafe {
            let _ = InvalidateRect(Some(self.hwnd), None, false);
            let _ = UpdateWindow(self.hwnd);
        }
    }

    pub fn swap_to_live(&mut self, window: &Window, webview: &WebView) {
        let size = window.inner_size();
        let w = size.width as i32;
        let h = size.height as i32;
        let controller = webview.controller();
        let child_hwnd = webview.hwnd();
        unsafe {
            let _ = controller.SetBounds(RECT {
                left: 0,
                top: 0,
                right: w,
                bottom: h,
            });
            let _ = SetWindowPos(
                child_hwnd,
                None,
                0,
                0,
                w,
                h,
                SWP_NOACTIVATE | SWP_NOZORDER | SWP_SHOWWINDOW,
            );
        }
        {
            let mut st = self.state.borrow_mut();
            st.showing = false;
            st.stored = None;
        }
        set_dwm_iconic_attrs(self.hwnd, false);
        if window.is_focused() {
            let _ = webview.focus();
        }
    }

    pub fn clear_and_hide(&mut self, _window: &Window) {
        let was_showing = {
            let mut st = self.state.borrow_mut();
            let prev = st.showing;
            st.showing = false;
            st.stored = None;
            prev
        };
        if was_showing {
            set_dwm_iconic_attrs(self.hwnd, false);
        }
    }

    pub fn set_background(&mut self, _window: &Window, bg: (u8, u8, u8, u8)) {
        let showing = {
            let mut st = self.state.borrow_mut();
            st.bg = bg;
            st.showing
        };
        if showing {
            unsafe {
                let _ = InvalidateRect(Some(self.hwnd), None, false);
            }
        }
    }

    pub fn on_resized(
        &mut self,
        window: &Window,
        size: PhysicalSize<u32>,
        webview: Option<&WebView>,
        restoring: bool,
    ) {
        if window.is_minimized()
            || self.state.borrow().in_size_minimized
            || size.width == 0
            || size.height == 0
        {
            return;
        }
        if restoring {
            if let Some(view) = webview {
                let _ = view.set_bounds(Rect {
                    position: PhysicalPosition::new(size.width as i32 + OFFSCREEN_GAP_PX, 0).into(),
                    size: size.into(),
                });
            }
            unsafe {
                let _ = InvalidateRect(Some(self.hwnd), None, false);
            }
        } else if let Some(view) = webview {
            crate::webview::resize_main_webview(view, size);
        } else if self.state.borrow().showing {
            unsafe {
                let _ = InvalidateRect(Some(self.hwnd), None, false);
            }
        }
    }

    pub fn begin_atomic_create(&self) {}

    pub fn commit_atomic_create(&self) {}

    pub fn finish_minimize(&mut self, window: &Window) {
        self.state.borrow_mut().intercept_syscommand = false;
        window.set_minimized(true);
    }

    pub fn is_occluded(&self, _window: &Window) -> bool {
        is_window_occluded(self.hwnd)
    }

    pub fn clear_occlusion_recheck(&self) {
        self.occlusion.clear_recheck();
    }

    pub fn needs_unfocused_occlusion_poll(&self) -> bool {
        false
    }

    pub fn is_minimize_state_reliable(&self) -> bool {
        true
    }
}

impl Drop for PlatformSnapshotLayer {
    fn drop(&mut self) {
        if self.subclass_installed {
            unsafe {
                let _ = RemoveWindowSubclass(self.hwnd, Some(subclass_proc), SUBCLASS_ID);
            }
            self.subclass_installed = false;
        }
        self.state.borrow_mut().stored = None;
    }
}
