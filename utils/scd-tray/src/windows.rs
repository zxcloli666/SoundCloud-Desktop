use std::ptr;
use std::sync::{Mutex, PoisonError, mpsc};
use std::thread::{self, JoinHandle};

use tray_icon::{TrayIcon, TrayIconBuilder};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW,
    TranslateMessage, WM_APP,
};

use crate::action::TrayRect;
use crate::driver::{TrayBackend, TrayDriver, UnavailableDriver};
use crate::icon::TrayIconImage;
use crate::menu::{MenuChange, MenuState};
use crate::muda_menu::{NativeMenuItems, to_tray_icon, to_tray_rect};
use crate::platform::TRAY_ID;

const WM_WAKE: u32 = WM_APP + 1;
const TRAY_GUID: u128 = 0x5c0d_7a10_4e1a_4b2d_9f13_61c0_0d5e_0001;

enum Command {
    ApplyMenu(Vec<MenuChange>),
    SetIcon(TrayIconImage),
    SetTooltip(String),
    IconRect(mpsc::Sender<Option<TrayRect>>),
    Shutdown,
}

struct WindowsDriver {
    thread_id: u32,
    tx: Mutex<Option<mpsc::Sender<Command>>>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl WindowsDriver {
    fn send(&self, command: Command) -> bool {
        let sent = {
            let guard = self.tx.lock().unwrap_or_else(PoisonError::into_inner);
            match guard.as_ref() {
                Some(tx) => tx.send(command).is_ok(),
                None => false,
            }
        };
        if sent {
            unsafe {
                PostThreadMessageW(self.thread_id, WM_WAKE, 0, 0);
            }
        }
        sent
    }
}

impl TrayDriver for WindowsDriver {
    fn backend(&self) -> TrayBackend {
        TrayBackend::Native
    }

    fn available(&self) -> bool {
        self.tx
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some()
    }

    fn apply_menu(&self, changes: &[MenuChange]) {
        if !changes.is_empty() {
            self.send(Command::ApplyMenu(changes.to_vec()));
        }
    }

    fn set_icon(&self, icon: &TrayIconImage) {
        self.send(Command::SetIcon(icon.clone()));
    }

    fn set_tooltip(&self, tooltip: &str) {
        self.send(Command::SetTooltip(tooltip.to_owned()));
    }

    fn icon_rect(&self) -> Option<TrayRect> {
        let (reply_tx, reply_rx) = mpsc::channel();
        if !self.send(Command::IconRect(reply_tx)) {
            return None;
        }
        reply_rx.recv().ok().flatten()
    }

    fn shutdown(&self) {
        if let Some(tx) = self
            .tx
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            let _ = tx.send(Command::Shutdown);
            unsafe {
                PostThreadMessageW(self.thread_id, WM_WAKE, 0, 0);
            }
        }
        if let Some(handle) = self
            .thread
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            let _ = handle.join();
        }
    }
}

impl Drop for WindowsDriver {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub(crate) fn create(
    initial_menu: MenuState,
    icon: TrayIconImage,
    tooltip: String,
) -> Box<dyn TrayDriver> {
    let (cmd_tx, cmd_rx) = mpsc::channel();
    let (ready_tx, ready_rx) = mpsc::channel();
    let spawned = thread::Builder::new()
        .name("scd-tray-win".to_owned())
        .spawn(move || run_loop(initial_menu, icon, tooltip, cmd_rx, ready_tx));
    let thread = match spawned {
        Ok(thread) => thread,
        Err(error) => {
            tracing::warn!(%error, "windows tray thread failed to spawn");
            return Box::new(UnavailableDriver::new(error.to_string()));
        }
    };
    match ready_rx.recv() {
        Ok(Ok(thread_id)) => Box::new(WindowsDriver {
            thread_id,
            tx: Mutex::new(Some(cmd_tx)),
            thread: Mutex::new(Some(thread)),
        }),
        Ok(Err(error)) => {
            tracing::warn!(%error, "windows tray icon failed to start");
            let _ = thread.join();
            Box::new(UnavailableDriver::new(error))
        }
        Err(_) => {
            tracing::warn!("windows tray thread exited before starting");
            let _ = thread.join();
            Box::new(UnavailableDriver::new("windows tray thread stopped"))
        }
    }
}

fn run_loop(
    initial_menu: MenuState,
    icon: TrayIconImage,
    tooltip: String,
    cmd_rx: mpsc::Receiver<Command>,
    ready_tx: mpsc::Sender<Result<u32, String>>,
) {
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    unsafe {
        PeekMessageW(&mut msg, ptr::null_mut(), 0, 0, PM_NOREMOVE);
    }
    let built = build_tray(initial_menu, icon, tooltip);
    let (tray, items) = match built {
        Ok(pair) => pair,
        Err(error) => {
            let _ = ready_tx.send(Err(error));
            return;
        }
    };
    let thread_id = unsafe { GetCurrentThreadId() };
    let _ = ready_tx.send(Ok(thread_id));
    while unsafe { GetMessageW(&mut msg, ptr::null_mut(), 0, 0) } > 0 {
        if msg.message == WM_WAKE {
            if !drain_commands(&tray, &items, &cmd_rx) {
                break;
            }
        } else {
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

fn build_tray(
    initial_menu: MenuState,
    icon: TrayIconImage,
    tooltip: String,
) -> Result<(TrayIcon, NativeMenuItems), String> {
    let (menu, items) = NativeMenuItems::build(&initial_menu)?;
    let tray_icon = to_tray_icon(&icon)?;
    let tray = TrayIconBuilder::new()
        .with_id(TRAY_ID)
        .with_guid(TRAY_GUID)
        .with_tooltip(tooltip)
        .with_menu(Box::new(menu))
        .with_icon(tray_icon)
        .with_menu_on_left_click(false)
        .build()
        .map_err(|error| error.to_string())?;
    Ok((tray, items))
}

fn drain_commands(
    tray: &TrayIcon,
    items: &NativeMenuItems,
    cmd_rx: &mpsc::Receiver<Command>,
) -> bool {
    while let Ok(command) = cmd_rx.try_recv() {
        match command {
            Command::ApplyMenu(changes) => items.apply(&changes),
            Command::SetIcon(image) => match to_tray_icon(&image) {
                Ok(icon) => {
                    if let Err(error) = tray.set_icon(Some(icon)) {
                        tracing::warn!(%error, "windows tray set_icon failed");
                    }
                }
                Err(error) => tracing::warn!(%error, "windows tray icon decode failed"),
            },
            Command::SetTooltip(text) => {
                if let Err(error) = tray.set_tooltip(Some(text)) {
                    tracing::warn!(%error, "windows tray set_tooltip failed");
                }
            }
            Command::IconRect(reply) => {
                let _ = reply.send(tray.rect().and_then(to_tray_rect));
            }
            Command::Shutdown => return false,
        }
    }
    true
}
