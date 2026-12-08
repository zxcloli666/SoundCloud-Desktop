mod action;
mod config;
mod driver;
mod handle;
mod icon;
mod labels;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
mod linux_menu;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
mod macos_panel;
#[cfg(target_os = "macos")]
mod macos_panel_monitors;
#[cfg(target_os = "macos")]
mod macos_panel_view;
mod manager;
mod manager_close;
mod manager_events;
mod menu;
mod menu_build;
mod menu_diff;
mod menu_panel;
pub mod menu_placement;
mod muda_menu;
pub mod native_menu;
mod platform;
pub mod popover;
mod popover_position;
mod rpc;
mod taskbar;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
mod windows_flyout;
#[cfg(target_os = "windows")]
mod windows_surface;

use std::sync::{Arc, Mutex};

use sc_app::Builder;
use tokio::sync::{broadcast, mpsc};

use crate::config::Backend;
use crate::driver::UnavailableDriver;
use crate::handle::Running;
use crate::manager::{ActionCallback, Manager};

pub use crate::action::{
    CloseDecision, ClosePreference, ClosePromptAction, CloseSaveFailedNotice, LeftClickAction,
    PopoverTrigger, TrayAction, TrayAnchor, TrayRect, TrayShellEvent, decide_close,
};
pub use crate::config::{CloseSaveCallback, CloseSaveFuture, TrayConfig};
pub use crate::driver::{RawTrayEvent, TrayBackend, TrayDriver};
pub use crate::handle::TrayHandle;
pub use crate::icon::{TrayIconImage, decode_png, default_icon, with_dot};
pub use crate::labels::TrayLabels;
pub use crate::manager::TrayStatus;
pub use crate::menu::{
    MenuChange, MenuEntry, MenuItemId, MenuQuality, MenuState, build_menu, diff_menu,
    truncate_chars, truncate_tooltip,
};
pub use crate::menu_panel::VisibilityCallback;
pub use crate::menu_placement::{
    MACOS_REOPEN_GUARD, MenuGuard, MonitorBounds, TRAY_MENU_GAP_MACOS, TRAY_MENU_GAP_WINDOWS,
    TRAY_MENU_INITIAL_HEIGHT, TRAY_MENU_MARGIN, TRAY_MENU_WIDTH_MACOS, TRAY_MENU_WIDTH_WINDOWS,
    TaskbarEdge, WINDOWS_REOPEN_GUARD, WINDOWS_SETTLE, WorkArea, clamp_menu_height,
    detect_taskbar_edge, pick_monitor, place_flyout, place_under_status_item, tray_menu_width,
};
pub use crate::native_menu::{
    MenuActivityItem, MenuActivityKind, MenuBadge, MenuBuildOptions, MenuGeometry, MenuNowPlaying,
    MenuRoom, MenuSleep, MenuStar, MenuUpdate, NativeMenuAction, NativeMenuController,
    NativeMenuModel, build_menu_scene, is_clock_only_key, is_menu_slice_key, measure_menu_height,
    menu_focus_groups, now_epoch_ms,
};
pub use crate::popover::{
    MINI_PLAYER_FILE, PLACEMENT_TOLERANCE, POPOVER_GAP, POPOVER_H, POPOVER_LABEL, POPOVER_MARGIN,
    POPOVER_W, Point, PopoverSpec, PopoverState, PositionMemory, REOPEN_DEBOUNCE, Screen,
    ToggleDecision, anchor_point, anchored, fit,
};
pub use crate::rpc::{ClosePromptChooseArgs, ReportDprArgs};

pub const SLICE_KEY: &str = "tray.status";
pub const POPOVER_EVENT: &str = "tray.popover";
pub const CLOSE_PROMPT_EVENT: &str = "tray.close_prompt";
pub const CLOSE_SAVE_FAILED_EVENT: &str = "tray.close_save_failed";

const SHELL_CAPACITY: usize = 32;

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
    let data_dir = config.data_dir;
    let on_availability = config.on_availability;
    let on_close_save = config.on_close_save;

    let (driver, pump, events) = match config.backend {
        Backend::System => {
            let (tx, rx) = mpsc::unbounded_channel();
            let driver = platform::create_driver(
                app.runtime(),
                main_thread.clone(),
                initial_menu.clone(),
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
        popover_open: false,
        close_prompt_open: false,
    };
    let slice = app.slice(SLICE_KEY, initial_status);
    let popover_event = app.event::<TrayAnchor>(POPOVER_EVENT);
    let close_prompt_event = app.event::<()>(CLOSE_PROMPT_EVENT);
    let close_save_failed_event = app.event::<CloseSaveFailedNotice>(CLOSE_SAVE_FAILED_EVENT);
    let (shell_tx, _) = broadcast::channel(SHELL_CAPACITY);
    let callback: ActionCallback = Arc::new(on_action);

    if let Some(notify) = &on_availability {
        notify(available);
    }

    let popover = PopoverState::load(data_dir.as_deref());
    let manager = Arc::new(Manager::new(
        driver,
        initial_menu,
        close_preference,
        left_click,
        base_icon,
        slice.clone(),
        popover_event,
        close_prompt_event,
        close_save_failed_event,
        shell_tx.clone(),
        callback,
        on_availability,
        on_close_save,
        popover,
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
