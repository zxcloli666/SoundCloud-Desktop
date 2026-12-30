use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use sc_app::Change;
use scd_host::Host;
use scd_miniplayer::MiniPlayerAction;
use tao::event_loop::EventLoopProxy;
use tokio::runtime::Handle;
use tokio::sync::broadcast::error::RecvError;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Shell::{
    DefSubclassProc, ITaskbarList3, RemoveWindowSubclass, SetWindowSubclass, THB_FLAGS, THB_ICON,
    THB_TOOLTIP, THBF_DISABLED, THBF_ENABLED, THBN_CLICKED, THUMBBUTTON, THUMBBUTTONFLAGS,
    TaskbarList,
};
use windows::Win32::UI::WindowsAndMessaging::{
    HICON, RegisterWindowMessageW, WM_COMMAND, WM_NCDESTROY,
};
use windows_core::w;

use crate::UserEvent;
use crate::taskbar_icons_windows::{ToolbarIcons, build_icons};

const SUBCLASS_ID: usize = 0x5343_5442;
const BTN_PREV: u32 = 1001;
const BTN_PLAY_PAUSE: u32 = 1002;
const BTN_NEXT: u32 = 1003;

struct ToolbarCtx {
    hwnd: isize,
    host: Arc<Host>,
    created_msg: u32,
    added: AtomicBool,
    state: Mutex<(bool, bool)>,
    icons: ToolbarIcons,
}

static ACTIVE_CTX: OnceLock<Mutex<Option<Arc<ToolbarCtx>>>> = OnceLock::new();

pub(crate) fn attach(hwnd: isize, host: &Arc<Host>) {
    if hwnd == 0 {
        return;
    }
    let Some(icons) = build_icons() else {
        return;
    };
    let created_msg = unsafe { RegisterWindowMessageW(w!("TaskbarButtonCreated")) };
    let initial = read_playback_state(host);
    let ctx = Arc::new(ToolbarCtx {
        hwnd,
        host: Arc::clone(host),
        created_msg,
        added: AtomicBool::new(false),
        state: Mutex::new(initial),
        icons,
    });
    let raw = Arc::into_raw(Arc::clone(&ctx)) as usize;
    let ok =
        unsafe { SetWindowSubclass(HWND(hwnd as *mut _), Some(subclass_proc), SUBCLASS_ID, raw) };
    if !ok.as_bool() {
        unsafe {
            let _ = Arc::from_raw(raw as *const ToolbarCtx);
        }
        return;
    }
    if let Ok(mut slot) = ACTIVE_CTX.get_or_init(|| Mutex::new(None)).lock() {
        *slot = Some(Arc::clone(&ctx));
    }
    apply_buttons(&ctx, initial.0, initial.1, false);
}

pub(crate) fn spawn_watcher(proxy: EventLoopProxy<UserEvent>, host: Arc<Host>, runtime: &Handle) {
    let mut bus = host.app().store().bus().subscribe();
    let mut last = read_playback_state(&host);
    runtime.spawn(async move {
        loop {
            match bus.recv().await {
                Ok(Change::Slice(slice)) if &*slice.key == sc_player::NOW_KEY => {}
                Ok(_) => continue,
                Err(RecvError::Closed) => return,
                Err(RecvError::Lagged(_)) => {}
            }
            let next = read_playback_state(&host);
            if next == last {
                continue;
            }
            last = next;
            let (has_track, playing) = next;
            let job = Box::new(move || sync_active(has_track, playing));
            if proxy.send_event(UserEvent::MainThread(job)).is_err() {
                return;
            }
        }
    });
}

fn sync_active(has_track: bool, playing: bool) {
    let Some(ctx) = ACTIVE_CTX
        .get()
        .and_then(|m| m.lock().ok().and_then(|g| g.clone()))
    else {
        return;
    };
    if let Ok(mut state) = ctx.state.lock() {
        *state = (has_track, playing);
    }
    apply_buttons(&ctx, has_track, playing, false);
}

fn read_playback_state(host: &Host) -> (bool, bool) {
    host.app()
        .store()
        .get(sc_player::NOW_KEY)
        .map(|slice| {
            let has_track = slice
                .value
                .get("track")
                .and_then(|v| v.as_str())
                .is_some_and(|s| !s.is_empty());
            let playing = slice
                .value
                .get("playing")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            (has_track, playing)
        })
        .unwrap_or((false, false))
}

unsafe extern "system" fn subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    uid: usize,
    ref_data: usize,
) -> LRESULT {
    if ref_data != 0 {
        let ctx = unsafe { &*(ref_data as *const ToolbarCtx) };
        if msg == ctx.created_msg && ctx.created_msg != 0 {
            let (has_track, playing) = ctx.state.lock().map(|g| *g).unwrap_or((false, false));
            apply_buttons(ctx, has_track, playing, true);
        } else if msg == WM_COMMAND {
            let hi = ((wparam.0 >> 16) & 0xffff) as u32;
            let lo = (wparam.0 & 0xffff) as u32;
            if hi == THBN_CLICKED {
                match lo {
                    BTN_PREV => ctx.host.execute_miniplayer_action(MiniPlayerAction::Prev),
                    BTN_PLAY_PAUSE => ctx
                        .host
                        .execute_miniplayer_action(MiniPlayerAction::TogglePlay),
                    BTN_NEXT => ctx.host.execute_miniplayer_action(MiniPlayerAction::Next),
                    _ => {}
                }
                return LRESULT(0);
            }
        } else if msg == WM_NCDESTROY {
            if let Some(slot) = ACTIVE_CTX.get()
                && let Ok(mut guard) = slot.lock()
                && guard.as_ref().is_some_and(|cur| cur.hwnd == ctx.hwnd)
            {
                *guard = None;
            }
            let _ = unsafe { RemoveWindowSubclass(hwnd, Some(subclass_proc), uid) };
            unsafe {
                let _ = Arc::from_raw(ref_data as *const ToolbarCtx);
            }
        }
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

fn create_taskbar() -> windows_core::Result<ITaskbarList3> {
    unsafe {
        let list: ITaskbarList3 = CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER)?;
        list.HrInit()?;
        Ok(list)
    }
}

fn apply_buttons(ctx: &ToolbarCtx, has_track: bool, playing: bool, force_add: bool) {
    let Ok(taskbar) = create_taskbar() else {
        return;
    };
    let flags = if has_track {
        THBF_ENABLED
    } else {
        THBF_DISABLED
    };
    let buttons = make_buttons(&ctx.icons, playing, flags);
    let hwnd = HWND(ctx.hwnd as *mut _);
    if force_add || !ctx.added.swap(true, Ordering::AcqRel) {
        let _ = unsafe { taskbar.ThumbBarAddButtons(hwnd, &buttons) };
    } else {
        let _ = unsafe { taskbar.ThumbBarUpdateButtons(hwnd, &buttons) };
    }
}

fn make_buttons(icons: &ToolbarIcons, playing: bool, flags: THUMBBUTTONFLAGS) -> [THUMBBUTTON; 3] {
    [
        thumb_button(BTN_PREV, icons.prev, "Previous", flags),
        thumb_button(
            BTN_PLAY_PAUSE,
            if playing { icons.pause } else { icons.play },
            if playing { "Pause" } else { "Play" },
            flags,
        ),
        thumb_button(BTN_NEXT, icons.next, "Next", flags),
    ]
}

fn thumb_button(id: u32, icon: HICON, tip: &str, flags: THUMBBUTTONFLAGS) -> THUMBBUTTON {
    let mut btn = THUMBBUTTON {
        dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
        iId: id,
        hIcon: icon,
        dwFlags: flags,
        ..Default::default()
    };
    for (dst, src) in btn.szTip.iter_mut().zip(tip.encode_utf16()) {
        *dst = src;
    }
    btn
}
