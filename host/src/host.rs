use std::fmt;
use std::io;
use std::sync::Arc;

use sc_app::{App, Config, Ports, Window, WindowState};
use sc_app_icon::AppIcon;
use sc_diag_app::DiagHandle;
use sc_net::{HealthHandle, NetError};
use scd_app_icon::SystemDriver;
use scd_badge::BadgeHandle;
use scd_call::CallHandle;
use scd_chat::DockHandle;
use scd_dialogs::NativePicker;
use scd_discord::DiscordHandle;
use scd_hotkeys::HotkeysHandle;
use scd_http::{Server, Ui};
use scd_instance::{InstanceError, InstanceHandle};
use scd_keychain::KeychainHandle;
use scd_media_keys::MediaKeysHandle;
use scd_notify::NotifyHandle;
use scd_obs::ObsHandle;
use scd_opener::{NavigationPolicy, OpenerHandle, SystemOpener};
use scd_themes::ThemesHandle;
use scd_tray::{CloseDecision, TrayHandle, TrayShellEvent};
use scd_updater::UpdaterHandle;
use scd_voice_agent::VoiceHandle;
use scd_wallpaper::WallpaperHandle;
use tokio::runtime::Handle;
use tokio::sync::{broadcast, watch};
use tokio::task::AbortHandle;

use crate::modules;
use crate::outputs;
use crate::setup::Setup;

pub struct Host {
    app: App,
    server: Server,
    dev_ui: Option<String>,
    health: Option<HealthHandle>,
    diag: DiagHandle,
    app_icon: AppIcon,
    window_icon: Option<Arc<SystemDriver>>,
    badge: BadgeHandle,
    call: CallHandle,
    discord: DiscordHandle,
    instance: InstanceHandle,
    dock: DockHandle,
    title: watch::Receiver<String>,
    hotkeys: HotkeysHandle,
    media_keys: MediaKeysHandle,
    notify: NotifyHandle,
    obs: ObsHandle,
    themes: ThemesHandle,
    tray: TrayHandle,
    tz: AbortHandle,
    updater: UpdaterHandle,
    voice: VoiceHandle,
    wallpaper: WallpaperHandle,
}

#[derive(Debug)]
pub enum StartError {
    NoDataDir,
    Store(sc_store::Error),
    Net(NetError),
    Diag(String),
    Instance(InstanceError),
    Server(io::Error),
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDataDir => f.write_str("this os has no user data directory"),
            Self::Store(error) => write!(f, "app state did not open: {error}"),
            Self::Net(error) => write!(f, "network client did not start: {error}"),
            Self::Diag(error) => write!(f, "diagnostics did not start: {error}"),
            Self::Instance(error) => write!(f, "single instance failed: {error}"),
            Self::Server(error) => write!(f, "local server did not start: {error}"),
        }
    }
}

impl std::error::Error for StartError {}

impl From<sc_store::Error> for StartError {
    fn from(error: sc_store::Error) -> Self {
        Self::Store(error)
    }
}

impl From<NetError> for StartError {
    fn from(error: NetError) -> Self {
        Self::Net(error)
    }
}

impl From<InstanceError> for StartError {
    fn from(error: InstanceError) -> Self {
        Self::Instance(error)
    }
}

impl Host {
    pub async fn start(
        mut setup: Setup,
        window: Arc<dyn Window>,
        dev_ui: Option<&str>,
    ) -> Result<Self, StartError> {
        let config = Config {
            version: env!("CARGO_PKG_VERSION").to_owned(),
            data_dir: setup.data_dir.clone(),
            cache_dir: setup.cache_dir.clone(),
        };
        let opener = Arc::new(SystemOpener::new(std::mem::take(&mut setup.opener)));
        let picker = NativePicker::new(std::mem::take(&mut setup.dialogs));
        let ports = Ports {
            window,
            opener: opener.clone(),
            picker: Arc::new(picker),
        };
        let mut builder = App::builder(config, Handle::current(), ports);
        let handles = modules::register(&mut builder, setup, opener)?;
        let app = builder.build();
        scd_voice_agent::bind(&app);
        outputs::refresh_on_focus(&app);
        let ui = match dev_ui {
            Some(url) => Ui::dev(url),
            None => Ok(Ui::Embedded),
        }
        .map_err(StartError::Server)?;
        let server = Server::start(app.clone(), ui)
            .await
            .map_err(StartError::Server)?;
        Ok(Self {
            app,
            server,
            dev_ui: dev_ui.map(str::to_owned),
            health: handles.health,
            diag: handles.diag,
            app_icon: handles.app_icon,
            window_icon: handles.window_icon,
            badge: handles.badge,
            call: handles.call,
            discord: handles.discord,
            instance: handles.instance,
            dock: handles.dock,
            title: handles.title,
            hotkeys: handles.hotkeys,
            media_keys: handles.media_keys,
            notify: handles.notify,
            obs: handles.obs,
            themes: handles.themes,
            tray: handles.tray,
            tz: handles.tz,
            updater: handles.updater,
            voice: handles.voice,
            wallpaper: handles.wallpaper,
        })
    }

    pub fn app(&self) -> &App {
        &self.app
    }

    pub fn issue_url(&self) -> String {
        self.server.issue_url()
    }

    pub fn set_window(&self, state: WindowState) {
        let window = self.app.window();
        if window.get() != state {
            window.set(state);
        }
    }

    pub fn opener(&self) -> OpenerHandle {
        self.app.state::<OpenerHandle>().clone()
    }

    pub fn keychain(&self) -> KeychainHandle {
        self.app.state::<KeychainHandle>().clone()
    }

    pub fn navigation_policy(&self) -> NavigationPolicy {
        NavigationPolicy::loopback(self.server.port(), self.dev_ui.as_deref())
    }

    pub fn starts_hidden(&self) -> bool {
        self.app
            .state::<scd_autostart::AutostartHandle>()
            .starts_hidden()
            && !self.instance.launched_by_link()
    }

    pub fn focus_requests(&self) -> broadcast::Receiver<()> {
        self.instance.focus_requests()
    }

    pub fn window_title(&self) -> watch::Receiver<String> {
        self.title.clone()
    }

    pub fn dock(&self) -> &DockHandle {
        &self.dock
    }

    pub fn open_urls<S: AsRef<str>>(&self, urls: &[S]) {
        self.instance.open_urls(urls);
    }

    pub fn hotkeys(&self) -> &HotkeysHandle {
        &self.hotkeys
    }

    pub fn media_keys(&self) -> &MediaKeysHandle {
        &self.media_keys
    }

    pub fn tray(&self) -> &TrayHandle {
        &self.tray
    }

    pub fn updater(&self) -> &UpdaterHandle {
        &self.updater
    }

    pub fn diag(&self) -> &DiagHandle {
        &self.diag
    }

    pub fn wallpaper(&self) -> &WallpaperHandle {
        &self.wallpaper
    }

    pub fn app_icon(&self) -> &AppIcon {
        &self.app_icon
    }

    pub fn badge(&self) -> &BadgeHandle {
        &self.badge
    }

    pub fn call(&self) -> &CallHandle {
        &self.call
    }

    pub fn discord(&self) -> &DiscordHandle {
        &self.discord
    }

    pub fn notify(&self) -> &NotifyHandle {
        &self.notify
    }

    pub fn obs(&self) -> &ObsHandle {
        &self.obs
    }

    pub fn themes(&self) -> &ThemesHandle {
        &self.themes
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
}

impl Drop for Host {
    fn drop(&mut self) {
        self.tz.abort();
        self.call.shutdown();
        self.diag.shutdown();
        self.updater.shutdown();
        self.voice.shutdown();
        self.wallpaper.shutdown();
        self.themes.shutdown();
        self.discord.shutdown();
        self.obs.shutdown();
        self.media_keys.shutdown();
        self.badge.shutdown();
        self.notify.shutdown();
        self.tray.shutdown();
        self.hotkeys.shutdown();
        self.instance.shutdown();
        if let Some(health) = &self.health {
            health.stop();
        }
    }
}
