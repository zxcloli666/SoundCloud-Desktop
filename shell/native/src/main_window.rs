use std::path::{Path, PathBuf};
use std::sync::Arc;

#[cfg(target_os = "linux")]
use gtk::prelude::{GtkWindowExt, WidgetExt};
use sc_app::WindowState;
#[cfg(target_os = "linux")]
use sc_app_icon::IconRgba;
use scd_dialogs::RawParent;
use scd_host::Host;
use scd_settings::DesktopSettingsHandle;
use tao::dpi::LogicalSize;
use tao::event_loop::{ControlFlow, EventLoopProxy, EventLoopWindowTarget};
#[cfg(target_os = "linux")]
use tao::platform::unix::WindowExtUnix;
use tao::window::{Window, WindowBuilder, WindowId};
use tokio::runtime::Handle;
use tokio::task::AbortHandle;
use url::Url;
use wry::{WebContext, WebView};

#[cfg(windows)]
use tao::platform::windows::WindowExtWindows;

use crate::config::{
    APP_TITLE, MAIN_DEFAULT_HEIGHT, MAIN_DEFAULT_WIDTH, MAIN_LABEL, MAIN_MIN_HEIGHT,
    MAIN_MIN_WIDTH, parse_rgba,
};
use crate::load_error::{LoadErrorAction, LoadErrorController};
use crate::load_error_scene::{LoadDiagnosis, LoadErrorKind};
use crate::minimize::MinimizeMachine;
use crate::paint_timer::PaintTimer;
use crate::snapshot::{self, OverlayInput, PlatformSnapshotLayer};
use crate::visibility::VisibilityState;
use crate::webview::MainWebViewOpts;
use crate::window_bounds::BoundsTracker;
use crate::{UserEvent, icons, webview};

pub struct MainWindowHost {
    pub window: Window,
    desktop: DesktopSettingsHandle,
    pub(crate) webview: Option<WebView>,
    pub(crate) visibility: VisibilityState,
    pub(crate) bg_hex: String,
    pub(crate) bounds: BoundsTracker,
    pub(crate) paint: PaintTimer,
    pub(crate) minimize: MinimizeMachine,
    pub(crate) snapshot: PlatformSnapshotLayer,
    pub(crate) load_error: LoadErrorController,
    pub(crate) hidden_to_tray: bool,
    pub(crate) unload_timer: Option<AbortHandle>,
    pub(crate) capture_timer: Option<AbortHandle>,
    pub(crate) swap_timer: Option<AbortHandle>,
    pub(crate) occlusion_poll_timer: Option<AbortHandle>,
}

impl MainWindowHost {
    pub fn create(
        target: &EventLoopWindowTarget<UserEvent>,
        web_context: &mut WebContext,
        host: &Arc<Host>,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
        data_dir: &Path,
        log_dir: PathBuf,
    ) -> Result<Self, String> {
        let bg_hex = host.themes().look().bg;
        let bg_rgba = parse_rgba(&bg_hex);
        let bounds = BoundsTracker::load(data_dir);
        let starts_hidden = host.starts_hidden();

        let mut builder = WindowBuilder::new()
            .with_title(APP_TITLE)
            .with_inner_size(LogicalSize::new(MAIN_DEFAULT_WIDTH, MAIN_DEFAULT_HEIGHT))
            .with_min_inner_size(LogicalSize::new(MAIN_MIN_WIDTH, MAIN_MIN_HEIGHT))
            .with_decorations(false)
            .with_background_color(bg_rgba)
            .with_visible(initial_window_visible(
                starts_hidden,
                cfg!(target_os = "linux"),
            ));

        if let Some(icon) = icons::from_rgba(host.app_icon().icon_rgba(icons::WINDOW_ICON_SIZE)) {
            builder = builder.with_window_icon(Some(icon));
        }

        builder = bounds.apply_to_builder(builder);
        let window = builder.build(target).map_err(|e| e.to_string())?;
        bounds.restore_position(&window);

        #[cfg(windows)]
        attach_windows_integrations(&window, host);

        let snapshot = PlatformSnapshotLayer::attach(&window, proxy, bg_rgba);

        let mut this = Self {
            desktop: host.app().state::<DesktopSettingsHandle>().clone(),
            window,
            webview: None,
            visibility: VisibilityState::new(),
            bg_hex,
            bounds,
            paint: PaintTimer::new(!starts_hidden),
            minimize: MinimizeMachine::new(),
            snapshot,
            load_error: LoadErrorController::new(log_dir),
            hidden_to_tray: starts_hidden,
            unload_timer: None,
            capture_timer: None,
            swap_timer: None,
            occlusion_poll_timer: None,
        };

        if starts_hidden {
            this.visibility.set_main_visible(None, host, false);
        } else {
            let opts = MainWebViewOpts {
                focused: true,
                offscreen_restore: false,
            };
            let created = this.ensure_webview_with_opts(web_context, host, proxy, opts);
            #[cfg(target_os = "linux")]
            {
                let gtk_win = this.window.gtk_window();
                if let Some(vbox) = this.window.default_vbox() {
                    vbox.show();
                }
                gtk_win.show_all();
                gtk_win.present();
            }
            match created {
                Ok(()) => {
                    this.apply_initial_zoom(host);
                    this.load_error.arm_watchdog(proxy, runtime);
                    this.visibility
                        .set_main_visible(this.webview.as_ref(), host, true);
                }
                Err(error) => {
                    #[cfg(windows)]
                    return Err(error);
                    #[cfg(not(windows))]
                    {
                        tracing::error!(%error, "[MainWindow] initial webview build failed");
                        this.show_load_error(
                            host,
                            proxy,
                            runtime,
                            LoadErrorKind::CreateFailed { detail: error },
                        );
                    }
                }
            }
        }
        this.report(host);
        this.sync_intercept_flag();
        Ok(this)
    }

    pub fn id(&self) -> WindowId {
        self.window.id()
    }

    pub fn raw_parent(&self) -> Option<RawParent> {
        RawParent::from_window(&self.window)
    }

    pub(crate) fn keep_webview(&self) -> bool {
        self.desktop.read(|settings| settings.keep_webview)
    }

    pub fn hide_to_tray(&mut self, host: &Host) {
        self.bounds.record(&self.window);
        self.bounds.save();
        self.hidden_to_tray = true;
        self.stop_occlusion_poll();
        self.cancel_all_minimize_timers();
        self.minimize.on_hide_to_tray();
        self.load_error.dismiss(&self.window, &mut self.snapshot);
        snapshot::drop_pending_snapshot();
        self.window.set_visible(false);
        if !self.keep_webview() {
            self.webview = None;
        }
        self.paint.clear();
        host.hotkeys().set_suspended(false);
        self.visibility
            .set_main_visible(self.webview.as_ref(), host, false);
        self.report(host);
        self.sync_intercept_flag();
        tracing::info!("[MainWindow] hidden to tray");
    }

    pub fn drop_webview(&mut self) {
        self.stop_occlusion_poll();
        self.cancel_all_minimize_timers();
        self.load_error.dismiss(&self.window, &mut self.snapshot);
        snapshot::drop_pending_snapshot();
        self.webview = None;
    }

    pub fn on_page_loaded(&mut self) {
        self.load_error.mark_page_loaded();
        self.paint.on_page_loaded();
    }

    pub fn on_load_watchdog(
        &mut self,
        seq: u64,
        host: &Host,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        if !self.load_error.matches_watchdog(seq) {
            return;
        }
        if self.hidden_to_tray
            || !self.window.is_visible()
            || self.window.is_minimized()
            || self.minimize.is_snapshot_displayed()
            || self.minimize.is_unloaded()
            || self.webview.is_none()
        {
            self.load_error.disarm_watchdog();
            return;
        }
        let kind = if self.load_error.page_loaded() {
            tracing::warn!("[MainWindow] first paint timed out, showing native load error screen");
            LoadErrorKind::PaintTimedOut
        } else {
            tracing::warn!(
                "[MainWindow] initial page load timed out, showing native load error screen"
            );
            LoadErrorKind::NetworkBlocked { detail: None }
        };
        self.show_load_error(host, proxy, runtime, kind);
    }

    #[cfg(target_os = "linux")]
    pub fn on_linux_load_failed(
        &mut self,
        detail: String,
        host: &Host,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        if self.hidden_to_tray
            || self.minimize.is_snapshot_displayed()
            || self.load_error.is_active()
        {
            return;
        }
        self.show_load_error(
            host,
            proxy,
            runtime,
            LoadErrorKind::NetworkBlocked {
                detail: Some(detail),
            },
        );
    }

    #[cfg(target_os = "linux")]
    pub fn on_linux_process_terminated(
        &mut self,
        detail: String,
        host: &Host,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        if self.hidden_to_tray
            || self.minimize.is_snapshot_displayed()
            || self.load_error.is_active()
        {
            return;
        }
        self.show_load_error(
            host,
            proxy,
            runtime,
            LoadErrorKind::ProcessCrashed {
                detail: Some(detail),
            },
        );
    }

    pub fn on_load_diagnosis(&mut self, seq: u64, diagnosis: LoadDiagnosis, host: &Host) {
        self.load_error.apply_diagnosis(
            &self.window,
            &mut self.snapshot,
            host,
            &self.bg_hex,
            seq,
            diagnosis,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn on_load_error_input(
        &mut self,
        input: OverlayInput,
        web_context: &mut WebContext,
        host: &Arc<Host>,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
        control_flow: &mut ControlFlow,
    ) {
        let action = self.load_error.handle_input(
            &self.window,
            &mut self.snapshot,
            host,
            &self.bg_hex,
            input,
        );
        match action {
            LoadErrorAction::None => {}
            LoadErrorAction::DragWindow => {
                let _ = self.window.drag_window();
            }
            LoadErrorAction::Retry => {
                self.retry_load(web_context, host, proxy, runtime);
            }
            LoadErrorAction::EnableSafeRenderAndRestart => {
                if let Err(error) = host.boot().set_software_rendering(true) {
                    tracing::warn!(?error, "[MainWindow] failed to enable safe render mode");
                } else {
                    host.boot().request_restart();
                }
            }
            LoadErrorAction::OpenLogs => {
                if let Err(error) = host.opener().open_dir(self.load_error.log_dir()) {
                    tracing::warn!(%error, "[MainWindow] failed to open logs directory");
                }
            }
            LoadErrorAction::Close => {
                self.handle_close_request(host, control_flow);
            }
        }
    }

    pub(crate) fn show_load_error(
        &mut self,
        host: &Host,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
        kind: LoadErrorKind,
    ) {
        self.stop_occlusion_poll();
        self.cancel_all_minimize_timers();
        self.minimize.on_hide_to_tray();
        snapshot::drop_pending_snapshot();
        self.webview = None;
        self.paint.clear();
        self.visibility.set_main_visible(None, host, false);
        self.load_error.show(
            &self.window,
            &mut self.snapshot,
            host,
            proxy,
            runtime,
            kind,
            &self.bg_hex,
        );
        self.report(host);
        self.sync_intercept_flag();
    }

    fn retry_load(
        &mut self,
        web_context: &mut WebContext,
        host: &Arc<Host>,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        self.load_error.dismiss(&self.window, &mut self.snapshot);
        self.paint.begin();
        let opts = MainWebViewOpts {
            focused: true,
            offscreen_restore: false,
        };
        match self.ensure_webview_with_opts(web_context, host, proxy, opts) {
            Ok(()) => {
                self.apply_initial_zoom(host);
                self.load_error.arm_watchdog(proxy, runtime);
                self.visibility
                    .set_main_visible(self.webview.as_ref(), host, true);
                if let Some(view) = &self.webview {
                    let _ = view.focus();
                }
            }
            Err(error) => {
                tracing::error!(%error, "[MainWindow] retry webview build failed");
                self.show_load_error(
                    host,
                    proxy,
                    runtime,
                    LoadErrorKind::CreateFailed { detail: error },
                );
                return;
            }
        }
        self.report(host);
        self.sync_intercept_flag();
    }

    pub fn apply_zoom(&self, host: &Host) {
        let Some(view) = &self.webview else {
            return;
        };
        let zoom = self.desired_zoom(host);
        let _ = view.zoom(zoom);
    }

    pub(crate) fn apply_initial_zoom(&self, host: &Host) {
        let zoom = self.desired_zoom(host);
        if (zoom - 1.0).abs() > 1e-6
            && let Some(view) = &self.webview
        {
            let _ = view.zoom(zoom);
        }
    }

    fn desired_zoom(&self, host: &Host) -> f64 {
        let ui_scale = host.app().state::<DesktopSettingsHandle>().get().ui_scale;
        let scale = self.window.scale_factor();
        let dpr = host.boot().main_dpr().unwrap_or(scale);
        scd_boot::zoom::main_zoom(ui_scale, scale, dpr)
    }

    pub fn apply_background(&mut self, hex: &str) {
        if self.bg_hex == hex {
            return;
        }
        self.bg_hex = hex.to_owned();
        let rgba = parse_rgba(hex);
        self.window.set_background_color(Some(rgba));
        self.snapshot.set_background(&self.window, rgba);
        if let Some(view) = &self.webview {
            let _ = view.set_background_color(rgba);
        }
    }

    pub fn set_title(&self, title: &str) {
        self.window.set_title(title);
    }

    #[cfg(target_os = "linux")]
    pub fn set_icon(&self, icon: IconRgba) {
        if let Some(native) = icons::from_rgba(icon) {
            self.window.set_window_icon(Some(native));
        }
    }

    pub fn report(&self, host: &Host) {
        let shown = self.window.is_visible()
            && !self.window.is_minimized()
            && !self.visibility.is_minimized()
            && self.webview.is_some();
        host.set_window(WindowState {
            visible: shown,
            focused: self.window.is_focused(),
            fullscreen: self.window.fullscreen().is_some(),
        });
        host.set_surface(MAIN_LABEL, shown);
    }

    pub fn on_blur_settle(&self, seq: u64, host: &Host) {
        if self.is_snapshot_capture_pending() {
            return;
        }
        if self
            .visibility
            .on_blur_settle(seq, &self.window, self.webview.as_ref(), host)
        {
            self.report(host);
        }
    }

    pub fn save_bounds(&self) {
        self.bounds.save();
    }

    pub(crate) fn ensure_webview_with_opts(
        &mut self,
        web_context: &mut WebContext,
        host: &Arc<Host>,
        proxy: &EventLoopProxy<UserEvent>,
        opts: MainWebViewOpts,
    ) -> Result<(), String> {
        if self.webview.is_some() {
            return Ok(());
        }
        let (raw_url, auth_token) = host.issue_main_boot();
        let mut url: Url = raw_url
            .parse()
            .map_err(|e: url::ParseError| e.to_string())?;
        url.set_query(Some("surface=main"));
        let view = webview::build_main_webview(
            &self.window,
            &self.snapshot,
            web_context,
            url.as_str(),
            &auth_token,
            &self.bg_hex,
            opts,
            host,
            proxy,
        )
        .map_err(|e| e.to_string())?;
        self.webview = Some(view);
        self.minimize.on_webview_created_fresh();
        Ok(())
    }
}

fn initial_window_visible(starts_hidden: bool, is_linux: bool) -> bool {
    !starts_hidden && !is_linux
}

#[cfg(windows)]
fn attach_windows_integrations(window: &Window, host: &Arc<Host>) {
    let hwnd = window.hwnd();
    if hwnd != 0 {
        host.attach_taskbar(hwnd);
        host.attach_window_icon(hwnd);
        host.attach_badge(hwnd);
        host.attach_media_keys(hwnd);
        crate::taskbar_windows::attach(hwnd, host);
    }
}

#[cfg(test)]
mod tests {
    use super::initial_window_visible;

    #[test]
    fn linux_creates_main_window_hidden_before_showing_so_csd_titlebar_applies_pre_realize() {
        assert!(!initial_window_visible(false, true));
        assert!(!initial_window_visible(true, true));
    }

    #[test]
    fn non_linux_platforms_preserve_starts_hidden_builder_visibility() {
        assert!(initial_window_visible(false, false));
        assert!(!initial_window_visible(true, false));
    }
}
