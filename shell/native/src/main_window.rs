use std::path::Path;
use std::sync::Arc;

use sc_app::WindowState;
#[cfg(target_os = "linux")]
use sc_app_icon::IconRgba;
use scd_dialogs::RawParent;
use scd_host::Host;
use scd_settings::DesktopSettingsHandle;
use tao::dpi::LogicalSize;
use tao::event_loop::{EventLoopProxy, EventLoopWindowTarget};
use tao::window::{Window, WindowBuilder, WindowId};
use tokio::task::AbortHandle;
use url::Url;
use wry::{WebContext, WebView};

#[cfg(windows)]
use tao::platform::windows::WindowExtWindows;

use crate::config::{
    APP_TITLE, MAIN_DEFAULT_HEIGHT, MAIN_DEFAULT_WIDTH, MAIN_LABEL, MAIN_MIN_HEIGHT,
    MAIN_MIN_WIDTH, parse_rgba,
};
use crate::minimize::MinimizeMachine;
use crate::paint_timer::PaintTimer;
use crate::snapshot::{self, PlatformSnapshotLayer};
use crate::visibility::VisibilityState;
use crate::webview::MainWebViewOpts;
use crate::window_bounds::BoundsTracker;
use crate::{UserEvent, icons, webview};

pub struct MainWindowHost {
    pub window: Window,
    pub(crate) webview: Option<WebView>,
    pub(crate) visibility: VisibilityState,
    pub(crate) bg_hex: String,
    pub(crate) bounds: BoundsTracker,
    pub(crate) paint: PaintTimer,
    pub(crate) minimize: MinimizeMachine,
    pub(crate) snapshot: PlatformSnapshotLayer,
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
        data_dir: &Path,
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
            .with_visible(!starts_hidden);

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
            window,
            webview: None,
            visibility: VisibilityState::new(),
            bg_hex,
            bounds,
            paint: PaintTimer::new(!starts_hidden),
            minimize: MinimizeMachine::new(),
            snapshot,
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
            this.ensure_webview_with_opts(web_context, host, proxy, opts)?;
            this.apply_initial_zoom(host);
            this.visibility
                .set_main_visible(this.webview.as_ref(), host, true);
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

    pub fn hide_to_tray(&mut self, host: &Host) {
        self.bounds.record(&self.window);
        self.bounds.save();
        self.hidden_to_tray = true;
        self.stop_occlusion_poll();
        self.cancel_all_minimize_timers();
        self.minimize.on_hide_to_tray();
        snapshot::drop_pending_snapshot();
        self.snapshot.clear_and_hide(&self.window);
        self.window.set_visible(false);
        self.webview = None;
        self.paint.clear();
        host.hotkeys().set_suspended(false);
        self.visibility.set_main_visible(None, host, false);
        self.report(host);
        self.sync_intercept_flag();
        tracing::info!("[MainWindow] hidden to tray and webview dropped");
    }

    pub fn drop_webview(&mut self) {
        self.stop_occlusion_poll();
        self.cancel_all_minimize_timers();
        snapshot::drop_pending_snapshot();
        self.snapshot.clear_and_hide(&self.window);
        self.webview = None;
    }

    pub fn on_page_loaded(&self) {
        self.paint.on_page_loaded();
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

#[cfg(windows)]
fn attach_windows_integrations(window: &Window, host: &Host) {
    let hwnd = window.hwnd();
    if hwnd != 0 {
        host.attach_taskbar(hwnd);
        host.attach_window_icon(hwnd);
        host.attach_badge(hwnd);
        host.attach_media_keys(hwnd);
    }
}
