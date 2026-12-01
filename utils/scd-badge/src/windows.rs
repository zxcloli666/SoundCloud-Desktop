use std::ffi::c_void;
use std::sync::{Arc, Mutex, PoisonError};

use sc_notify::BadgeState;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoUninitialize,
};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Shell::{ITaskbarList3, TaskbarList};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIcon, DestroyIcon, GetWindowThreadProcessId, HICON,
};
use windows::core::{HSTRING, PCWSTR};

use crate::driver::BadgeDriver;
use crate::glyphs::{self, SIZE};
use crate::platform::MainThread;

#[derive(Default)]
struct WindowState {
    hwnd: Option<isize>,
    state: BadgeState,
}

struct WindowsDriver {
    main_thread: Option<MainThread>,
    window: Arc<Mutex<WindowState>>,
}

impl WindowsDriver {
    fn sync(&self, hwnd: isize, state: BadgeState) {
        if hwnd == 0 {
            return;
        }
        let apply = move || {
            if let Err(error) = set_overlay(hwnd, state) {
                tracing::warn!(%error, "windows taskbar overlay icon update failed");
            }
        };
        if is_window_thread(hwnd) {
            apply();
        } else if let Some(dispatch) = &self.main_thread {
            dispatch(Box::new(apply));
        } else {
            apply();
        }
    }
}

impl BadgeDriver for WindowsDriver {
    fn apply(&self, state: BadgeState) {
        let hwnd = {
            let mut guard = self.window.lock().unwrap_or_else(PoisonError::into_inner);
            guard.state = state;
            guard.hwnd
        };
        if let Some(hwnd) = hwnd {
            self.sync(hwnd, state);
        }
    }

    fn attach_window(&self, hwnd: isize) {
        if hwnd == 0 {
            return;
        }
        let current = {
            let mut guard = self.window.lock().unwrap_or_else(PoisonError::into_inner);
            guard.hwnd = Some(hwnd);
            guard.state
        };
        if current.has_unread() {
            self.sync(hwnd, current);
        }
    }

    fn shutdown(&self) {
        let hwnd = {
            let mut guard = self.window.lock().unwrap_or_else(PoisonError::into_inner);
            guard.state = BadgeState::EMPTY;
            guard.hwnd.take()
        };
        if let Some(hwnd) = hwnd {
            self.sync(hwnd, BadgeState::EMPTY);
        }
    }
}

pub(crate) fn create(main_thread: Option<MainThread>) -> Box<dyn BadgeDriver> {
    Box::new(WindowsDriver {
        main_thread,
        window: Arc::new(Mutex::new(WindowState::default())),
    })
}

fn is_window_thread(hwnd: isize) -> bool {
    unsafe { GetWindowThreadProcessId(HWND(hwnd as *mut c_void), None) == GetCurrentThreadId() }
}

fn set_overlay(raw_hwnd: isize, state: BadgeState) -> windows::core::Result<()> {
    let entered = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
    let result = apply_overlay(HWND(raw_hwnd as *mut c_void), state);
    if entered {
        unsafe { CoUninitialize() };
    }
    result
}

fn apply_overlay(hwnd: HWND, state: BadgeState) -> windows::core::Result<()> {
    let list: ITaskbarList3 =
        unsafe { CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER) }?;
    unsafe { list.HrInit() }?;
    match state.glyph() {
        Some(glyph) => {
            let icon = make_icon(&glyph)?;
            let description = state.label().unwrap_or_default();
            let applied = unsafe { list.SetOverlayIcon(hwnd, icon, &HSTRING::from(description)) };
            unsafe {
                let _ = DestroyIcon(icon);
            }
            applied
        }
        None => unsafe { list.SetOverlayIcon(hwnd, HICON::default(), PCWSTR::null()) },
    }
}

fn make_icon(text: &str) -> windows::core::Result<HICON> {
    let pixels = glyphs::render_bgra(text);
    let mask = vec![0u8; mask_row(SIZE as usize) * SIZE as usize];
    unsafe {
        CreateIcon(
            None,
            SIZE as i32,
            SIZE as i32,
            1,
            32,
            mask.as_ptr(),
            pixels.as_ptr(),
        )
    }
}

fn mask_row(width: usize) -> usize {
    width.div_ceil(16) * 2
}
