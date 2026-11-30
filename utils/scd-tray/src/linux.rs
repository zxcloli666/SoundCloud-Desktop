use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use futures_util::StreamExt;
use tokio::runtime::Handle;
use tokio::sync::mpsc as tokio_mpsc;
use tokio::task::AbortHandle;
use tray_icon::{TrayIcon, TrayIconBuilder};
use zbus::Connection;
use zbus::fdo::DBusProxy;
use zbus::names::BusName;

use crate::driver::{RawTrayEvent, TrayBackend, TrayDriver, UnavailableDriver};
use crate::icon::TrayIconImage;
use crate::menu::{MenuChange, MenuState};
use crate::muda_menu::{NativeMenuItems, to_tray_icon};
use crate::platform::TRAY_ID;

const WATCHER_NAME: &str = "org.kde.StatusNotifierWatcher";
const PROBE_TIMEOUT: Duration = Duration::from_millis(1500);
const NO_WATCHER_REASON: &str = "no StatusNotifierWatcher on session D-Bus";

enum Command {
    ApplyMenu(Vec<MenuChange>),
    SetIcon(TrayIconImage),
    SetTooltip(String),
    Shutdown,
}

struct LinuxDriver {
    available: Arc<AtomicBool>,
    tx: Mutex<Option<mpsc::Sender<Command>>>,
    thread: Mutex<Option<JoinHandle<()>>>,
    watcher: Mutex<Option<AbortHandle>>,
}

impl LinuxDriver {
    fn send(&self, command: Command) {
        let guard = self.tx.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(tx) = guard.as_ref() {
            let _ = tx.send(command);
        }
    }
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

    fn shutdown(&self) {
        if let Some(task) = self
            .watcher
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            task.abort();
        }
        if let Some(tx) = self
            .tx
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            let _ = tx.send(Command::Shutdown);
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
    let (cmd_tx, cmd_rx) = mpsc::channel();
    let (ready_tx, ready_rx) = mpsc::channel();
    let spawned = thread::Builder::new()
        .name("scd-tray-linux".to_owned())
        .spawn(move || run_loop(initial_menu, icon, tooltip, cmd_rx, ready_tx));
    let thread = match spawned {
        Ok(thread) => thread,
        Err(error) => {
            tracing::warn!(%error, "linux tray thread failed to spawn");
            return Box::new(UnavailableDriver::new(error.to_string()));
        }
    };
    match ready_rx.recv() {
        Ok(Ok(())) => {}
        Ok(Err(error)) => {
            tracing::warn!(%error, "linux ksni tray failed to start");
            let _ = thread.join();
            return Box::new(UnavailableDriver::new(error));
        }
        Err(_) => {
            tracing::warn!("linux tray thread exited before starting");
            let _ = thread.join();
            return Box::new(UnavailableDriver::new("linux tray thread stopped"));
        }
    }

    let initial_online = probe_watcher(runtime);
    let available = Arc::new(AtomicBool::new(initial_online));
    let watcher_flag = Arc::clone(&available);
    let watcher = runtime
        .spawn(watch_dbus(watcher_flag, events_tx))
        .abort_handle();

    Box::new(LinuxDriver {
        available,
        tx: Mutex::new(Some(cmd_tx)),
        thread: Mutex::new(Some(thread)),
        watcher: Mutex::new(Some(watcher)),
    })
}

fn run_loop(
    initial_menu: MenuState,
    icon: TrayIconImage,
    tooltip: String,
    cmd_rx: mpsc::Receiver<Command>,
    ready_tx: mpsc::Sender<Result<(), String>>,
) {
    let built = build_tray(initial_menu, icon, tooltip);
    let (tray, items) = match built {
        Ok(pair) => pair,
        Err(error) => {
            let _ = ready_tx.send(Err(error));
            return;
        }
    };
    let _ = ready_tx.send(Ok(()));
    while let Ok(command) = cmd_rx.recv() {
        match command {
            Command::ApplyMenu(changes) => items.apply(&changes),
            Command::SetIcon(image) => match to_tray_icon(&image) {
                Ok(icon) => {
                    if let Err(error) = tray.set_icon(Some(icon)) {
                        tracing::warn!(%error, "linux tray set_icon failed");
                    }
                }
                Err(error) => tracing::warn!(%error, "linux tray icon decode failed"),
            },
            Command::SetTooltip(text) => {
                tray.set_title(Some(&text));
                if let Err(error) = tray.set_tooltip(Some(text)) {
                    tracing::warn!(%error, "linux tray set_tooltip failed");
                }
            }
            Command::Shutdown => break,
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
        .with_title(&tooltip)
        .with_tooltip(tooltip)
        .with_menu(Box::new(menu))
        .with_icon(tray_icon)
        .build()
        .map_err(|error| error.to_string())?;
    Ok((tray, items))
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
