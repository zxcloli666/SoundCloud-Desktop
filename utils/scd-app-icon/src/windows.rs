use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::Duration;

use image::RgbaImage;

use crate::ico;
use crate::platform::{MainThread, Platform};
use crate::shortcuts;
use crate::win_icon::{self, OwnedIcons};
use crate::win_reg;

const DISPATCH_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Default)]
struct WindowState {
    windows: HashMap<isize, OwnedIcons>,
    current_image: Option<Arc<RgbaImage>>,
}

struct WindowsDriver {
    data_dir: PathBuf,
    exe: Option<PathBuf>,
    main_thread: Option<MainThread>,
    window: Arc<Mutex<WindowState>>,
    applied_once: AtomicBool,
    generation: AtomicU64,
}

impl WindowsDriver {
    fn update_all_windows(&self, image: Arc<RgbaImage>) {
        let hwnds: Vec<isize> = {
            let mut state = self.window.lock().unwrap_or_else(PoisonError::into_inner);
            state.current_image = Some(Arc::clone(&image));
            state.windows.keys().copied().collect()
        };
        for hwnd in hwnds {
            self.apply_to_window(hwnd, &image);
        }
    }

    fn apply_to_window(&self, hwnd: isize, image: &RgbaImage) {
        let next = win_icon::build_for_window(hwnd, image);
        let window = Arc::clone(&self.window);
        let apply = move || {
            let prev = {
                let mut state = window.lock().unwrap_or_else(PoisonError::into_inner);
                let Some(slot) = state.windows.get_mut(&hwnd) else {
                    next.destroy_all();
                    return;
                };
                win_icon::send_to_window(hwnd, &next);
                std::mem::replace(slot, next)
            };
            prev.destroy_all();
        };
        if win_icon::is_window_thread(hwnd) {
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

impl Platform for WindowsDriver {
    fn apply(&self, icon: &RgbaImage, is_default: bool) -> Result<(), String> {
        let exe = match &self.exe {
            Some(exe) => exe.clone(),
            None => std::env::current_exe().map_err(|error| error.to_string())?,
        };
        let is_first = !self.applied_once.swap(true, Ordering::SeqCst);
        let seq = self.generation.fetch_add(1, Ordering::Relaxed) + 1;

        self.update_all_windows(Arc::new(icon.clone()));

        let file = if is_default {
            None
        } else {
            Some(ico::write(&self.data_dir, icon, is_first, seq)?)
        };

        win_reg::update_registry_icons(&exe, file.as_deref());
        let force_assoc = is_default && !is_first;
        let pointed = shortcuts::repoint_all(&exe, file.as_deref(), force_assoc);
        if pointed.is_ok() {
            ico::remove_others(&self.data_dir, file.as_deref());
        }
        pointed.map(|_| ())
    }

    fn attach_window(&self, hwnd: isize) {
        if hwnd == 0 {
            return;
        }
        let current = {
            let mut state = self.window.lock().unwrap_or_else(PoisonError::into_inner);
            state.windows.entry(hwnd).or_default();
            state.current_image.clone()
        };
        if let Some(image) = current {
            self.apply_to_window(hwnd, &image);
        }
    }

    fn detach_window(&self, hwnd: isize) {
        let removed = {
            let mut state = self.window.lock().unwrap_or_else(PoisonError::into_inner);
            state.windows.remove(&hwnd)
        };
        if let Some(owned) = removed {
            owned.destroy_all();
        }
    }
}

pub(crate) fn create(
    data_dir: PathBuf,
    exe: Option<PathBuf>,
    main_thread: Option<MainThread>,
) -> Box<dyn Platform> {
    Box::new(WindowsDriver {
        data_dir,
        exe,
        main_thread,
        window: Arc::new(Mutex::new(WindowState::default())),
        applied_once: AtomicBool::new(false),
        generation: AtomicU64::new(0),
    })
}
