use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::{fs, io};

use sc_app::{App, Config, Ports, Window};
use sc_app_icon::AppIcon;
use sc_diag_app::DiagHandle;
use sc_net::HealthHandle;
use sc_news::NewsHandle;
use scd_app_icon::SystemDriver;
use scd_badge::BadgeHandle;
use scd_boot::BootHandle;
use scd_call::CallHandle;
use scd_chat::DockHandle;
use scd_dialogs::NativePicker;
use scd_discord::DiscordHandle;
use scd_hotkeys::HotkeysHandle;
use scd_http::{Server, StreamsMsg, Ui, WsControl};
use scd_instance::InstanceHandle;
use scd_keychain::KeychainHandle;
use scd_media_keys::MediaKeysHandle;
use scd_notify::NotifyHandle;
use scd_obs::ObsHandle;
use scd_opener::{OpenerHandle, SystemOpener};
use scd_storage::{StorageHandle, StorageLocation};
use scd_themes::ThemesHandle;
use scd_tray::TrayHandle;
use scd_updater::UpdaterHandle;
use scd_voice_agent::VoiceHandle;
use scd_wallpaper::WallpaperHandle;
use tokio::runtime::Handle;
use tokio::sync::watch;
use tokio::task::AbortHandle;
use ts_rs::TS;

use crate::error::StartError;
use crate::modules;
use crate::outputs;
use crate::setup::Setup;

pub struct Host {
    pub(crate) app: App,
    pub(crate) server: Server,
    pub(crate) dev_ui: Option<String>,
    health: Option<HealthHandle>,
    diag: DiagHandle,
    app_icon: AppIcon,
    pub(crate) window_icon: Option<Arc<SystemDriver>>,
    pub(crate) badge: BadgeHandle,
    pub(crate) boot: BootHandle,
    call: CallHandle,
    discord: DiscordHandle,
    pub(crate) instance: InstanceHandle,
    dock: DockHandle,
    pub(crate) title: watch::Receiver<String>,
    hotkeys: HotkeysHandle,
    pub(crate) media_keys: MediaKeysHandle,
    notify: NotifyHandle,
    obs: ObsHandle,
    pub(crate) themes: ThemesHandle,
    pub(crate) tray: TrayHandle,
    tasks: Vec<AbortHandle>,
    pub(crate) started_hidden: Arc<AtomicBool>,
    updater: UpdaterHandle,
    pub(crate) voice: VoiceHandle,
    wallpaper: WallpaperHandle,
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
        let storage = Arc::new(StorageLocation::init(&setup.cache_dir, &setup.data_dir));
        let active_root = storage.active_root().to_path_buf();
        if !setup.opener.roots.contains(&active_root) {
            setup.opener.roots.push(active_root);
        }
        let opener = Arc::new(SystemOpener::new(std::mem::take(&mut setup.opener)));
        let picker = NativePicker::new(std::mem::take(&mut setup.dialogs));
        let ports = Ports {
            window,
            opener: opener.clone(),
            picker: Arc::new(picker),
        };
        let mut builder = App::builder(config, Handle::current(), ports);
        let mut handles = modules::register(&mut builder, setup, opener, storage)?;
        handles.tasks.push(crate::ui_shell::register(&mut builder));
        handles.tasks.push(crate::ui_player::register(&mut builder));
        let home_slices = crate::ui_home::register(&mut builder);
        let library_slices = crate::ui_library::register(&mut builder);
        let search_slices = crate::ui_search::register(&mut builder);
        let playlist_slices = crate::ui_playlist::register(&mut builder);
        let album_slices = crate::ui_album::register(&mut builder);
        let track_slices = crate::ui_track::register(&mut builder);
        let settings_slices = crate::ui_settings::register(&mut builder);
        let artist_slices = crate::ui_artist::register(&mut builder);
        let user_slices = crate::ui_user::register(&mut builder);
        let discover_slices = crate::ui_discover::register(&mut builder);
        let moments_slice = crate::ui_moments::register(&mut builder);
        let recap_slice = crate::ui_recap::register(&mut builder);
        let offline_slices = crate::ui_offline::register(&mut builder);
        crate::ui_netcheck::register(&mut builder);
        let import_slices = crate::ui_import::register(&mut builder);
        let star_slice = crate::ui_star::register(&mut builder);
        crate::ui_picker::register(&mut builder);
        let app = builder.build();
        handles.tasks.extend([
            crate::ui_home::bind(&app, home_slices),
            crate::ui_library::bind(&app, library_slices),
            crate::ui_search::bind(&app, search_slices),
            crate::ui_playlist::bind(&app, playlist_slices),
            crate::ui_album::bind(&app, album_slices),
            crate::ui_track::bind(&app, track_slices),
            crate::ui_settings::bind(&app, settings_slices),
            crate::ui_artist::bind(&app, artist_slices),
            crate::ui_user::bind(&app, user_slices),
            crate::ui_discover::bind(&app, discover_slices),
            crate::ui_moments::bind(&app, moments_slice),
            crate::ui_recap::bind(&app, recap_slice),
            crate::ui_offline::bind(&app, offline_slices),
            crate::ui_netcheck::bind(&app),
            crate::ui_import::bind(&app, import_slices),
            crate::ui_star::bind(&app, star_slice),
            crate::ui_picker::bind(&app),
        ]);
        scd_voice_agent::bind(&app);
        crate::news::bind(&app);
        handles.tasks.push(outputs::refresh_on_focus(&app));
        let ui = match dev_ui {
            Some(url) => Ui::dev(url),
            None => Ok(Ui::Embedded),
        }
        .map_err(StartError::Server)?;
        let server = Server::start(app.clone(), ui)
            .await
            .map_err(StartError::Server)?;
        let host = Self {
            app,
            server,
            dev_ui: dev_ui.map(str::to_owned),
            health: handles.health,
            diag: handles.diag,
            app_icon: handles.app_icon,
            window_icon: handles.window_icon,
            badge: handles.badge,
            boot: handles.boot,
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
            tasks: handles.tasks,
            started_hidden: handles.started_hidden,
            updater: handles.updater,
            voice: handles.voice,
            wallpaper: handles.wallpaper,
        };
        if host.starts_hidden() {
            host.started_hidden.store(true, Ordering::Relaxed);
            host.app.set_surface("main", false);
        }
        Ok(host)
    }

    pub fn app(&self) -> &App {
        &self.app
    }

    pub fn typescript(&self) -> String {
        let base = self.app.typescript();
        let Some((head, tail)) = base.split_once("\n\nexport type Methods = {\n") else {
            return base;
        };
        let cfg = ts_rs::Config::new().with_large_int("number");
        let mut decls: Vec<String> = head.lines().map(str::to_owned).collect();
        decls.push(format!("export {}", WsControl::decl(&cfg)));
        decls.push(format!("export {}", StreamsMsg::decl(&cfg)));
        decls.sort();
        format!("{}\n\nexport type Methods = {{\n{tail}", decls.join("\n"))
    }

    pub fn write_typescript(&self, dir: &Path) -> io::Result<PathBuf> {
        fs::create_dir_all(dir)?;
        let path = dir.join("rpc.ts");
        fs::write(&path, self.typescript())?;
        Ok(path)
    }

    pub fn issue_url(&self) -> String {
        self.server.issue_url()
    }

    pub fn opener(&self) -> OpenerHandle {
        self.app.state::<OpenerHandle>().clone()
    }

    pub fn storage(&self) -> StorageHandle {
        self.app.state::<StorageHandle>().clone()
    }

    pub fn keychain(&self) -> KeychainHandle {
        self.app.state::<KeychainHandle>().clone()
    }

    pub fn dock(&self) -> &DockHandle {
        &self.dock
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

    pub fn news(&self) -> NewsHandle {
        self.app().state::<NewsHandle>().clone()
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
}

impl Drop for Host {
    fn drop(&mut self) {
        for task in &self.tasks {
            task.abort();
        }
        self.call.shutdown();
        self.diag.shutdown();
        self.updater.shutdown();
        self.voice.shutdown();
        self.wallpaper.shutdown();
        self.themes.shutdown();
        self.app().state::<NewsHandle>().shutdown();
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
