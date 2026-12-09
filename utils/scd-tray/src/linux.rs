use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures_util::StreamExt;
use ksni::blocking::{Handle as KsniHandle, TrayMethods};
use tokio::runtime::Handle;
use tokio::sync::mpsc as tokio_mpsc;
use tokio::task::AbortHandle;
use zbus::Connection;
use zbus::fdo::DBusProxy;
use zbus::names::BusName;

use crate::driver::{RawTrayEvent, TrayBackend, TrayDriver, UnavailableDriver};
use crate::icon::TrayIconImage;
use crate::linux_menu::{build_ksni_menu, is_sandboxed, to_ksni_icon};
use crate::menu::{MenuChange, MenuState};
use crate::platform::TRAY_ID;

const WATCHER_NAME: &str = "org.kde.StatusNotifierWatcher";
const PROBE_TIMEOUT: Duration = Duration::from_millis(1500);
const NO_WATCHER_REASON: &str = "no StatusNotifierWatcher on session D-Bus";
const APP_TITLE: &str = "SoundCloud Desktop";

pub(crate) struct ScdKsniTray {
    menu: MenuState,
    icon: Vec<ksni::Icon>,
    tooltip: String,
    events_tx: tokio_mpsc::UnboundedSender<RawTrayEvent>,
}

impl ScdKsniTray {
    pub(crate) fn emit(&self, event: RawTrayEvent) {
        let _ = self.events_tx.send(event);
    }
}

impl ksni::Tray for ScdKsniTray {
    fn id(&self) -> String {
        TRAY_ID.to_owned()
    }

    fn activate(&mut self, x: i32, y: i32) {
        self.emit(RawTrayEvent::LeftClick {
            cursor: Some((f64::from(x), f64::from(y))),
            rect: None,
        });
    }

    fn title(&self) -> String {
        APP_TITLE.to_owned()
    }

    fn status(&self) -> ksni::Status {
        ksni::Status::Active
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        self.icon.clone()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            icon_pixmap: self.icon.clone(),
            title: APP_TITLE.to_owned(),
            description: self.tooltip.clone(),
            ..Default::default()
        }
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        build_ksni_menu(&self.menu)
    }

    fn menu_about_to_show(&mut self) {}
}

struct LinuxDriver {
    available: Arc<AtomicBool>,
    handle: Mutex<Option<KsniHandle<ScdKsniTray>>>,
    watcher: Mutex<Option<AbortHandle>>,
}

impl TrayDriver for LinuxDriver {
    fn backend(&self) -> TrayBackend {
        TrayBackend::Ksni
    }

    fn available(&self) -> bool {
        self.available.load(Ordering::Relaxed)
    }

    fn reason(&self) -> Option<String> {
        if self.available() {
            None
        } else {
            Some(NO_WATCHER_REASON.to_owned())
        }
    }

    fn apply_menu(&self, _changes: &[MenuChange]) {}

    fn sync_menu_state(&self, state: &MenuState) {
        let next = state.clone();
        let guard = self.handle.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(handle) = guard.as_ref() {
            let _ = handle.update(move |tray| {
                tray.menu = next;
            });
        }
    }

    fn set_icon(&self, icon: &TrayIconImage) {
        let ksni_icon = to_ksni_icon(icon);
        let guard = self.handle.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(handle) = guard.as_ref() {
            let _ = handle.update(move |tray| {
                tray.icon = vec![ksni_icon];
            });
        }
    }

    fn set_tooltip(&self, tooltip: &str) {
        let text = tooltip.to_owned();
        let guard = self.handle.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(handle) = guard.as_ref() {
            let _ = handle.update(move |tray| {
                tray.tooltip = text;
            });
        }
    }

    fn shutdown(&self) {
        if let Some(task) = self
            .watcher
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            task.abort();
        }
        if let Some(handle) = self
            .handle
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            handle.shutdown().wait();
        }
    }
}

impl Drop for LinuxDriver {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub(crate) fn create(
    runtime: &Handle,
    initial_menu: MenuState,
    icon: TrayIconImage,
    tooltip: String,
    events_tx: tokio_mpsc::UnboundedSender<RawTrayEvent>,
) -> Box<dyn TrayDriver> {
    let tray = ScdKsniTray {
        menu: initial_menu,
        icon: vec![to_ksni_icon(&icon)],
        tooltip,
        events_tx: events_tx.clone(),
    };
    let handle = match spawn_ksni(tray) {
        Ok(handle) => handle,
        Err(error) => {
            tracing::warn!(%error, "linux ksni tray failed to start");
            return Box::new(UnavailableDriver::new(error));
        }
    };

    let initial_online = probe_watcher(runtime);
    let available = Arc::new(AtomicBool::new(initial_online));
    let watcher_flag = Arc::clone(&available);
    let watcher = runtime
        .spawn(watch_dbus(watcher_flag, events_tx))
        .abort_handle();

    Box::new(LinuxDriver {
        available,
        handle: Mutex::new(Some(handle)),
        watcher: Mutex::new(Some(watcher)),
    })
}

fn spawn_ksni(tray: ScdKsniTray) -> Result<KsniHandle<ScdKsniTray>, String> {
    std::thread::scope(|scope| {
        scope
            .spawn(move || {
                tray.assume_sni_available(true)
                    .disable_dbus_name(is_sandboxed())
                    .spawn()
                    .map_err(|error| error.to_string())
            })
            .join()
            .unwrap_or_else(|_| Err("ksni tray spawn thread panicked".to_owned()))
    })
}

fn probe_watcher(runtime: &Handle) -> bool {
    tokio::task::block_in_place(|| {
        runtime.block_on(async {
            tokio::time::timeout(PROBE_TIMEOUT, watcher_registered())
                .await
                .is_ok_and(|registered| registered.unwrap_or(false))
        })
    })
}

async fn watcher_registered() -> Result<bool, String> {
    let connection = Connection::session()
        .await
        .map_err(|error| error.to_string())?;
    let dbus = DBusProxy::new(&connection)
        .await
        .map_err(|error| error.to_string())?;
    let name = BusName::try_from(WATCHER_NAME).map_err(|error| error.to_string())?;
    dbus.name_has_owner(name)
        .await
        .map_err(|error| error.to_string())
}

async fn watch_dbus(
    available: Arc<AtomicBool>,
    events_tx: tokio_mpsc::UnboundedSender<RawTrayEvent>,
) {
    let Ok(connection) = Connection::session().await else {
        return;
    };
    let Ok(dbus) = DBusProxy::new(&connection).await else {
        return;
    };
    let Ok(mut stream) = dbus
        .receive_name_owner_changed_with_args(&[(0, WATCHER_NAME)])
        .await
    else {
        return;
    };
    while let Some(signal) = stream.next().await {
        let Ok(args) = signal.args() else {
            continue;
        };
        let online = args.new_owner().is_some();
        let previous = available.swap(online, Ordering::Relaxed);
        if previous != online {
            let reason = (!online).then(|| NO_WATCHER_REASON.to_owned());
            if events_tx
                .send(RawTrayEvent::AvailabilityChanged {
                    available: online,
                    reason,
                })
                .is_err()
            {
                return;
            }
        }
    }
}
