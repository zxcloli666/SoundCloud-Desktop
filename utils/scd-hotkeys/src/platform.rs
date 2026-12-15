use std::sync::Arc;
#[cfg(not(target_os = "macos"))]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(not(target_os = "macos"))]
use std::thread::{self, JoinHandle};
#[cfg(not(target_os = "macos"))]
use std::time::Duration;

#[cfg(not(target_os = "macos"))]
use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
use tokio::sync::mpsc;

#[cfg(not(target_os = "macos"))]
use crate::registrar::{HotkeyBackend, KeyState};
use crate::registrar::{KeyEvent, Registrar};

pub type MainThread = Arc<dyn Fn(Box<dyn FnOnce() + Send>) + Send + Sync>;

#[cfg(not(target_os = "macos"))]
const POLL_TIMEOUT: Duration = Duration::from_millis(100);

#[cfg(target_os = "macos")]
pub(crate) struct EventPump;

#[cfg(not(target_os = "macos"))]
pub(crate) struct EventPump {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

#[cfg(not(target_os = "macos"))]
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

#[cfg(not(target_os = "macos"))]
impl Drop for EventPump {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

pub(crate) fn start_system(
    main_thread: Option<MainThread>,
) -> (
    Box<dyn Registrar>,
    Option<EventPump>,
    Option<mpsc::UnboundedReceiver<KeyEvent>>,
) {
    #[cfg(target_os = "macos")]
    {
        let (registrar, events) = crate::macos::create(main_thread);
        (registrar, None, events)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let registrar = create_registrar(main_thread);
        let (pump, events) = start_pump(registrar.backend());
        (registrar, pump, events)
    }
}

#[cfg(not(target_os = "macos"))]
fn create_registrar(main_thread: Option<MainThread>) -> Box<dyn Registrar> {
    let _ = main_thread;
    #[cfg(target_os = "windows")]
    {
        crate::windows::create()
    }
    #[cfg(target_os = "linux")]
    {
        crate::linux::create()
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        Box::new(crate::registrar::UnsupportedRegistrar(
            HotkeyBackend::Unavailable,
        ))
    }
}

#[cfg(not(target_os = "macos"))]
fn start_pump(
    backend: HotkeyBackend,
) -> (Option<EventPump>, Option<mpsc::UnboundedReceiver<KeyEvent>>) {
    if backend != HotkeyBackend::Native {
        return (None, None);
    }
    let (tx, rx) = mpsc::unbounded_channel();
    (Some(EventPump::start(tx)), Some(rx))
}
