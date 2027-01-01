use std::sync::Arc;

use tokio::runtime::Handle;
use tokio::sync::mpsc;

use crate::driver::{RawTrayEvent, TrayBackend, TrayDriver};
use crate::icon::TrayIconImage;
use crate::menu::MenuState;

pub type MainThread = Arc<dyn Fn(Box<dyn FnOnce() + Send>) + Send + Sync>;

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub(crate) const TRAY_ID: &str = "com.soundcloud.desktop";

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
pub(crate) struct EventPump;

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use crossbeam_channel::{Sender, bounded, select};
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use muda::MenuEvent;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::thread::{self, JoinHandle};
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use crate::menu::MenuItemId;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use crate::muda_menu::to_tray_rect;

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub(crate) struct EventPump {
    stop_tx: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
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

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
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

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub(crate) fn map_tray_event(event: TrayIconEvent) -> Option<RawTrayEvent> {
    let TrayIconEvent::Click {
        id,
        position,
        rect,
        button,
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
    match button {
        MouseButton::Left => Some(RawTrayEvent::LeftClick {
            cursor,
            rect: mapped_rect,
        }),
        MouseButton::Right => Some(RawTrayEvent::RightClick {
            cursor,
            rect: mapped_rect,
        }),
        MouseButton::Middle => None,
    }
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
        let _ = (runtime, initial_menu, events_tx);
        crate::macos::create(main_thread, icon, tooltip)
    }
    #[cfg(target_os = "windows")]
    {
        let _ = (runtime, main_thread, initial_menu, events_tx);
        crate::windows::create(icon, tooltip)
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
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        if backend != TrayBackend::Native {
            return None;
        }
        Some(EventPump::start(tx))
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (backend, tx);
        None
    }
}

#[cfg(all(
    test,
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
mod tests {
    use super::*;
    use tray_icon::dpi::{PhysicalPosition, PhysicalSize};
    use tray_icon::{Rect, TrayIconId};

    fn click(button: MouseButton, button_state: MouseButtonState) -> TrayIconEvent {
        TrayIconEvent::Click {
            id: TrayIconId::new(TRAY_ID),
            position: PhysicalPosition::new(100.0, 20.0),
            rect: Rect {
                position: PhysicalPosition::new(90.0, 4.0),
                size: PhysicalSize::new(24, 24),
            },
            button,
            button_state,
        }
    }

    #[test]
    fn maps_left_and_right_clicks_only_on_button_up() {
        assert!(matches!(
            map_tray_event(click(MouseButton::Left, MouseButtonState::Up)),
            Some(RawTrayEvent::LeftClick { .. })
        ));
        assert!(matches!(
            map_tray_event(click(MouseButton::Right, MouseButtonState::Up)),
            Some(RawTrayEvent::RightClick { .. })
        ));
        assert_eq!(
            map_tray_event(click(MouseButton::Left, MouseButtonState::Down)),
            None
        );
        assert_eq!(
            map_tray_event(click(MouseButton::Right, MouseButtonState::Down)),
            None
        );
        assert_eq!(
            map_tray_event(click(MouseButton::Middle, MouseButtonState::Up)),
            None
        );
    }
}
