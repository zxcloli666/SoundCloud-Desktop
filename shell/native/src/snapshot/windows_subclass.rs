use std::cell::RefCell;
use std::ffi::c_void;

use tao::event_loop::EventLoopProxy;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, EndPaint, HDC, InvalidateRect, PAINTSTRUCT, UpdateWindow,
};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, HTCLIENT, IDC_ARROW, LoadCursorW, SC_KEYMENU, SC_MINIMIZE, SC_RESTORE,
    SIZE_MAXIMIZED, SIZE_MINIMIZED, SIZE_RESTORED, SetCursor, WM_ACTIVATE,
    WM_DWMSENDICONICLIVEPREVIEWBITMAP, WM_DWMSENDICONICTHUMBNAIL, WM_ERASEBKGND, WM_NCDESTROY,
    WM_PAINT, WM_PRINTCLIENT, WM_SETCURSOR, WM_SIZE, WM_SYSCOMMAND,
};

use crate::UserEvent;
use crate::minimize::MinimizeEvent;
use crate::snapshot::windows_paint::{
    SnapshotImage, paint_hdc, send_dwm_live_preview, send_dwm_thumbnail,
};

pub(super) struct SharedState {
    pub(super) showing: bool,
    pub(super) in_size_minimized: bool,
    pub(super) intercept_syscommand: bool,
    pub(super) bg: (u8, u8, u8, u8),
    pub(super) stored: Option<SnapshotImage>,
    pub(super) proxy: EventLoopProxy<UserEvent>,
}

pub(super) unsafe extern "system" fn subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    subclass_id: usize,
    ref_data: usize,
) -> LRESULT {
    if ref_data == 0 {
        return unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
    }
    let state_cell = unsafe { &*(ref_data as *const RefCell<SharedState>) };
    match msg {
        WM_SYSCOMMAND => {
            let cmd = (wparam.0 & 0xFFF0) as u32;
            if cmd == SC_MINIMIZE {
                let mut st = state_cell.borrow_mut();
                if st.intercept_syscommand {
                    st.intercept_syscommand = false;
                    let _ = st
                        .proxy
                        .send_event(UserEvent::Minimize(MinimizeEvent::OsWillMinimize));
                    return LRESULT(0);
                }
            } else if cmd == SC_RESTORE {
                let st = state_cell.borrow();
                if st.showing {
                    let _ = st
                        .proxy
                        .send_event(UserEvent::Minimize(MinimizeEvent::OsRestored));
                }
            } else if cmd == SC_KEYMENU && lparam.0 == 0 {
                return LRESULT(0);
            }
        }
        WM_SIZE => {
            if wparam.0 == SIZE_MINIMIZED as usize {
                {
                    let mut st = state_cell.borrow_mut();
                    st.in_size_minimized = true;
                    let _ = st
                        .proxy
                        .send_event(UserEvent::Minimize(MinimizeEvent::OsMinimized));
                }
                let res = unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
                state_cell.borrow_mut().in_size_minimized = false;
                return res;
            } else if wparam.0 == SIZE_RESTORED as usize || wparam.0 == SIZE_MAXIMIZED as usize {
                let st = state_cell.borrow();
                let _ = st
                    .proxy
                    .send_event(UserEvent::Minimize(MinimizeEvent::OsRestored));
                if st.showing {
                    unsafe {
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                }
            }
        }
        WM_ACTIVATE => {
            if (wparam.0 & 0xFFFF) != 0 && state_cell.borrow().showing {
                unsafe {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                    let _ = UpdateWindow(hwnd);
                }
            }
        }
        WM_ERASEBKGND => {
            if state_cell.borrow().showing {
                return LRESULT(1);
            }
        }
        WM_PAINT => {
            let st = state_cell.borrow();
            if st.showing {
                let mut ps = PAINTSTRUCT::default();
                let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
                let mut rect = RECT::default();
                if unsafe { GetClientRect(hwnd, &mut rect) }.is_ok() {
                    paint_hdc(
                        hdc,
                        rect.right - rect.left,
                        rect.bottom - rect.top,
                        st.stored.as_ref(),
                        st.bg,
                    );
                }
                let _ = unsafe { EndPaint(hwnd, &ps) };
                return LRESULT(0);
            }
        }
        WM_PRINTCLIENT => {
            let st = state_cell.borrow();
            if st.showing {
                let hdc = HDC(wparam.0 as *mut c_void);
                let mut rect = RECT::default();
                if unsafe { GetClientRect(hwnd, &mut rect) }.is_ok() {
                    paint_hdc(
                        hdc,
                        rect.right - rect.left,
                        rect.bottom - rect.top,
                        st.stored.as_ref(),
                        st.bg,
                    );
                }
                return LRESULT(0);
            }
        }
        WM_SETCURSOR => {
            if state_cell.borrow().showing && (lparam.0 & 0xFFFF) as u32 == HTCLIENT {
                unsafe {
                    if let Ok(arrow) = LoadCursorW(None, IDC_ARROW) {
                        let _ = SetCursor(Some(arrow));
                    }
                }
                return LRESULT(1);
            }
        }
        WM_DWMSENDICONICTHUMBNAIL => {
            let st = state_cell.borrow();
            if st.showing {
                let max_w = ((lparam.0 >> 16) & 0xFFFF) as u32;
                let max_h = (lparam.0 & 0xFFFF) as u32;
                send_dwm_thumbnail(hwnd, max_w, max_h, st.stored.as_ref(), st.bg);
                return LRESULT(0);
            }
        }
        WM_DWMSENDICONICLIVEPREVIEWBITMAP => {
            let st = state_cell.borrow();
            if st.showing {
                send_dwm_live_preview(hwnd, st.stored.as_ref(), st.bg);
                return LRESULT(0);
            }
        }
        WM_NCDESTROY => unsafe {
            let _ = RemoveWindowSubclass(hwnd, Some(subclass_proc), subclass_id);
        },
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}
