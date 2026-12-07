use std::io;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use sc_app::{Scope, WindowState};
use sc_settings::SettingsHandle;
use scd_autostart::AutostartHandle;
use scd_boot::{BootHandle, RestartPlan, ShellCommand};
use scd_opener::NavigationPolicy;
use scd_settings::DesktopSettingsHandle;
use scd_tray::{CloseDecision, TrayAction, TrayShellEvent};
use tokio::sync::{broadcast, watch};

use crate::host::Host;

const TRAY_PATH: &str = "/tray.html";
const TRAY_MENU_PATH: &str = "/tray-menu.html";

impl Host {
    pub fn set_window(&self, state: WindowState) {
        if state.visible {
            self.started_hidden.store(false, Ordering::Relaxed);
        }
        let window = self.app.window();
        if window.get() != state {
            window.set(state);
        }
    }

    pub fn set_surface(&self, id: &str, visible: bool) {
        if id == "main" && visible {
            self.started_hidden.store(false, Ordering::Relaxed);
        }
        self.app.set_surface(id, visible);
    }

    pub fn drop_surface(&self, id: &str) {
        self.app.drop_surface(id);
    }

    pub fn navigation_policy(&self) -> NavigationPolicy {
        NavigationPolicy::loopback(self.server.port(), self.dev_ui.as_deref())
    }

    pub fn current_route(&self) -> Option<String> {
        let raw = self.app.store().get(crate::UI_ROUTE_KEY)?;
        let pathname = raw.value.get("pathname")?.as_str()?;
        let normalized = crate::ui_scroll::normalize_pathname(pathname);
        (normalized != "/").then_some(normalized)
    }

    pub fn issue_main_url(&self) -> String {
        let path = self
            .current_route()
            .filter(|route| !route.rsplit('/').next().is_some_and(|s| s.contains('.')))
            .unwrap_or_else(|| "/".to_owned());
        self.server.issue_url_for(&path, Scope::Main)
    }

    pub fn issue_main_boot(&self) -> (String, String) {
        let path = self
            .current_route()
            .filter(|route| !route.rsplit('/').next().is_some_and(|s| s.contains('.')))
            .unwrap_or_else(|| "/".to_owned());
        self.server.issue_boot_url(&path, Scope::Main)
    }

    pub fn auth_header_name(&self) -> &'static str {
        scd_http::AUTH_HEADER
    }

    pub fn set_route_from_tray(&self, route: &str) {
        let clean = route.trim().trim_start_matches('/');
        let pathname = match clean {
            "" | "home" => "/home".to_owned(),
            "settings" => "/settings".to_owned(),
            "offline" | "downloads" => "/offline".to_owned(),
            "star" => "/star".to_owned(),
            "library" => "/library".to_owned(),
            "chats" | "rooms" => "/chats".to_owned(),
            other => format!("/{other}"),
        };
        self.app
            .state::<crate::ui_voice::VoiceUiController>()
            .set_route(&self.app, pathname);
    }

    pub fn issue_tray_url(&self) -> String {
        self.server.issue_url_for(TRAY_PATH, Scope::Main)
    }

    pub fn issue_tray_menu_url(&self) -> String {
        self.server.issue_url_for(TRAY_MENU_PATH, Scope::Main)
    }

    pub fn attach_tray_menu(&self, raw_handle: isize) {
        let app = self.app.clone();
        self.tray.attach_menu_window(
            raw_handle,
            Some(Arc::new(move |visible| {
                app.set_surface("tray-menu", visible);
            })),
        );
    }

    pub fn boot(&self) -> &BootHandle {
        &self.boot
    }

    pub fn shell_commands(&self) -> broadcast::Receiver<ShellCommand> {
        self.boot.shell_commands()
    }

    pub fn starts_hidden(&self) -> bool {
        self.app.state::<AutostartHandle>().starts_hidden() && !self.instance.launched_by_link()
    }

    pub fn mark_started_hidden(&self, hidden: bool) {
        self.started_hidden.store(hidden, Ordering::Relaxed);
    }

    pub fn focus_requests(&self) -> broadcast::Receiver<()> {
        self.instance.focus_requests()
    }

    pub fn window_title(&self) -> watch::Receiver<String> {
        self.title.clone()
    }

    pub fn open_urls<S: AsRef<str>>(&self, urls: &[S]) {
        self.instance.open_urls(urls);
    }

    pub fn attach_window_icon(&self, hwnd: isize) {
        if let Some(driver) = &self.window_icon {
            driver.attach_window(hwnd);
        }
    }

    pub fn attach_badge(&self, hwnd: isize) {
        self.badge.attach_window(hwnd);
    }

    pub fn attach_media_keys(&self, hwnd: isize) {
        self.media_keys.attach_window(hwnd);
    }

    pub fn tray_events(&self) -> broadcast::Receiver<TrayShellEvent> {
        self.tray.shell_events()
    }

    pub fn close_decision(&self) -> CloseDecision {
        self.tray.close_decision()
    }

    pub fn request_close(&self) -> CloseDecision {
        self.tray.request_close()
    }

    pub fn attach_taskbar(&self, hwnd: isize) {
        self.tray.attach_taskbar(hwnd);
    }

    pub async fn flush_stores(&self) {
        let _ = self.app.state::<SettingsHandle>().flush().await;
        let _ = self.app.state::<DesktopSettingsHandle>().flush().await;
        let _ = self.app.state::<AutostartHandle>().flush().await;
    }

    pub async fn prepare_restart(&self, custom_plan: Option<RestartPlan>) -> io::Result<()> {
        self.flush_stores().await;
        self.tray.persist_popover_position();
        self.themes.shutdown();
        self.instance.shutdown();
        let plan = match custom_plan {
            Some(plan) => plan,
            None => self.boot.restart_plan()?,
        };
        self.boot.spawn_relaunch(&plan)?;
        self.tray.trigger_action(TrayAction::Quit);
        Ok(())
    }

    pub fn shutdown_for_exit(&self, hidden: bool) {
        self.tray.persist_popover_position();
        self.themes.shutdown_with_visibility(hidden);
        self.voice.shutdown();
        self.tray.shutdown();
        self.instance.shutdown();
    }
}
