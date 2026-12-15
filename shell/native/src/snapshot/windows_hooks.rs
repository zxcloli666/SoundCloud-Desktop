use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};

use tao::event_loop::EventLoopProxy;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, EVENT_OBJECT_CLOAKED, EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE,
    EVENT_OBJECT_UNCLOAKED, EVENT_SYSTEM_DESKTOPSWITCH, EVENT_SYSTEM_FOREGROUND,
    EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MOVESIZEEND, OBJID_WINDOW,
    WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
};

use crate::UserEvent;
use crate::minimize::MinimizeEvent;

static RECHECK_PENDING: AtomicBool = AtomicBool::new(false);

thread_local! {
    static HOOK_PROXY: RefCell<Option<EventLoopProxy<UserEvent>>> = const { RefCell::new(None) };
}

pub(super) struct WinOcclusionWatcher {
    hooks: Vec<HWINEVENTHOOK>,
}

impl WinOcclusionWatcher {
    pub(super) fn attach(proxy: &EventLoopProxy<UserEvent>) -> Self {
        HOOK_PROXY.with(|slot| {
            *slot.borrow_mut() = Some(proxy.clone());
        });
        RECHECK_PENDING.store(false, Ordering::Release);

        let ranges = [
            (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
            (EVENT_SYSTEM_MOVESIZEEND, EVENT_SYSTEM_MOVESIZEEND),
            (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
            (EVENT_SYSTEM_DESKTOPSWITCH, EVENT_SYSTEM_DESKTOPSWITCH),
            (EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE),
            (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
        ];
        let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
        let mut hooks = Vec::with_capacity(ranges.len());
        for (min_ev, max_ev) in ranges {
            let hook =
                unsafe { SetWinEventHook(min_ev, max_ev, None, Some(win_event_proc), 0, 0, flags) };
            if !hook.is_invalid() {
                hooks.push(hook);
            }
        }
        Self { hooks }
    }

    pub(super) fn clear_recheck(&self) {
        RECHECK_PENDING.store(false, Ordering::Release);
    }
}

impl Drop for WinOcclusionWatcher {
    fn drop(&mut self) {
        for hook in self.hooks.drain(..) {
            if !hook.is_invalid() {
                unsafe {
                    let _ = UnhookWinEvent(hook);
                }
            }
        }
        HOOK_PROXY.with(|slot| {
            *slot.borrow_mut() = None;
        });
        RECHECK_PENDING.store(false, Ordering::Release);
    }
}

unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    _hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _thread: u32,
    _time: u32,
) {
    if event >= EVENT_OBJECT_DESTROY
        && (id_object != OBJID_WINDOW.0 || id_child != CHILDID_SELF as i32)
    {
        return;
    }
    if !RECHECK_PENDING.swap(true, Ordering::AcqRel) {
        HOOK_PROXY.with(|slot| {
            if let Some(proxy) = slot.borrow().as_ref() {
                let _ = proxy.send_event(UserEvent::Minimize(MinimizeEvent::OcclusionRecheck));
            }
        });
    }
}
