use sc_app::Change;
use scd_boot::ShellCommand;
use scd_host::Host;
use scd_settings::DesktopSettingsHandle;
use scd_tray::TrayShellEvent;
use tauri::{AppHandle, Manager};
use tokio::sync::broadcast::error::RecvError;

use crate::{main_window, popover, tray_menu};

#[cfg(target_os = "linux")]
const WINDOW_ICON_SIZE: u32 = 256;

pub fn spawn_listeners(app: &AppHandle, host: &Host) {
    spawn_focus(app.clone(), host);
    spawn_title(app.clone(), host);
    spawn_zoom(app.clone(), host);
    spawn_shell_commands(app.clone(), host);
    spawn_tray_events(app.clone(), host);
}

fn spawn_focus(handle: AppHandle, host: &Host) {
    let mut focus = host.focus_requests();
    tauri::async_runtime::spawn(async move {
        while let Ok(()) | Err(RecvError::Lagged(_)) = focus.recv().await {
            main_window::show(&handle);
        }
    });
}

fn spawn_title(handle: AppHandle, host: &Host) {
    let mut title = host.window_title();
    tauri::async_runtime::spawn(async move {
        while title.changed().await.is_ok() {
            let text = title.borrow_and_update().clone();
            main_window::set_title(&handle, text);
        }
    });
}

fn spawn_zoom(handle: AppHandle, host: &Host) {
    let desktop = host.app().state::<DesktopSettingsHandle>().clone();
    let mut last_scale = desktop.get().ui_scale;
    let mut bus = host.app().store().bus().subscribe();
    tauri::async_runtime::spawn(async move {
        loop {
            match bus.recv().await {
                Ok(Change::Slice(slice)) if &*slice.key == scd_settings::SLICE_KEY => {}
                Ok(_) => continue,
                Err(RecvError::Closed) => return,
                Err(RecvError::Lagged(_)) => {}
            }
            let next_scale = desktop.get().ui_scale;
            if next_scale != last_scale {
                last_scale = next_scale;
                main_window::apply_zoom(&handle);
            }
        }
    });
}

fn spawn_shell_commands(handle: AppHandle, host: &Host) {
    let mut commands = host.shell_commands();
    tauri::async_runtime::spawn(async move {
        loop {
            match commands.recv().await {
                Ok(ShellCommand::MainDpr(_)) => main_window::apply_zoom(&handle),
                Ok(ShellCommand::Restart) => {
                    if let Some(host) = handle.try_state::<Host>()
                        && let Err(error) = host.prepare_restart(None).await
                    {
                        tracing::warn!(%error, "app restart failed");
                    }
                }
                Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return,
            }
        }
    });
}

fn spawn_tray_events(handle: AppHandle, host: &Host) {
    let mut tray_events = host.tray_events();
    tauri::async_runtime::spawn(async move {
        loop {
            match tray_events.recv().await {
                Ok(TrayShellEvent::ShowWindow) => main_window::show(&handle),
                Ok(TrayShellEvent::HideWindow) => main_window::hide(&handle),
                Ok(TrayShellEvent::TogglePopover { anchor, trigger }) => {
                    popover::toggle(&handle, anchor, trigger);
                }
                Ok(TrayShellEvent::HidePopover) => popover::hide(&handle),
                Ok(TrayShellEvent::ToggleMenu { anchor }) => tray_menu::toggle(&handle, anchor),
                Ok(TrayShellEvent::HideMenu) => tray_menu::hide(&handle),
                Ok(TrayShellEvent::Navigate { .. }) => {}
                Ok(TrayShellEvent::StartPopoverDrag) => popover::start_drag(&handle),
                Ok(TrayShellEvent::PopoverDpr { dpr }) => popover::report_dpr(&handle, dpr),
                Ok(TrayShellEvent::Quit) => {
                    handle.exit(0);
                    return;
                }
                Ok(TrayShellEvent::AskClose) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return,
            }
        }
    });
}

#[cfg(target_os = "linux")]
pub fn follow_linux_window_icon(app: AppHandle, window: &tauri::WebviewWindow, host: &Host) {
    let icon_handle = host.app_icon().clone();
    let initial = icon_handle.state();
    apply_linux_window_icon(window, icon_handle.icon_rgba(WINDOW_ICON_SIZE));
    let mut last_version = initial.version;
    let mut bus = host.app().store().bus().subscribe();
    tauri::async_runtime::spawn(async move {
        loop {
            match bus.recv().await {
                Ok(Change::Slice(slice)) if &*slice.key == sc_app_icon::STATE_KEY => {}
                Ok(_) => continue,
                Err(RecvError::Closed) => return,
                Err(RecvError::Lagged(_)) => {}
            }
            let next_version = icon_handle.state().version;
            if next_version != last_version {
                last_version = next_version;
                let rgba = icon_handle.icon_rgba(WINDOW_ICON_SIZE);
                let target = app.clone();
                let _ = app.run_on_main_thread(move || {
                    if let Some(window) = target.get_webview_window(main_window::MAIN) {
                        apply_linux_window_icon(&window, rgba);
                    }
                });
            }
        }
    });
}

#[cfg(target_os = "linux")]
fn apply_linux_window_icon(window: &tauri::WebviewWindow, icon: sc_app_icon::IconRgba) {
    let image = tauri::image::Image::new_owned(icon.rgba, icon.width, icon.height);
    let _ = window.set_icon(image);
}
