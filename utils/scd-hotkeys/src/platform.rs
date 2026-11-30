use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
use tokio::sync::mpsc;

use crate::registrar::{HotkeyBackend, KeyEvent, KeyState, Registrar};

pub type MainThread = Arc<dyn Fn(Box<dyn FnOnce() + Send>) + Send + Sync>;

const POLL_TIMEOUT: Duration = Duration::from_millis(100);

pub(crate) struct EventPump {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl EventPump {
    pub(crate) fn start(tx: mpsc::UnboundedSender<KeyEvent>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let thread = thread::Builder::new()
            .name("scd-hotkeys-events".to_owned())
            .spawn(move || {
                let receiver = GlobalHotKeyEvent::receiver();
                while !flag.load(Ordering::Relaxed) {
                    match receiver.recv_timeout(POLL_TIMEOUT) {
                        Ok(event) => {
                            let state = match event.state {
                                HotKeyState::Pressed => KeyState::Pressed,
                                HotKeyState::Released => KeyState::Released,
                            };
                            if tx
                                .send(KeyEvent {
                                    id: event.id,
                                    state,
                                })
                                .is_err()
                            {
                                break;
                            }
                        }
                        Err(err) if err.is_timeout() => continue,
                        Err(_) => break,
                    }
                }
            })
            .ok();
        Self { stop, thread }
    }
}

impl Drop for EventPump {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

pub(crate) fn create_registrar(main_thread: Option<MainThread>) -> Box<dyn Registrar> {
    #[cfg(target_os = "macos")]
    {
        crate::macos::create(main_thread)
    }
    #[cfg(target_os = "windows")]
    {
        let _ = main_thread;
        crate::windows::create()
    }
    #[cfg(target_os = "linux")]
    {
        let _ = main_thread;
        crate::linux::create()
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = main_thread;
        Box::new(crate::registrar::UnsupportedRegistrar(
            HotkeyBackend::Unavailable,
        ))
    }
}

pub(crate) fn start_pump(
    backend: HotkeyBackend,
) -> (Option<EventPump>, Option<mpsc::UnboundedReceiver<KeyEvent>>) {
    if backend != HotkeyBackend::Native {
        return (None, None);
    }
    let (tx, rx) = mpsc::unbounded_channel();
    (Some(EventPump::start(tx)), Some(rx))
}
