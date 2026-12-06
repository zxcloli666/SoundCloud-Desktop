use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    SW_HIDE, SW_SHOW, SetForegroundWindow, ShowWindow, WA_INACTIVE, WM_ACTIVATE, WM_NCDESTROY,
};

use crate::action::TrayAnchor;
use crate::menu_panel::VisibilityCallback;
use crate::menu_placement::{MenuGuard, TRAY_MENU_INITIAL_HEIGHT, clamp_menu_height};
use crate::platform::MainThread;
use crate::windows_surface::{
    apply_dark_mode, apply_surface, position_flyout, windows_build_number,
};

const SUBCLASS_ID: usize = 2;

static NEXT_SLOT: AtomicU64 = AtomicU64::new(1);

struct Flyout {
    slot: u64,
    hwnd: HWND,
    build: u32,
    height: Cell<f64>,
    last_anchor: Cell<Option<TrayAnchor>>,
    guard: RefCell<MenuGuard>,
    on_visibility: Option<VisibilityCallback>,
}

thread_local! {
    static FLYOUTS: RefCell<HashMap<u64, *mut Flyout>> = RefCell::new(HashMap::new());
}

pub(crate) struct WinFlyoutHandle {
    slot: u64,
    dispatch: MainThread,
    closed: AtomicBool,
}

impl WinFlyoutHandle {
    pub(crate) fn attach(
        raw_hwnd: isize,
        dispatch: Option<MainThread>,
        dark: bool,
        on_visibility: Option<VisibilityCallback>,
    ) -> Option<Self> {
        let dispatch = dispatch?;
        if raw_hwnd == 0 {
            return None;
        }
        let slot = NEXT_SLOT.fetch_add(1, Ordering::Relaxed);
        let setup_dispatch = dispatch.clone();
        setup_dispatch(Box::new(move || {
            install(slot, raw_hwnd, dark, on_visibility);
        }));
        Some(Self {
            slot,
            dispatch,
            closed: AtomicBool::new(false),
        })
    }

    pub(crate) fn toggle(&self, anchor: TrayAnchor) {
        let slot = self.slot;
        self.run_on_main(move || toggle_slot(slot, anchor));
    }

    pub(crate) fn hide(&self) {
        let slot = self.slot;
        self.run_on_main(move || hide_slot(slot));
    }

    pub(crate) fn set_height(&self, height: f64) {
        let slot = self.slot;
        let clamped = clamp_menu_height(height);
        self.run_on_main(move || resize_slot(slot, clamped));
    }

    pub(crate) fn set_dark(&self, dark: bool) {
        let slot = self.slot;
        self.run_on_main(move || {
            if let Some(ptr) = lookup(slot) {
                let flyout = unsafe { &*ptr };
                apply_dark_mode(flyout.hwnd, flyout.build, dark);
            }
        });
    }

    pub(crate) fn shutdown(&self) {
        if self.closed.swap(true, Ordering::Relaxed) {
            return;
        }
        let slot = self.slot;
        (self.dispatch)(Box::new(move || {
            let ptr = FLYOUTS.with(|map| map.borrow_mut().remove(&slot));
            if let Some(ptr) = ptr {
                let flyout = unsafe { Box::from_raw(ptr) };
                let was_visible = flyout.guard.borrow().is_visible();
                unsafe {
                    let _ = RemoveWindowSubclass(flyout.hwnd, Some(on_message), SUBCLASS_ID);
                    let _ = ShowWindow(flyout.hwnd, SW_HIDE);
                }
                if was_visible && let Some(cb) = &flyout.on_visibility {
                    cb(false);
                }
            }
        }));
    }

    fn run_on_main(&self, job: impl FnOnce() + Send + 'static) {
        if self.closed.load(Ordering::Relaxed) {
            return;
        }
        (self.dispatch)(Box::new(job));
    }
}

impl Drop for WinFlyoutHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn lookup(slot: u64) -> Option<*mut Flyout> {
    FLYOUTS.with(|map| map.borrow().get(&slot).copied())
}

fn install(slot: u64, raw_hwnd: isize, dark: bool, on_visibility: Option<VisibilityCallback>) {
    let hwnd = HWND(raw_hwnd as *mut c_void);
    let build = windows_build_number();
    apply_surface(hwnd, build, dark);
    let flyout = Box::into_raw(Box::new(Flyout {
        slot,
        hwnd,
        build,
        height: Cell::new(TRAY_MENU_INITIAL_HEIGHT),
        last_anchor: Cell::new(None),
        guard: RefCell::new(MenuGuard::windows()),
        on_visibility,
    }));
    let ok = unsafe { SetWindowSubclass(hwnd, Some(on_message), SUBCLASS_ID, flyout as usize) };
    if !ok.as_bool() {
        unsafe { drop(Box::from_raw(flyout)) };
        tracing::warn!("windows tray flyout SetWindowSubclass failed");
        return;
    }
    FLYOUTS.with(|map| {
        map.borrow_mut().insert(slot, flyout);
    });
}

unsafe extern "system" fn on_message(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _subclass: usize,
    data: usize,
) -> LRESULT {
    let flyout = unsafe { &*(data as *const Flyout) };
    match message {
        WM_ACTIVATE => {
            let state = (wparam.0 & 0xffff) as u32;
            let now = Instant::now();
            let should_hide =
                state == WA_INACTIVE && flyout.guard.borrow().should_dismiss_on_inactive(now);
            if should_hide {
                flyout.guard.borrow_mut().mark_hidden(now);
                unsafe {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
                if let Some(cb) = &flyout.on_visibility {
                    cb(false);
                }
            }
        }
        WM_NCDESTROY => {
            let slot = flyout.slot;
            let removed = FLYOUTS.with(|map| map.borrow_mut().remove(&slot));
            unsafe {
                let _ = RemoveWindowSubclass(hwnd, Some(on_message), SUBCLASS_ID);
            }
            if let Some(owned) = removed {
                let owned = unsafe { Box::from_raw(owned) };
                if owned.guard.borrow().is_visible()
                    && let Some(cb) = &owned.on_visibility
                {
                    cb(false);
                }
            }
            return unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
        }
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}

fn toggle_slot(slot: u64, anchor: TrayAnchor) {
    let Some(ptr) = lookup(slot) else {
        return;
    };
    let flyout = unsafe { &*ptr };
    let now = Instant::now();
    if flyout.guard.borrow().is_visible() {
        flyout.guard.borrow_mut().mark_hidden(now);
        unsafe {
            let _ = ShowWindow(flyout.hwnd, SW_HIDE);
        }
        if let Some(cb) = &flyout.on_visibility {
            cb(false);
        }
        return;
    }
    if !flyout.guard.borrow().can_open(now) {
        return;
    }
    flyout.last_anchor.set(Some(anchor));
    flyout.guard.borrow_mut().mark_opened(now);
    position_flyout(flyout.hwnd, &anchor, flyout.height.get());
    unsafe {
        let _ = ShowWindow(flyout.hwnd, SW_SHOW);
        let _ = SetForegroundWindow(flyout.hwnd);
    }
    if let Some(cb) = &flyout.on_visibility {
        cb(true);
    }
}

fn hide_slot(slot: u64) {
    let Some(ptr) = lookup(slot) else {
        return;
    };
    let flyout = unsafe { &*ptr };
    let now = Instant::now();
    if !flyout.guard.borrow().is_visible() {
        return;
    }
    flyout.guard.borrow_mut().mark_hidden(now);
    unsafe {
        let _ = ShowWindow(flyout.hwnd, SW_HIDE);
    }
    if let Some(cb) = &flyout.on_visibility {
        cb(false);
    }
}

fn resize_slot(slot: u64, height: f64) {
    let Some(ptr) = lookup(slot) else {
        return;
    };
    let flyout = unsafe { &*ptr };
    flyout.height.set(height);
    if let Some(anchor) = flyout.last_anchor.get() {
        position_flyout(flyout.hwnd, &anchor, height);
    }
}
