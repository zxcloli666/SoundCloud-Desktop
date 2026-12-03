use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::error::Error;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Shell::{
    DefSubclassProc, ITaskbarList3, RemoveWindowSubclass, SetWindowSubclass, THB_FLAGS, THB_ICON,
    THB_TOOLTIP, THBF_ENABLED, THBN_CLICKED, THUMBBUTTON, TaskbarList,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIcon, DestroyIcon, GetSystemMetrics, HICON, RegisterWindowMessageW, SM_CXSMICON,
    WM_COMMAND, WM_NCDESTROY, WM_SETTINGCHANGE,
};
use windows::core::w;

use crate::labels::TrayLabels;
use crate::manager::ActionCallback;
use crate::platform::MainThread;

use super::TaskbarState;
use super::button::Button;
use super::glyph::{self, Glyph};

const SUBCLASS_ID: usize = 1;
const LIGHT_INK: u8 = 255;
const DARK_INK: u8 = 28;

static NEXT_SLOT: AtomicU64 = AtomicU64::new(1);

thread_local! {
    static TOOLBARS: RefCell<HashMap<u64, *mut Toolbar>> = RefCell::new(HashMap::new());
}

struct Toolbar {
    slot: u64,
    hwnd: HWND,
    list: ITaskbarList3,
    created: u32,
    on_dark: Icons,
    on_light: Icons,
    light: Cell<bool>,
    menu: Cell<TaskbarState>,
    added: Cell<bool>,
    failed: Cell<bool>,
    on_action: ActionCallback,
}

pub(crate) struct TaskbarHandle {
    slot: u64,
    dispatch: MainThread,
    closed: AtomicBool,
}

impl TaskbarHandle {
    pub(crate) fn attach(
        hwnd: isize,
        dispatch: Option<MainThread>,
        on_action: ActionCallback,
        initial: TaskbarState,
    ) -> Option<Self> {
        let Some(dispatch) = dispatch else {
            tracing::info!("windows taskbar toolbar requires a main thread dispatcher");
            return None;
        };
        if hwnd == 0 {
            return None;
        }
        let slot = NEXT_SLOT.fetch_add(1, Ordering::Relaxed);
        let setup_dispatch = dispatch.clone();
        setup_dispatch(Box::new(move || {
            if let Err(error) = install(slot, hwnd, on_action, initial) {
                tracing::warn!(%error, "windows taskbar playback buttons unavailable");
            }
        }));
        Some(Self {
            slot,
            dispatch,
            closed: AtomicBool::new(false),
        })
    }

    pub(crate) fn sync(&self, next: TaskbarState) {
        if self.closed.load(Ordering::Relaxed) {
            return;
        }
        let slot = self.slot;
        (self.dispatch)(Box::new(move || {
            TOOLBARS.with(|map| {
                if let Some(&ptr) = map.borrow().get(&slot) {
                    let toolbar = unsafe { &*ptr };
                    let prev = toolbar.menu.replace(next);
                    if prev.playing != next.playing
                        || prev.lang != next.lang
                        || prev.has_track != next.has_track
                    {
                        toolbar.update();
                    }
                }
            });
        }));
    }

    pub(crate) fn shutdown(&self) {
        if self.closed.swap(true, Ordering::Relaxed) {
            return;
        }
        let slot = self.slot;
        (self.dispatch)(Box::new(move || {
            let ptr = TOOLBARS.with(|map| map.borrow_mut().remove(&slot));
            if let Some(ptr) = ptr {
                let toolbar = unsafe { Box::from_raw(ptr) };
                unsafe {
                    let _ = RemoveWindowSubclass(toolbar.hwnd, Some(on_message), SUBCLASS_ID);
                }
            }
        }));
    }
}

impl Drop for TaskbarHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn install(
    slot: u64,
    raw_hwnd: isize,
    on_action: ActionCallback,
    initial: TaskbarState,
) -> Result<(), Box<dyn Error>> {
    let hwnd = HWND(raw_hwnd as *mut c_void);
    let list: ITaskbarList3 =
        unsafe { CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER) }?;
    unsafe { list.HrInit() }?;
    let toolbar = Box::into_raw(Box::new(Toolbar {
        slot,
        hwnd,
        list,
        created: unsafe { RegisterWindowMessageW(w!("TaskbarButtonCreated")) },
        on_dark: Icons::new(LIGHT_INK)?,
        on_light: Icons::new(DARK_INK)?,
        light: Cell::new(taskbar_is_light()),
        menu: Cell::new(initial),
        added: Cell::new(false),
        failed: Cell::new(false),
        on_action,
    }));
    let installed =
        unsafe { SetWindowSubclass(hwnd, Some(on_message), SUBCLASS_ID, toolbar as usize) };
    if !installed.as_bool() {
        unsafe {
            drop(Box::from_raw(toolbar));
        }
        return Err("SetWindowSubclass failed".into());
    }
    TOOLBARS.with(|map| {
        map.borrow_mut().insert(slot, toolbar);
    });
    let reference = unsafe { &*toolbar };
    reference.try_initial_add();
    Ok(())
}

unsafe extern "system" fn on_message(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _subclass: usize,
    toolbar: usize,
) -> LRESULT {
    let ptr = toolbar as *mut Toolbar;
    let instance = unsafe { &*ptr };
    match message {
        WM_COMMAND => {
            if let Some(button) = clicked(wparam) {
                (instance.on_action)(button.action());
                return LRESULT(0);
            }
        }
        WM_SETTINGCHANGE => instance.follow_theme(),
        WM_NCDESTROY => {
            let slot = instance.slot;
            let removed = TOOLBARS.with(|map| map.borrow_mut().remove(&slot));
            unsafe {
                let _ = RemoveWindowSubclass(hwnd, Some(on_message), SUBCLASS_ID);
            }
            if let Some(owned) = removed {
                unsafe {
                    drop(Box::from_raw(owned));
                }
            }
            return unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
        }
        created if created == instance.created => instance.add(),
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}

fn clicked(wparam: WPARAM) -> Option<Button> {
    let notice = (wparam.0 >> 16) as u32 & 0xffff;
    let id = wparam.0 as u32 & 0xffff;
    Button::from_id(id).filter(|_| notice == THBN_CLICKED)
}

impl Toolbar {
    fn try_initial_add(&self) {
        if unsafe { self.list.ThumbBarAddButtons(self.hwnd, &self.buttons()) }.is_ok() {
            self.added.set(true);
        }
    }

    fn add(&self) {
        let added = unsafe { self.list.ThumbBarAddButtons(self.hwnd, &self.buttons()) };
        match added {
            Ok(()) => self.added.set(true),
            Err(error) => {
                if !self.failed.replace(true) {
                    tracing::warn!(%error, "windows taskbar ThumbBarAddButtons failed");
                }
            }
        }
    }

    fn update(&self) {
        if !self.added.get() {
            return;
        }
        let _ = unsafe { self.list.ThumbBarUpdateButtons(self.hwnd, &self.buttons()) };
    }

    fn follow_theme(&self) {
        let light = taskbar_is_light();
        if self.light.replace(light) != light {
            self.update();
        }
    }

    fn buttons(&self) -> [THUMBBUTTON; 3] {
        let menu = self.menu.get();
        let labels = TrayLabels::for_lang(menu.lang);
        let icons = if self.light.get() {
            &self.on_light
        } else {
            &self.on_dark
        };
        Button::ALL.map(|button| THUMBBUTTON {
            dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
            iId: button.id(),
            iBitmap: 0,
            hIcon: icons.get(button.glyph(menu.playing)),
            szTip: button.tip(&labels, menu.has_track, menu.playing),
            dwFlags: THBF_ENABLED,
        })
    }
}

struct Icons {
    previous: HICON,
    play: HICON,
    pause: HICON,
    next: HICON,
}

impl Icons {
    fn new(ink: u8) -> windows::core::Result<Self> {
        Ok(Self {
            previous: icon(Glyph::Previous, ink)?,
            play: icon(Glyph::Play, ink)?,
            pause: icon(Glyph::Pause, ink)?,
            next: icon(Glyph::Next, ink)?,
        })
    }

    fn get(&self, glyph: Glyph) -> HICON {
        match glyph {
            Glyph::Previous => self.previous,
            Glyph::Play => self.play,
            Glyph::Pause => self.pause,
            Glyph::Next => self.next,
        }
    }
}

impl Drop for Icons {
    fn drop(&mut self) {
        for handle in [self.previous, self.play, self.pause, self.next] {
            unsafe {
                let _ = DestroyIcon(handle);
            }
        }
    }
}

fn icon(glyph: Glyph, ink: u8) -> windows::core::Result<HICON> {
    let size = unsafe { GetSystemMetrics(SM_CXSMICON) }.max(16);
    let pixels = glyph::render(glyph, size as u32, ink);
    let mask = vec![0; mask_row(size as usize) * size as usize];
    unsafe { CreateIcon(None, size, size, 1, 32, mask.as_ptr(), pixels.as_ptr()) }
}

fn mask_row(width: usize) -> usize {
    width.div_ceil(16) * 2
}

fn taskbar_is_light() -> bool {
    windows_registry::CURRENT_USER
        .open(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|key| key.get_u32("SystemUsesLightTheme"))
        .is_ok_and(|light| light == 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(notice: u32, id: u32) -> WPARAM {
        WPARAM(((notice << 16) | id) as usize)
    }

    #[test]
    fn only_thumb_button_clicks_are_taken() {
        assert_eq!(clicked(command(THBN_CLICKED, 2)), Some(Button::PlayPause));
        assert_eq!(clicked(command(THBN_CLICKED, 9)), None);
        assert_eq!(clicked(command(0, 2)), None);
        assert_eq!(clicked(command(1, 2)), None);
    }

    #[test]
    fn icons_are_made_for_both_themes() {
        for ink in [LIGHT_INK, DARK_INK] {
            let icons = Icons::new(ink).unwrap();
            assert_ne!(icons.get(Glyph::Play), icons.get(Glyph::Pause));
        }
    }

    #[test]
    fn mask_rows_are_whole_words() {
        assert_eq!(mask_row(16), 2);
        assert_eq!(mask_row(20), 4);
        assert_eq!(mask_row(32), 4);
    }
}
