use std::sync::Arc;
use std::thread::{self, JoinHandle};

use crossbeam_channel::{Sender, bounded, select};
use muda::MenuEvent;
use tokio::runtime::Handle;
use tokio::sync::mpsc;
use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};

use crate::driver::{RawTrayEvent, TrayBackend, TrayDriver};
use crate::icon::TrayIconImage;
use crate::menu::{MenuItemId, MenuState};
use crate::muda_menu::to_tray_rect;

pub type MainThread = Arc<dyn Fn(Box<dyn FnOnce() + Send>) + Send + Sync>;

pub(crate) const TRAY_ID: &str = "com.soundcloud.desktop";

pub(crate) struct EventPump {
    stop_tx: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl EventPump {
    pub(crate) fn start(tx: mpsc::UnboundedSender<RawTrayEvent>) -> Self {
        let (stop_tx, stop_rx) = bounded::<()>(1);
        let thread = thread::Builder::new()
            .name("scd-tray-events".to_owned())
            .spawn(move || {
                let tray_rx = TrayIconEvent::receiver();
                let menu_rx = MenuEvent::receiver();
                loop {
                    select! {
                        recv(stop_rx) -> _ => break,
                        recv(tray_rx) -> msg => match msg {
                            Ok(event) => {
                                if let Some(raw) = map_tray_event(event) && tx.send(raw).is_err() {
                                    break;
                                }
                            }
                            Err(_) => break,
                        },
                        recv(menu_rx) -> msg => match msg {
                            Ok(event) => {
                                if let Some(item) = MenuItemId::from_id(event.id.as_ref())
                                    && tx.send(RawTrayEvent::Menu(item)).is_err()
                                {
                                    break;
                                }
                            }
                            Err(_) => break,
                        },
                    }
                }
            })
            .ok();
        Self {
            stop_tx: Some(stop_tx),
            thread,
        }
    }
}

impl Drop for EventPump {
    fn drop(&mut self) {
        if let Some(stop_tx) = self.stop_tx.take() {
            let _ = stop_tx.try_send(());
        }
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

fn map_tray_event(event: TrayIconEvent) -> Option<RawTrayEvent> {
    let TrayIconEvent::Click {
        id,
        position,
        rect,
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
    } = event
    else {
        return None;
    };
    if id.as_ref() != TRAY_ID {
        return None;
    }
    let mapped_rect = to_tray_rect(rect);
    let cursor = if mapped_rect.is_none() && position.x == 0.0 && position.y == 0.0 {
        None
    } else {
        Some((position.x, position.y))
    };
    Some(RawTrayEvent::LeftClick {
        cursor,
        rect: mapped_rect,
    })
}

pub(crate) fn create_driver(
    runtime: &Handle,
    main_thread: Option<MainThread>,
    initial_menu: MenuState,
    icon: TrayIconImage,
    tooltip: String,
    events_tx: mpsc::UnboundedSender<RawTrayEvent>,
) -> Box<dyn TrayDriver> {
    #[cfg(target_os = "macos")]
    {
        let _ = (runtime, events_tx);
        crate::macos::create(main_thread, initial_menu, icon, tooltip)
    }
    #[cfg(target_os = "windows")]
    {
        let _ = (runtime, main_thread, events_tx);
        crate::windows::create(initial_menu, icon, tooltip)
    }
    #[cfg(target_os = "linux")]
    {
        let _ = main_thread;
        crate::linux::create(runtime, initial_menu, icon, tooltip, events_tx)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = (runtime, main_thread, initial_menu, icon, tooltip, events_tx);
        Box::new(crate::driver::UnavailableDriver::new(
            "unsupported platform",
        ))
    }
}

pub(crate) fn start_pump(
    backend: TrayBackend,
    tx: mpsc::UnboundedSender<RawTrayEvent>,
) -> Option<EventPump> {
    if backend == TrayBackend::Unavailable {
        return None;
    }
    Some(EventPump::start(tx))
}
