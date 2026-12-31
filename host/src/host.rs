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
use scd_lyrics_align::LyricsAlignHandle;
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

use crate::capabilities::Capabilities;
use crate::error::StartError;
use crate::miniplayer::MiniPlayerHandle;
use crate::modules;
use crate::outputs;
use crate::setup::Setup;

pub struct Host {
    pub(crate) app: App,
    pub(crate) server: Server,
    pub(crate) dev_ui: Option<String>,
    capabilities: Capabilities,
    health: Option<HealthHandle>,
    diag: DiagHandle,
    app_icon: AppIcon,
    pub(crate) window_icon: Option<Arc<SystemDriver>>,
    pub(crate) badge: BadgeHandle,
    pub(crate) boot: BootHandle,
    call: Option<CallHandle>,
    discord: Option<DiscordHandle>,
    pub(crate) instance: InstanceHandle,
    dock: DockHandle,
    pub(crate) title: watch::Receiver<String>,
    hotkeys: Option<HotkeysHandle>,
    lyrics_align: LyricsAlignHandle,
    pub(crate) media_keys: MediaKeysHandle,
    miniplayer: Option<MiniPlayerHandle>,
    notify: NotifyHandle,
    obs: Option<ObsHandle>,
    pub(crate) themes: ThemesHandle,
    pub(crate) tray: Option<TrayHandle>,
    pub(crate) autostart: Option<scd_autostart::AutostartHandle>,
    tasks: Vec<AbortHandle>,
    pub(crate) started_hidden: Arc<AtomicBool>,
    updater: Option<UpdaterHandle>,
    pub(crate) voice: Option<VoiceHandle>,
    wallpaper: Option<WallpaperHandle>,
}

impl Host {
    pub async fn start(
        mut setup: Setup,
        window: Arc<dyn Window>,
        dev_ui: Option<&str>,
    ) -> Result<Self, StartError> {
        let config = Config {
            version: setup.version.clone(),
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
        let capabilities = setup.capabilities;
        let mut builder = App::builder(config, Handle::current(), ports);
        let mut handles = modules::register(&mut builder, setup, opener, storage)?;
        let app = crate::ui_register::build_app(builder, &mut handles.tasks);
        if capabilities.voice {
            scd_voice_agent::bind(&app);
        }
        crate::news::bind(&app);
        if let Some(task) = crate::recap::bind(&app, capabilities.payments) {
            handles.tasks.push(task);
        }
        if let Some(mobile_sync) = handles.mobile_sync {
            handles
                .tasks
                .push(crate::mobile_sync::bind(&app, mobile_sync));
        }
        handles.tasks.push(outputs::refresh_on_focus(&app));
        let ui = match dev_ui {
            Some(url) => Ui::dev(url),
            None => Ok(Ui::Embedded),
        }
        .map_err(StartError::Server)?;
        let server = Server::start(app.clone(), ui)
            .await
            .map_err(StartError::Server)?;
        let mut host = Self {
            app,
            server,
            dev_ui: dev_ui.map(str::to_owned),
            capabilities,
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
            lyrics_align: handles.lyrics_align,
            media_keys: handles.media_keys,
            miniplayer: handles.miniplayer,
            notify: handles.notify,
            obs: handles.obs,
            themes: handles.themes,
            tray: handles.tray,
            autostart: handles.autostart,
            tasks: handles.tasks,
            started_hidden: handles.started_hidden,
            updater: handles.updater,
            voice: handles.voice,
            wallpaper: handles.wallpaper,
        };
        if host.starts_hidden() {
            host.started_hidden.store(true, Ordering::Relaxed);
            host.app.set_surface("main", false);
        } else if !host.app.window().get().visible {
            host.app.window().set(sc_app::WindowState {
                visible: true,
                focused: true,
                fullscreen: false,
            });
        }
        host.tasks.push(crate::chat_follow::reassert_on_focus(
            &host.app,
            host.badge.clone(),
        ));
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
        let mut decls: Vec<String> = Vec::new();
        let mut current: Vec<&str> = Vec::new();
        for line in head.lines() {
            if line.starts_with("export ") && !current.is_empty() {
                decls.push(current.join("\n"));
                current.clear();
            }
            current.push(line);
        }
        if !current.is_empty() {
            decls.push(current.join("\n"));
        }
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

    pub fn capabilities(&self) -> Capabilities {
        self.capabilities
    }

    pub fn hotkeys(&self) -> &HotkeysHandle {
        self.hotkeys
            .as_ref()
            .expect("hotkeys capability is disabled on this platform")
    }

    pub fn media_keys(&self) -> &MediaKeysHandle {
        &self.media_keys
    }

    pub fn miniplayer(&self) -> &MiniPlayerHandle {
        self.miniplayer
            .as_ref()
            .expect("miniplayer capability is disabled on this platform")
    }

    pub fn tray(&self) -> &TrayHandle {
        self.tray
            .as_ref()
            .expect("tray capability is disabled on this platform")
    }

    pub fn updater(&self) -> &UpdaterHandle {
        self.updater
            .as_ref()
            .expect("updater capability is disabled on this platform")
    }

    pub fn diag(&self) -> &DiagHandle {
        &self.diag
    }

    pub fn wallpaper(&self) -> &WallpaperHandle {
        self.wallpaper
            .as_ref()
            .expect("wallpaper capability is disabled on this platform")
    }

    pub fn app_icon(&self) -> &AppIcon {
        &self.app_icon
    }

    pub fn badge(&self) -> &BadgeHandle {
        &self.badge
    }

    pub fn call(&self) -> &CallHandle {
        self.call
            .as_ref()
            .expect("call proxy capability is disabled on this platform")
    }

    pub fn discord(&self) -> &DiscordHandle {
        self.discord
            .as_ref()
            .expect("discord capability is disabled on this platform")
    }

    pub fn news(&self) -> NewsHandle {
        self.app().state::<NewsHandle>().clone()
    }

    pub fn notify(&self) -> &NotifyHandle {
        &self.notify
    }

    pub fn notification_clicked(&self, id: &str) {
        sc_notify::Notifier::clicked(&self.notify, id);
    }

    pub fn obs(&self) -> &ObsHandle {
        self.obs
            .as_ref()
            .expect("obs capability is disabled on this platform")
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
        if let Some(call) = &self.call {
            call.shutdown();
        }
        self.diag.shutdown();
        if let Some(updater) = &self.updater {
            updater.shutdown();
        }
        if let Some(voice) = &self.voice {
            voice.shutdown();
        }
        self.lyrics_align.shutdown();
        if let Some(wallpaper) = &self.wallpaper {
            wallpaper.shutdown();
        }
        self.themes.shutdown();
        self.app().state::<NewsHandle>().shutdown();
        if let Some(discord) = &self.discord {
            discord.shutdown();
        }
        if let Some(obs) = &self.obs {
            obs.shutdown();
        }
        self.media_keys.shutdown();
        self.badge.shutdown();
        self.notify.shutdown();
        if let Some(tray) = &self.tray {
            tray.shutdown();
        }
        if let Some(hotkeys) = &self.hotkeys {
            hotkeys.shutdown();
        }
        self.instance.shutdown();
        if let Some(health) = &self.health {
            health.stop();
        }
    }
}
