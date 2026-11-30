mod action;
mod driver;
mod icon;
mod labels;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
mod manager;
mod menu;
mod muda_menu;
mod platform;
mod rpc;
mod taskbar;
#[cfg(target_os = "windows")]
mod windows;

use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{Builder, Slice};
use tokio::sync::{broadcast, mpsc};
use tokio::task::AbortHandle;

use crate::driver::UnavailableDriver;
use crate::manager::{ActionCallback, AvailabilityCallback, Manager};
use crate::platform::{EventPump, MainThread};
use crate::taskbar::TaskbarHandle;

pub use crate::action::{
    CloseDecision, ClosePreference, LeftClickAction, TrayAction, TrayAnchor, TrayRect,
    TrayShellEvent, decide_close,
};
pub use crate::driver::{RawTrayEvent, TrayBackend, TrayDriver};
pub use crate::icon::{TrayIconImage, decode_png, default_icon, with_dot};
pub use crate::labels::TrayLabels;
pub use crate::manager::TrayStatus;
pub use crate::menu::{MenuChange, MenuEntry, MenuItemId, MenuState, build_menu, diff_menu};

pub const SLICE_KEY: &str = "tray.status";
pub const POPOVER_EVENT: &str = "tray.popover";
pub const CLOSE_PROMPT_EVENT: &str = "tray.close_prompt";

const DEFAULT_TOOLTIP: &str = "SoundCloud Desktop";
const SHELL_CAPACITY: usize = 32;

enum Backend {
    System,
    Disabled,
    Custom {
        driver: Box<dyn TrayDriver>,
        events: Option<mpsc::UnboundedReceiver<RawTrayEvent>>,
    },
}

pub struct TrayConfig {
    backend: Backend,
    main_thread: Option<MainThread>,
    tooltip: String,
    icon: Option<TrayIconImage>,
    left_click: LeftClickAction,
    close_preference: ClosePreference,
    initial_menu: MenuState,
    on_availability: Option<AvailabilityCallback>,
}

impl TrayConfig {
    pub fn system() -> Self {
        Self {
            backend: Backend::System,
            main_thread: None,
            tooltip: DEFAULT_TOOLTIP.to_owned(),
            icon: None,
            left_click: LeftClickAction::default(),
            close_preference: ClosePreference::default(),
            initial_menu: MenuState::default(),
            on_availability: None,
        }
    }

    pub fn disabled() -> Self {
        Self {
            backend: Backend::Disabled,
            ..Self::system()
        }
    }

    pub fn custom(
        driver: Box<dyn TrayDriver>,
        events: Option<mpsc::UnboundedReceiver<RawTrayEvent>>,
    ) -> Self {
        Self {
            backend: Backend::Custom { driver, events },
            ..Self::system()
        }
    }

    pub fn on_main_thread(
        &mut self,
        dispatch: impl Fn(Box<dyn FnOnce() + Send>) + Send + Sync + 'static,
    ) {
        self.main_thread = Some(Arc::new(dispatch));
    }

    pub fn with_initial_menu(mut self, menu: MenuState) -> Self {
        self.initial_menu = menu;
        self
    }

    pub fn with_close_preference(mut self, preference: ClosePreference) -> Self {
        self.close_preference = preference;
        self
    }

    pub fn with_left_click(mut self, action: LeftClickAction) -> Self {
        self.left_click = action;
        self
    }

    pub fn with_icon(mut self, icon: TrayIconImage) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = tooltip.into();
        self
    }

    pub fn on_availability(mut self, callback: impl Fn(bool) + Send + Sync + 'static) -> Self {
        self.on_availability = Some(Arc::new(callback));
        self
    }
}

impl Default for TrayConfig {
    fn default() -> Self {
        Self::system()
    }
}

struct Running {
    _pump: Option<EventPump>,
    task: Option<AbortHandle>,
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }
}

#[derive(Clone)]
pub struct TrayHandle {
    manager: Arc<Manager>,
    slice: Slice<TrayStatus>,
    shell_tx: broadcast::Sender<TrayShellEvent>,
    main_thread: Option<MainThread>,
    running: Arc<Mutex<Option<Running>>>,
}

impl TrayHandle {
    pub fn status(&self) -> TrayStatus {
        self.manager.status()
    }

    pub fn is_available(&self) -> bool {
        self.manager.status().available
    }

    pub fn close_decision(&self) -> CloseDecision {
        self.manager.close_decision()
    }

    pub fn request_close(&self) -> CloseDecision {
        self.manager.request_close()
    }

    pub fn sync_menu(&self, menu: MenuState) {
        self.manager.sync_menu(menu);
    }

    pub fn set_close_preference(&self, preference: ClosePreference) -> TrayStatus {
        self.manager.set_close_preference(preference)
    }

    pub fn set_left_click(&self, action: LeftClickAction) {
        self.manager.set_left_click(action);
    }

    pub fn set_unread(&self, unread: bool) {
        self.manager.set_unread(unread);
    }

    pub fn set_icon(&self, icon: TrayIconImage) {
        self.manager.set_icon(icon);
    }

    pub fn set_tooltip(&self, tooltip: &str) {
        self.manager.set_tooltip(tooltip);
    }

    pub fn show_window(&self) {
        self.manager.show_window();
    }

    pub fn hide_popover(&self) {
        self.manager.hide_popover();
    }

    pub fn trigger_action(&self, action: TrayAction) {
        self.manager.trigger_action(action, None);
    }

    pub fn shell_events(&self) -> broadcast::Receiver<TrayShellEvent> {
        self.shell_tx.subscribe()
    }

    pub fn attach_taskbar(&self, hwnd: isize) {
        let taskbar = TaskbarHandle::attach(
            hwnd,
            self.main_thread.clone(),
            self.manager.action_callback(),
            self.manager.menu_state(),
        );
        self.manager.attach_taskbar(taskbar);
    }

    pub fn slice(&self) -> &Slice<TrayStatus> {
        &self.slice
    }

    pub fn shutdown(&self) {
        let running = self
            .running
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        drop(running);
        self.manager.shutdown();
    }
}

pub fn register(
    app: &mut Builder,
    config: TrayConfig,
    on_action: impl Fn(TrayAction) + Send + Sync + 'static,
) -> TrayHandle {
    let base_icon = config.icon.unwrap_or_else(default_icon);
    let main_thread = config.main_thread;
    let initial_menu = config.initial_menu;
    let close_preference = config.close_preference;
    let left_click = config.left_click;
    let on_availability = config.on_availability;

    let (driver, pump, events) = match config.backend {
        Backend::System => {
            let (tx, rx) = mpsc::unbounded_channel();
            let driver = platform::create_driver(
                app.runtime(),
                main_thread.clone(),
                initial_menu,
                base_icon.clone(),
                config.tooltip,
                tx.clone(),
            );
            let pump = platform::start_pump(driver.backend(), tx);
            let rx = (driver.backend() != TrayBackend::Unavailable).then_some(rx);
            (driver, pump, rx)
        }
        Backend::Disabled => (
            Box::new(UnavailableDriver::new("tray disabled")) as Box<dyn TrayDriver>,
            None,
            None,
        ),
        Backend::Custom { driver, events } => (driver, None, events),
    };

    let available = driver.available();
    let initial_status = TrayStatus {
        available,
        backend: driver.backend(),
        reason: driver.reason(),
        close_decision: decide_close(close_preference, available),
    };
    let slice = app.slice(SLICE_KEY, initial_status);
    let popover_event = app.event::<TrayAnchor>(POPOVER_EVENT);
    let close_prompt_event = app.event::<()>(CLOSE_PROMPT_EVENT);
    let (shell_tx, _) = broadcast::channel(SHELL_CAPACITY);
    let callback: ActionCallback = Arc::new(on_action);

    if let Some(notify) = &on_availability {
        notify(available);
    }

    let manager = Arc::new(Manager::new(
        driver,
        initial_menu,
        close_preference,
        left_click,
        base_icon,
        slice.clone(),
        popover_event,
        close_prompt_event,
        shell_tx.clone(),
        callback,
        on_availability,
    ));

    let task = events.map(|mut rx| {
        let manager = Arc::clone(&manager);
        app.runtime()
            .spawn(async move {
                while let Some(event) = rx.recv().await {
                    manager.handle_raw(event);
                }
            })
            .abort_handle()
    });

    let handle = TrayHandle {
        manager,
        slice,
        shell_tx,
        main_thread,
        running: Arc::new(Mutex::new(Some(Running { _pump: pump, task }))),
    };
    app.provide(handle.clone());
    rpc::register_methods(app);
    handle
}
