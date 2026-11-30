use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::Duration;

use image::RgbaImage;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, GetSystemMetrics, GetWindowThreadProcessId, HICON, ICON_BIG, ICON_SMALL,
    IMAGE_ICON, LR_LOADFROMFILE, LoadImageW, SM_CXICON, SM_CXSMICON, SM_CYICON, SM_CYSMICON,
    SendMessageW, WM_SETICON,
};
use windows::core::HSTRING;

use crate::driver::IconDriver;
use crate::ico;
use crate::platform::MainThread;
use crate::shortcuts;

const DISPATCH_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Default)]
struct WindowState {
    hwnd: Option<isize>,
    current_ico: Option<PathBuf>,
    owned_big: Option<isize>,
    owned_small: Option<isize>,
}

struct WindowsDriver {
    data_dir: PathBuf,
    exe: Option<PathBuf>,
    main_thread: Option<MainThread>,
    window: Arc<Mutex<WindowState>>,
}

impl WindowsDriver {
    fn update_window_icon(&self, file: Option<&Path>) {
        let hwnd = {
            let mut state = self.window.lock().unwrap_or_else(PoisonError::into_inner);
            state.current_ico = file.map(Path::to_path_buf);
            state.hwnd
        };
        let Some(hwnd) = hwnd else {
            return;
        };
        let big = file.and_then(|path| load_icon(path, SM_CXICON, SM_CYICON));
        let small = file.and_then(|path| load_icon(path, SM_CXSMICON, SM_CYSMICON));
        let window = Arc::clone(&self.window);
        let apply = move || {
            let (old_big, old_small) = {
                let mut state = window.lock().unwrap_or_else(PoisonError::into_inner);
                if state.hwnd != Some(hwnd) {
                    destroy(big);
                    destroy(small);
                    return;
                }
                send_icon(hwnd, ICON_BIG, big.unwrap_or(0));
                send_icon(hwnd, ICON_SMALL, small.unwrap_or(0));
                let prev_big = std::mem::replace(&mut state.owned_big, big);
                let prev_small = std::mem::replace(&mut state.owned_small, small);
                (prev_big, prev_small)
            };
            destroy(old_big);
            destroy(old_small);
        };
        if is_window_thread(hwnd) {
            apply();
        } else if let Some(dispatch) = &self.main_thread {
            let (tx, rx) = mpsc::channel();
            dispatch(Box::new(move || {
                apply();
                let _ = tx.send(());
            }));
            let _ = rx.recv_timeout(DISPATCH_TIMEOUT);
        } else {
            apply();
        }
    }
}

impl IconDriver for WindowsDriver {
    fn apply(&self, icon: Option<&RgbaImage>) -> Result<(), String> {
        let exe = match &self.exe {
            Some(exe) => exe.clone(),
            None => std::env::current_exe().map_err(|error| error.to_string())?,
        };
        let file = icon
            .map(|chosen| ico::write(&self.data_dir, chosen))
            .transpose()?;
        self.update_window_icon(file.as_deref());
        let pointed = shortcuts::repoint_all(&exe, file.as_deref());
        if pointed.is_ok() {
            ico::remove_others(&self.data_dir, file.as_deref());
        }
        pointed
    }

    fn attach_window(&self, hwnd: isize) {
        let current = {
            let mut state = self.window.lock().unwrap_or_else(PoisonError::into_inner);
            state.hwnd = Some(hwnd);
            state.current_ico.clone()
        };
        if let Some(path) = current {
            self.update_window_icon(Some(&path));
        }
    }
}

pub(crate) fn create(
    data_dir: PathBuf,
    exe: Option<PathBuf>,
    main_thread: Option<MainThread>,
) -> Box<dyn IconDriver> {
    Box::new(WindowsDriver {
        data_dir,
        exe,
        main_thread,
        window: Arc::new(Mutex::new(WindowState::default())),
    })
}

fn is_window_thread(hwnd: isize) -> bool {
    unsafe { GetWindowThreadProcessId(HWND(hwnd as *mut c_void), None) == GetCurrentThreadId() }
}

fn load_icon(
    file: &Path,
    cx: windows::Win32::UI::WindowsAndMessaging::SYSTEM_METRICS_INDEX,
    cy: windows::Win32::UI::WindowsAndMessaging::SYSTEM_METRICS_INDEX,
) -> Option<isize> {
    let loaded = unsafe {
        LoadImageW(
            None,
            &HSTRING::from(file),
            IMAGE_ICON,
            GetSystemMetrics(cx),
            GetSystemMetrics(cy),
            LR_LOADFROMFILE,
        )
    };
    loaded
        .ok()
        .map(|handle| handle.0 as isize)
        .filter(|&raw| raw != 0)
}

fn send_icon(hwnd: isize, kind: u32, hicon: isize) {
    unsafe {
        let _ = SendMessageW(
            HWND(hwnd as *mut c_void),
            WM_SETICON,
            Some(WPARAM(kind as usize)),
            Some(LPARAM(hicon)),
        );
    }
}

fn destroy(hicon: Option<isize>) {
    if let Some(raw) = hicon
        && raw != 0
    {
        unsafe {
            let _ = DestroyIcon(HICON(raw as *mut c_void));
        }
    }
}
