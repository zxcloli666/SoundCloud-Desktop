use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use tao::event_loop::EventLoopProxy;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    HTTRANSPARENT, MA_NOACTIVATE, WM_ERASEBKGND, WM_MOUSEACTIVATE, WM_NCDESTROY, WM_NCHITTEST,
};

use crate::types::SurfaceEvent;

pub(crate) const SUBCLASS_ID: usize = 0x5343_4453;

pub(crate) struct SubclassFlags {
    pub no_activate: AtomicBool,
    pub click_through: AtomicBool,
}

pub(crate) unsafe extern "system" fn subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    data: usize,
) -> LRESULT {
    let flags = unsafe { &*(data as *const SubclassFlags) };
    match msg {
        WM_ERASEBKGND => return LRESULT(1),
        WM_MOUSEACTIVATE if flags.no_activate.load(Ordering::Relaxed) => {
            return LRESULT(MA_NOACTIVATE as isize);
        }
        WM_NCHITTEST if flags.click_through.load(Ordering::Relaxed) => {
            return LRESULT(HTTRANSPARENT as isize);
        }
        WM_NCDESTROY => {
            let removed = unsafe { RemoveWindowSubclass(hwnd, Some(subclass_proc), SUBCLASS_ID) };
            if removed.as_bool() {
                unsafe { drop(Arc::from_raw(data as *const SubclassFlags)) };
            }
        }
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

const TICK_TOLERANCE: Duration = Duration::from_millis(2);

#[derive(Default)]
struct State {
    deadline: Option<Instant>,
    stop: bool,
}

pub(crate) struct WindowsPacer {
    shared: Arc<(Mutex<State>, Condvar)>,
}

impl WindowsPacer {
    pub(crate) fn new(proxy: EventLoopProxy<SurfaceEvent>) -> Self {
        let shared = Arc::new((Mutex::new(State::default()), Condvar::new()));
        let bg = Arc::clone(&shared);
        let _ = std::thread::Builder::new()
            .name("scd-win-dwm-pacer".into())
            .spawn(move || run_dwm_loop(&bg, proxy));
        Self { shared }
    }

    pub(crate) fn set_pacing(&self, next_deadline: Option<Instant>) {
        let (lock, cv) = &*self.shared;
        if let Ok(mut guard) = lock.lock()
            && guard.deadline != next_deadline
        {
            guard.deadline = next_deadline;
            cv.notify_one();
        }
    }
}

impl Drop for WindowsPacer {
    fn drop(&mut self) {
        let (lock, cv) = &*self.shared;
        if let Ok(mut guard) = lock.lock() {
            guard.stop = true;
            guard.deadline = None;
            cv.notify_one();
        }
    }
}

fn run_dwm_loop(shared: &(Mutex<State>, Condvar), proxy: EventLoopProxy<SurfaceEvent>) {
    let (lock, cv) = shared;
    let mut guard = match lock.lock() {
        Ok(g) => g,
        Err(_) => return,
    };
    loop {
        if guard.stop {
            break;
        }
        let Some(target) = guard.deadline else {
            guard = match cv.wait(guard) {
                Ok(g) => g,
                Err(_) => break,
            };
            continue;
        };
        drop(guard);
        let dwm_ok = unsafe { DwmFlush().is_ok() };
        if !dwm_ok {
            let now = Instant::now();
            if target > now {
                std::thread::sleep(
                    target
                        .saturating_duration_since(now)
                        .min(Duration::from_millis(16)),
                );
            }
        }
        guard = match lock.lock() {
            Ok(g) => g,
            Err(_) => break,
        };
        if guard.stop {
            break;
        }
        if let Some(cur) = guard.deadline
            && Instant::now() + TICK_TOLERANCE >= cur
        {
            guard.deadline = None;
            drop(guard);
            if proxy.send_event(SurfaceEvent::FrameTick).is_err() {
                break;
            }
            guard = match lock.lock() {
                Ok(g) => g,
                Err(_) => break,
            };
        }
    }
}
