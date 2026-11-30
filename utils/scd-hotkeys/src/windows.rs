use std::ptr;
use std::sync::{Mutex, PoisonError, mpsc};
use std::thread::{self, JoinHandle};

use global_hotkey::GlobalHotKeyManager;
use global_hotkey::hotkey::HotKey;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW,
    TranslateMessage, WM_APP,
};

use crate::registrar::{HotkeyBackend, RegisterError, Registrar, UnsupportedRegistrar, map_error};

const WM_WAKE: u32 = WM_APP + 1;

enum Command {
    Register(HotKey, mpsc::Sender<Result<(), RegisterError>>),
    Unregister(HotKey, mpsc::Sender<Result<(), RegisterError>>),
    Shutdown,
}

struct WindowsRegistrar {
    thread_id: u32,
    tx: Mutex<Option<mpsc::Sender<Command>>>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl WindowsRegistrar {
    fn call(
        &self,
        build: impl FnOnce(mpsc::Sender<Result<(), RegisterError>>) -> Command,
    ) -> Result<(), RegisterError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        let sent = {
            let guard = self.tx.lock().unwrap_or_else(PoisonError::into_inner);
            match guard.as_ref() {
                Some(tx) => tx.send(build(reply_tx)).is_ok(),
                None => false,
            }
        };
        if !sent {
            return Err(RegisterError::Unsupported);
        }
        unsafe {
            PostThreadMessageW(self.thread_id, WM_WAKE, 0, 0);
        }
        reply_rx.recv().unwrap_or(Err(RegisterError::Unsupported))
    }
}

impl Registrar for WindowsRegistrar {
    fn backend(&self) -> HotkeyBackend {
        HotkeyBackend::Native
    }

    fn register(&self, hotkey: HotKey) -> Result<(), RegisterError> {
        self.call(|reply| Command::Register(hotkey, reply))
    }

    fn unregister(&self, hotkey: HotKey) -> Result<(), RegisterError> {
        self.call(|reply| Command::Unregister(hotkey, reply))
    }
}

impl Drop for WindowsRegistrar {
    fn drop(&mut self) {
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

pub(crate) fn create() -> Box<dyn Registrar> {
    let (cmd_tx, cmd_rx) = mpsc::channel();
    let (ready_tx, ready_rx) = mpsc::channel();
    let spawned = thread::Builder::new()
        .name("scd-hotkeys-win".to_owned())
        .spawn(move || run_loop(cmd_rx, ready_tx));
    let thread = match spawned {
        Ok(thread) => thread,
        Err(error) => {
            tracing::warn!(%error, "windows hotkey thread failed to spawn");
            return Box::new(UnsupportedRegistrar(HotkeyBackend::Unavailable));
        }
    };
    match ready_rx.recv() {
        Ok(Ok(thread_id)) => Box::new(WindowsRegistrar {
            thread_id,
            tx: Mutex::new(Some(cmd_tx)),
            thread: Mutex::new(Some(thread)),
        }),
        Ok(Err(error)) => {
            tracing::warn!(%error, "windows hotkey manager failed to start");
            let _ = thread.join();
            Box::new(UnsupportedRegistrar(HotkeyBackend::Unavailable))
        }
        Err(_) => {
            tracing::warn!("windows hotkey thread exited before starting");
            let _ = thread.join();
            Box::new(UnsupportedRegistrar(HotkeyBackend::Unavailable))
        }
    }
}

fn run_loop(cmd_rx: mpsc::Receiver<Command>, ready_tx: mpsc::Sender<Result<u32, String>>) {
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    unsafe {
        PeekMessageW(&mut msg, ptr::null_mut(), 0, 0, PM_NOREMOVE);
    }
    let manager = match GlobalHotKeyManager::new() {
        Ok(manager) => manager,
        Err(error) => {
            let _ = ready_tx.send(Err(error.to_string()));
            return;
        }
    };
    let thread_id = unsafe { GetCurrentThreadId() };
    let _ = ready_tx.send(Ok(thread_id));
    while unsafe { GetMessageW(&mut msg, ptr::null_mut(), 0, 0) } > 0 {
        if msg.message == WM_WAKE {
            if !drain_commands(&manager, &cmd_rx) {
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

fn drain_commands(manager: &GlobalHotKeyManager, cmd_rx: &mpsc::Receiver<Command>) -> bool {
    while let Ok(command) = cmd_rx.try_recv() {
        match command {
            Command::Register(hotkey, reply) => {
                let result = manager.register(hotkey).map_err(|error| {
                    tracing::warn!(id = hotkey.id(), %error, "windows hotkey register failed");
                    map_error(&error)
                });
                let _ = reply.send(result);
            }
            Command::Unregister(hotkey, reply) => {
                let result = manager.unregister(hotkey).map_err(|error| {
                    tracing::warn!(id = hotkey.id(), %error, "windows hotkey unregister failed");
                    map_error(&error)
                });
                let _ = reply.send(result);
            }
            Command::Shutdown => return false,
        }
    }
    true
}
