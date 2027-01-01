use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use sc_diag_app::LogSink;
use sc_news::NewsConfig;
use scd_app_icon::AppIconConfig;
use scd_badge::BadgeConfig;
use scd_boot::BootState;
use scd_call::CallConfig;
use scd_dialogs::DialogsConfig;
use scd_discord::DiscordConfig;
use scd_hotkeys::HotkeysConfig;
use scd_instance::{Acquire, InstanceConfig, InstanceError, InstanceLock};
use scd_keychain::KeychainConfig;
use scd_media_keys::MediaKeysConfig;
use scd_notify::NotifyConfig;
use scd_obs::ObsConfig;
use scd_opener::OpenerConfig;
use scd_themes::ThemesConfig;
use scd_tray::TrayConfig;
use scd_updater::UpdaterConfig;
use scd_voice_agent::VoiceSetup;
use scd_wallpaper::WallpaperConfig;

use crate::capabilities::Capabilities;
use crate::chat::ChatSetup;
use crate::error::StartError;
use crate::mobile_sync::MobileSyncSetup;
use crate::pay::PaySetup;

const IDENTIFIER: &str = "com.soundcloud.desktop";
const CACHE_DIR: &str = "cache";
const LOGS_DIR: &str = "logs";
const DOWNLOADS_DIR: &str = "downloads";
const CHAT_MEDIA_DIR: &str = "media";
const CHAT_UPLOADS_DIR: &str = "uploads";

#[derive(Clone, Default)]
pub struct DiagSetup {
    pub downloads_dir: Option<PathBuf>,
    pub install: String,
    pub log_sink: Option<LogSink>,
}

pub struct Setup {
    pub version: String,
    pub capabilities: Capabilities,
    pub data_dir: PathBuf,
    pub local_data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub log_dir: PathBuf,
    pub boot: BootState,
    pub diag: DiagSetup,
    pub app_icon: AppIconConfig,
    pub autostart: scd_autostart::AutostartConfig,
    pub badge: BadgeConfig,
    pub call: CallConfig,
    pub dialogs: DialogsConfig,
    pub discord: DiscordConfig,
    pub hotkeys: HotkeysConfig,
    pub instance: InstanceConfig,
    pub keychain: KeychainConfig,
    pub chat: ChatSetup,
    pub media_keys: MediaKeysConfig,
    pub news: NewsConfig,
    pub notify: NotifyConfig,
    pub obs: ObsConfig,
    pub opener: OpenerConfig,
    pub pay: PaySetup,
    pub mobile_sync: MobileSyncSetup,
    pub themes: ThemesConfig,
    pub tray: TrayConfig,
    pub updater: UpdaterConfig,
    pub wallpaper: WallpaperConfig,
    pub voice: VoiceSetup,
    pub api: sc_api::Endpoints,
    pub scrobble: sc_scrobble::Endpoints,
    pub bases: sc_cache::Bases,
    pub images_upstream: String,
    pub health: bool,
    pub ffmpeg: bool,
    pub silent: bool,
    pub locale: Option<String>,
    pub video_source: sc_video::SourceRule,
    pub library_timing: sc_library::Timing,
    pub lock: Option<InstanceLock>,
}

impl Setup {
    pub fn app_identifier() -> &'static str {
        IDENTIFIER
    }

    pub fn installed() -> Result<Self, StartError> {
        let data_dir = dirs::data_dir().ok_or(StartError::NoDataDir)?;
        let local_root = dirs::data_local_dir().ok_or(StartError::NoDataDir)?;
        let cache_dir = dirs::cache_dir().ok_or(StartError::NoDataDir)?;
        let log_dir = installed_log_dir()?;
        let app_data = data_dir.join(IDENTIFIER);
        let local_data_dir = local_root.join(IDENTIFIER);
        let chat = ChatSetup {
            wake: true,
            public_watch: true,
            ..ChatSetup::new(scd_chat::home(&app_data, local_data(IDENTIFIER).as_deref()))
        };
        let keychain = KeychainConfig::system(
            IDENTIFIER,
            chat.dir.clone(),
            sc_chat_runtime::database_path(&chat.dir),
        )
        .with_reset_dirs(chat_reset_dirs(&chat.dir));
        Ok(Self {
            diag: DiagSetup {
                downloads_dir: dirs::download_dir(),
                install: scd_diag::install_label(scd_updater::InstallKind::detect()).to_owned(),
                log_sink: None,
            },
            app_icon: AppIconConfig::system(),
            autostart: scd_autostart::AutostartConfig::system(),
            badge: BadgeConfig::system(),
            call: CallConfig::system(),
            dialogs: DialogsConfig::default(),
            discord: DiscordConfig::system(),
            hotkeys: HotkeysConfig::system(),
            instance: InstanceConfig::system(),
            keychain,
            chat,
            media_keys: MediaKeysConfig::system(),
            news: NewsConfig::default(),
            notify: NotifyConfig::system(),
            obs: ObsConfig::system(),
            pay: PaySetup {
                keys: option_env!("BOOSTY_BUNDLE_KEYS")
                    .unwrap_or_default()
                    .to_owned(),
                ..PaySetup::default()
            },
            mobile_sync: MobileSyncSetup {
                keys: mobile_sync_bundle_keys(),
                ..MobileSyncSetup::default()
            },
            themes: ThemesConfig::system(),
            tray: TrayConfig::system().with_data_dir(app_data.clone()),
            updater: UpdaterConfig::system(option_env!("TAURI_UPDATER_PUBKEY")),
            wallpaper: WallpaperConfig::system(),
            voice: VoiceSetup::system(),
            health: true,
            ffmpeg: true,
            locale: sys_locale::get_locale(),
            ..Self::with_dirs(
                app_data,
                local_data_dir,
                cache_dir.join(IDENTIFIER),
                log_dir,
            )
        })
    }

    pub fn in_dir(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        let autostart = scd_autostart::AutostartConfig::in_dir(root.join("autostart"));
        let instance = InstanceConfig::in_dir(root.join("scheme"));
        Self {
            diag: DiagSetup {
                downloads_dir: Some(root.join(DOWNLOADS_DIR)),
                install: scd_diag::install_label(scd_updater::InstallKind::Source).to_owned(),
                log_sink: None,
            },
            autostart,
            instance,
            pay: PaySetup {
                keys: option_env!("BOOSTY_BUNDLE_KEYS")
                    .unwrap_or_default()
                    .to_owned(),
                ..PaySetup::default()
            },
            mobile_sync: MobileSyncSetup {
                keys: mobile_sync_bundle_keys(),
                ..MobileSyncSetup::default()
            },
            ..Self::with_dirs(
                root.clone(),
                root.clone(),
                root.join(CACHE_DIR),
                root.join(LOGS_DIR),
            )
        }
    }

    pub fn android(
        data_dir: impl Into<PathBuf>,
        cache_dir: impl Into<PathBuf>,
        log_dir: impl Into<PathBuf>,
    ) -> Self {
        let data_dir = data_dir.into();
        let mut setup =
            Self::with_dirs(data_dir.clone(), data_dir, cache_dir.into(), log_dir.into());
        setup.capabilities = Capabilities::android();
        setup.autostart = scd_autostart::AutostartConfig::denied();
        setup.diag = DiagSetup {
            downloads_dir: None,
            install: "Android".to_owned(),
            log_sink: None,
        };
        setup.instance.single_instance = false;
        setup.instance.register_on_start = false;
        setup.mobile_sync = MobileSyncSetup::default();
        setup.pay = PaySetup {
            keys: option_env!("BOOSTY_BUNDLE_KEYS")
                .unwrap_or_default()
                .to_owned(),
            ..PaySetup::default()
        };
        setup.ffmpeg = false;
        // Chat keys and desktop secrets live in Android Keystore instead of memory.
        setup.keychain = KeychainConfig::system(
            IDENTIFIER,
            setup.chat.dir.clone(),
            sc_chat_runtime::database_path(&setup.chat.dir),
        )
        .with_reset_dirs(chat_reset_dirs(&setup.chat.dir));
        // Audio runs through cpal AAudio; `shell/android` initializes the JNI context cpal needs.
        setup.silent = false;
        setup
    }

    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.version = version.into();
        self
    }

    pub fn dev_in_dir(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        let mut setup = Self::in_dir(root.clone());
        setup.app_icon = AppIconConfig::system();
        setup.badge = BadgeConfig::system();
        setup.call = CallConfig::system();
        setup.discord = DiscordConfig::system();
        setup.hotkeys = HotkeysConfig::system();
        setup.media_keys = MediaKeysConfig::system();
        setup.news = NewsConfig::default();
        setup.notify = NotifyConfig::system();
        setup.obs = ObsConfig::system();
        setup.themes = ThemesConfig::system();
        setup.tray = TrayConfig::system().with_data_dir(root);
        setup.wallpaper = WallpaperConfig::system();
        setup.voice = VoiceSetup::system();
        setup.health = true;
        setup.ffmpeg = true;
        setup.locale = sys_locale::get_locale();
        setup
    }

    pub fn acquire_instance(&mut self, args: &[String]) -> Result<bool, InstanceError> {
        self.instance.launch_args = args.to_vec();
        match scd_instance::acquire(&self.local_data_dir, args)? {
            Acquire::Primary(lock) => {
                self.lock = Some(lock);
                Ok(true)
            }
            Acquire::Secondary => Ok(false),
        }
    }

    pub fn on_main_thread(
        &mut self,
        dispatch: impl Fn(Box<dyn FnOnce() + Send>) + Send + Sync + 'static,
    ) {
        let shared = Arc::new(dispatch);
        let for_app_icon = Arc::clone(&shared);
        let for_badge = Arc::clone(&shared);
        let for_hotkeys = Arc::clone(&shared);
        let for_media_keys = Arc::clone(&shared);
        let for_notify = Arc::clone(&shared);
        let for_tray = Arc::clone(&shared);
        let for_voice = Arc::clone(&shared);
        self.app_icon.on_main_thread(move |job| for_app_icon(job));
        self.badge.on_main_thread(move |job| for_badge(job));
        self.hotkeys.on_main_thread(move |job| for_hotkeys(job));
        self.media_keys
            .on_main_thread(move |job| for_media_keys(job));
        self.notify.on_main_thread(move |job| for_notify(job));
        self.tray.on_main_thread(move |job| for_tray(job));
        self.voice.on_main_thread(move |job| for_voice(job));
        self.wallpaper.on_main_thread(move |job| shared(job));
    }

    fn with_dirs(
        data_dir: PathBuf,
        local_data_dir: PathBuf,
        cache_dir: PathBuf,
        log_dir: PathBuf,
    ) -> Self {
        let opener = OpenerConfig::new(vec![data_dir.clone(), cache_dir.clone(), log_dir.clone()]);
        let chat = ChatSetup::new(data_dir.join(scd_chat::DIR));
        let keychain =
            KeychainConfig::in_memory(chat.dir.clone(), sc_chat_runtime::database_path(&chat.dir))
                .with_reset_dirs(chat_reset_dirs(&chat.dir));
        let tray = TrayConfig::disabled().with_data_dir(data_dir.clone());
        Self {
            version: env!("CARGO_PKG_VERSION").to_owned(),
            capabilities: Capabilities::desktop(),
            data_dir,
            local_data_dir,
            cache_dir,
            log_dir,
            boot: BootState::default(),
            diag: DiagSetup::default(),
            app_icon: AppIconConfig::disabled(),
            autostart: scd_autostart::AutostartConfig::system(),
            badge: BadgeConfig::disabled(),
            call: CallConfig::disabled(),
            dialogs: DialogsConfig::default(),
            discord: DiscordConfig::disabled(),
            hotkeys: HotkeysConfig::disabled(),
            instance: InstanceConfig::system(),
            keychain,
            chat,
            media_keys: MediaKeysConfig::disabled(),
            news: NewsConfig {
                startup_delay: Duration::from_secs(3600),
                ..NewsConfig::default()
            },
            notify: NotifyConfig::disabled(),
            obs: ObsConfig::disabled(),
            opener,
            pay: PaySetup::default(),
            mobile_sync: MobileSyncSetup::default(),
            themes: ThemesConfig::system().with_background_sync(false),
            tray,
            updater: UpdaterConfig::disabled(),
            wallpaper: WallpaperConfig::disabled(),
            voice: VoiceSetup::disabled(),
            api: sc_api::Endpoints::default(),
            scrobble: sc_scrobble::Endpoints::default(),
            bases: sc_cache::Bases::default(),
            images_upstream: sc_net::image_cache::DEFAULT_UPSTREAM.to_owned(),
            health: false,
            ffmpeg: false,
            silent: false,
            locale: None,
            video_source: sc_video::SourceRule::Storage,
            library_timing: sc_library::Timing::default(),
            lock: None,
        }
    }
}

const DEFAULT_MOBILE_SYNC_BUNDLE_KEYS: &str = "k1:N14IMVSynD3jKbEqgauNbSLOPU3eGcUMB0yfog2CNuc=";

fn mobile_sync_bundle_keys() -> String {
    if let Ok(keys) = std::env::var("MOBILE_SYNC_BUNDLE_KEYS") {
        let trimmed = keys.trim();
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
    }
    if let Some(keys) = option_env!("MOBILE_SYNC_BUNDLE_KEYS") {
        let trimmed = keys.trim();
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
    }
    DEFAULT_MOBILE_SYNC_BUNDLE_KEYS.to_owned()
}

fn chat_reset_dirs(dir: &std::path::Path) -> Vec<PathBuf> {
    vec![dir.join(CHAT_MEDIA_DIR), dir.join(CHAT_UPLOADS_DIR)]
}

fn local_data(identifier: &str) -> Option<PathBuf> {
    if cfg!(windows) {
        dirs::data_local_dir().map(|local| local.join(identifier))
    } else {
        None
    }
}

fn installed_log_dir() -> Result<PathBuf, StartError> {
    #[cfg(target_os = "macos")]
    let dir = dirs::home_dir().map(|home| home.join("Library").join("Logs").join(IDENTIFIER));
    #[cfg(not(target_os = "macos"))]
    let dir = dirs::data_local_dir().map(|data| data.join(IDENTIFIER).join(LOGS_DIR));
    dir.ok_or(StartError::NoDataDir)
}
