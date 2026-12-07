use std::sync::Arc;

use sc_app::Change;
use scd_boot::ShellCommand;
use scd_host::Host;
use scd_settings::DesktopSettingsHandle;
use scd_tray::TrayShellEvent;
use tao::event_loop::EventLoopProxy;
use tokio::runtime::Handle;
use tokio::sync::broadcast::error::RecvError;

use crate::UserEvent;

pub fn spawn_listeners(proxy: &EventLoopProxy<UserEvent>, host: &Arc<Host>, runtime: &Handle) {
    spawn_focus(proxy.clone(), host, runtime);
    spawn_title(proxy.clone(), host, runtime);
    spawn_zoom(proxy.clone(), host, runtime);
    spawn_background(proxy.clone(), host, runtime);
    spawn_shell_commands(proxy.clone(), Arc::clone(host), runtime);
    spawn_tray_events(proxy.clone(), Arc::clone(host), runtime);
    #[cfg(target_os = "linux")]
    spawn_linux_window_icon(proxy.clone(), host, runtime);
}

fn spawn_focus(proxy: EventLoopProxy<UserEvent>, host: &Host, runtime: &Handle) {
    let mut focus = host.focus_requests();
    runtime.spawn(async move {
        while let Ok(()) | Err(RecvError::Lagged(_)) = focus.recv().await {
            if proxy.send_event(UserEvent::ShowMain).is_err() {
                return;
            }
        }
    });
}

fn spawn_title(proxy: EventLoopProxy<UserEvent>, host: &Host, runtime: &Handle) {
    let mut title = host.window_title();
    runtime.spawn(async move {
        while title.changed().await.is_ok() {
            let text = title.borrow_and_update().clone();
            if proxy.send_event(UserEvent::SetTitle(text)).is_err() {
                return;
            }
        }
    });
}

fn spawn_zoom(proxy: EventLoopProxy<UserEvent>, host: &Host, runtime: &Handle) {
    let desktop = host.app().state::<DesktopSettingsHandle>().clone();
    let mut last_scale = desktop.get().ui_scale;
    let mut bus = host.app().store().bus().subscribe();
    runtime.spawn(async move {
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
                if proxy.send_event(UserEvent::ApplyZoom).is_err() {
                    return;
                }
            }
        }
    });
}

fn spawn_background(proxy: EventLoopProxy<UserEvent>, host: &Host, runtime: &Handle) {
    let themes = host.themes().clone();
    let mut last_bg = themes.look().bg;
    let mut bus = host.app().store().bus().subscribe();
    runtime.spawn(async move {
        loop {
            match bus.recv().await {
                Ok(Change::Slice(slice)) if &*slice.key == scd_themes::LOOK_KEY => {}
                Ok(_) => continue,
                Err(RecvError::Closed) => return,
                Err(RecvError::Lagged(_)) => {}
            }
            let next_bg = themes.look().bg;
            if next_bg != last_bg {
                last_bg = next_bg.clone();
                if proxy.send_event(UserEvent::SetBackground(next_bg)).is_err() {
                    return;
                }
            }
        }
    });
}

fn spawn_shell_commands(proxy: EventLoopProxy<UserEvent>, host: Arc<Host>, runtime: &Handle) {
    let mut commands = host.shell_commands();
    runtime.spawn(async move {
        loop {
            match commands.recv().await {
                Ok(ShellCommand::MainDpr(_)) => {
                    if proxy.send_event(UserEvent::ApplyZoom).is_err() {
                        return;
                    }
                }
                Ok(ShellCommand::Restart) => {
                    if let Err(error) = host.prepare_restart(None).await {
                        tracing::warn!(%error, "app restart failed");
                    }
                }
                Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return,
            }
        }
    });
}

fn spawn_tray_events(proxy: EventLoopProxy<UserEvent>, host: Arc<Host>, runtime: &Handle) {
    let mut tray_events = host.tray_events();
    runtime.spawn(async move {
        loop {
            match tray_events.recv().await {
                Ok(TrayShellEvent::ShowWindow) => {
                    if proxy.send_event(UserEvent::ShowMain).is_err() {
                        return;
                    }
                }
                Ok(TrayShellEvent::HideWindow) => {
                    if proxy.send_event(UserEvent::HideMain).is_err() {
                        return;
                    }
                }
                Ok(TrayShellEvent::TogglePopover { anchor, trigger }) => {
                    if proxy
                        .send_event(UserEvent::TogglePopover { anchor, trigger })
                        .is_err()
                    {
                        return;
                    }
                }
                Ok(TrayShellEvent::HidePopover) => {
                    if proxy.send_event(UserEvent::HidePopover).is_err() {
                        return;
                    }
                }
                Ok(TrayShellEvent::ToggleMenu { anchor }) => {
                    if proxy.send_event(UserEvent::ToggleMenu { anchor }).is_err() {
                        return;
                    }
                }
                Ok(TrayShellEvent::HideMenu) => {
                    if proxy.send_event(UserEvent::HideMenu).is_err() {
                        return;
                    }
                }
                Ok(TrayShellEvent::Navigate { route }) => {
                    host.set_route_from_tray(&route);
                }
                Ok(TrayShellEvent::StartPopoverDrag) => {
                    if proxy.send_event(UserEvent::StartPopoverDrag).is_err() {
                        return;
                    }
                }
                Ok(TrayShellEvent::PopoverDpr { dpr }) => {
                    if proxy.send_event(UserEvent::PopoverDpr(dpr)).is_err() {
                        return;
                    }
                }
                Ok(TrayShellEvent::Quit) => {
                    let _ = proxy.send_event(UserEvent::Quit);
                    return;
                }
                Ok(TrayShellEvent::AskClose) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return,
            }
        }
    });
}

#[cfg(target_os = "linux")]
fn spawn_linux_window_icon(proxy: EventLoopProxy<UserEvent>, host: &Host, runtime: &Handle) {
    let icon_handle = host.app_icon().clone();
    let mut last_version = icon_handle.state().version;
    let mut bus = host.app().store().bus().subscribe();
    runtime.spawn(async move {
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
                let rgba = icon_handle.icon_rgba(crate::icons::WINDOW_ICON_SIZE);
                if proxy.send_event(UserEvent::SetIcon(rgba)).is_err() {
                    return;
                }
            }
        }
    });
}
