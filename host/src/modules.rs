use std::sync::Arc;

use sc_api::Api;
use sc_app::{Builder, Config};
use sc_app_icon::AppIcon;
use sc_link::Link;
use sc_net::{HealthHandle, Net, NetConfig};
use sc_netcheck::NetCheckConfig;
use sc_notify::Notifier;
use sc_scrobble::{LastfmKeys, ScrobbleConfig};
use sc_store::Store;
use scd_app_icon::SystemDriver;
use scd_badge::BadgeHandle;
use scd_chat::DockHandle;
use scd_discord::DiscordHandle;
use scd_hotkeys::HotkeysHandle;
use scd_instance::{InstanceHandle, OnLink};
use scd_media_keys::{MediaKeysHandle, MediaShellEvent};
use scd_netprobe::{OsNetProbe, OsSystemProxy};
use scd_notify::NotifyHandle;
use scd_obs::ObsHandle;
use scd_opener::SystemOpener;
use scd_themes::ThemesHandle;
use scd_tray::{TrayAction, TrayHandle};
use scd_updater::UpdaterHandle;
use scd_voice_agent::{VoiceDeps, VoiceHandle};
use scd_wallpaper::WallpaperHandle;
use tokio::sync::watch;
use tokio::task::AbortHandle;

use crate::chat::{self, Wiring};
use crate::chat_follow::{self, Follow};
use crate::host::StartError;
use crate::hotkeys;
use crate::import;
use crate::lyrics;
use crate::palette;
use crate::pay;
use crate::pins;
use crate::playback::{self, Playback};
use crate::rooms;
use crate::setup::Setup;
use crate::tray;
use crate::updates;

const STATE_DIR: &str = "state";
const CLIENT_PREFIX: &str = "tauri";

pub struct Handles {
    pub health: Option<HealthHandle>,
    pub app_icon: AppIcon,
    pub window_icon: Option<Arc<SystemDriver>>,
    pub badge: BadgeHandle,
    pub discord: DiscordHandle,
    pub instance: InstanceHandle,
    pub dock: DockHandle,
    pub title: watch::Receiver<String>,
    pub hotkeys: HotkeysHandle,
    pub media_keys: MediaKeysHandle,
    pub notify: NotifyHandle,
    pub obs: ObsHandle,
    pub themes: ThemesHandle,
    pub tz: AbortHandle,
    pub tray: TrayHandle,
    pub updater: UpdaterHandle,
    pub voice: VoiceHandle,
    pub wallpaper: WallpaperHandle,
}

pub fn register(
    app: &mut Builder,
    setup: Setup,
    opener: Arc<SystemOpener>,
) -> Result<Handles, StartError> {
    let store = Store::new(app.config().data_dir.join(STATE_DIR), app.runtime().clone());
    let keychain = scd_keychain::register(app, setup.keychain);
    let settings = sc_settings::register(app, &store)?;
    let desktop = scd_settings::register(app, &store, &keychain)?;
    pins::follow(app, desktop.clone());
    let drivers = setup.app_icon.build(app.config().data_dir.clone());
    let app_icon = sc_app_icon::register(
        app,
        sc_app_icon::Deps {
            settings: settings.clone(),
            driver: drivers.driver,
        },
    );
    let autostart = scd_autostart::register(app, &store, setup.autostart)?;
    let badge = scd_badge::register(app, setup.badge);
    let notify = scd_notify::register(app, setup.notify);
    scd_opener::register(app, opener);
    let net = Net::new(net_config(app.config(), setup.images_upstream))?;
    sc_net::register(app, &net);
    let wallpaper = scd_wallpaper::register(app, setup.wallpaper, net.clone(), desktop.clone());
    let health = setup.health.then(|| net.start_health_on(app.runtime()));
    sc_netcheck::register(app, net.clone(), netcheck_config());
    let updater = scd_updater::register(app, setup.updater, net.clone(), settings.clone());
    let origins = setup.chat.origins(&setup.api);
    let api = Api::new(net.clone(), setup.api);
    sc_api::register(app, &api);
    let auth = sc_auth::register(app, &store, &api)?;
    let scrobbler =
        sc_scrobble::register(app, net.clone(), &store, scrobble_config(setup.scrobble))?;
    let (player, library, lyrics, local) = playback::register(
        app,
        Playback {
            net: net.clone(),
            api: api.clone(),
            auth: auth.clone(),
            store: store.clone(),
            settings: settings.clone(),
            scrobbler,
            bases: setup.bases,
            ffmpeg: setup.ffmpeg,
            silent: setup.silent,
            video_source: setup.video_source,
        },
    )?;
    let notifier: Arc<dyn Notifier> = Arc::new(notify.clone());
    import::register(
        app,
        import::Wiring {
            store: store.clone(),
            net: net.clone(),
            api: api.clone(),
            auth: auth.clone(),
            library: library.clone(),
            settings: settings.clone(),
            notifier: notifier.clone(),
            keychain: keychain.clone(),
        },
    )?;
    let tz = pay::register(
        app,
        pay::Wiring {
            setup: setup.pay,
            net: net.clone(),
            auth: auth.clone(),
            api: api.clone(),
            notifier,
        },
    );
    let tray = tray::register(
        app,
        setup.tray,
        settings.clone(),
        desktop.clone(),
        autostart,
        app_icon.clone(),
        player.clone(),
        library.clone(),
    );
    let version = app.config().version.clone();
    let chats = chat::register(
        app,
        Wiring {
            setup: setup.chat,
            origins,
            version,
            store: store.clone(),
            api: api.clone(),
            auth: auth.clone(),
            net: net.clone(),
            library: library.clone(),
            keychain,
            notify: notify.clone(),
            badge: badge.clone(),
            tray: tray.clone(),
        },
    )?;
    let title = chat_follow::title_channel();
    chat_follow::follow(
        app,
        Follow {
            chat: chats.chat.clone(),
            dock: chats.dock.clone(),
            desktop: desktop.clone(),
            tray: tray.clone(),
            title: title.clone(),
        },
    );
    let mut room_deps = sc_rooms::Deps::new(api, auth, player.clone(), settings.clone());
    room_deps.chat = Some(chats.chat);
    let rooms = sc_rooms::register(app, room_deps);
    let instance = scd_instance::register(app, setup.instance, setup.lock, on_link(chats.link))?;
    let themes = scd_themes::register(
        app,
        setup.themes,
        &store,
        net.clone(),
        settings.clone(),
        desktop.clone(),
        instance.clone(),
    )?;
    let colors = sc_palette::register(
        app,
        sc_palette::Deps {
            net: net.clone(),
            player: player.clone(),
        },
    );
    palette::follow(app, colors, themes.clone());
    let hotkeys = hotkeys::register(
        app,
        setup.hotkeys,
        desktop.clone(),
        player.clone(),
        library.clone(),
    );
    let discord = scd_discord::register(
        app,
        setup.discord,
        player.clone(),
        settings.clone(),
        desktop.clone(),
    );
    lyrics::follow(app, lyrics, discord.clone(), desktop.clone());
    rooms::follow(app, rooms, discord.clone());
    let obs = scd_obs::register(
        app,
        setup.obs,
        net,
        player.clone(),
        settings.clone(),
        desktop.clone(),
    );
    updates::follow(app, updater.clone(), instance.clone(), tray.clone());
    let tray_for_media = tray.clone();
    let media_keys = scd_media_keys::register(
        app,
        setup
            .media_keys
            .with_local_covers(Arc::new(move |urn| local.cover_path(urn)))
            .on_shell(move |event| match event {
                MediaShellEvent::Raise => tray_for_media.trigger_action(TrayAction::ShowWindow),
                MediaShellEvent::Quit => tray_for_media.trigger_action(TrayAction::Quit),
            }),
        player,
    );
    let voice = scd_voice_agent::register(
        app,
        VoiceDeps {
            store,
            settings,
            desktop,
            clock: scd_voice_agent::system_clock(),
        },
    )?;
    Ok(Handles {
        health,
        app_icon,
        window_icon: drivers.window,
        badge,
        discord,
        instance,
        dock: chats.dock,
        title: title.subscribe(),
        hotkeys,
        media_keys,
        notify,
        obs,
        themes,
        tz,
        tray,
        updater,
        voice,
        wallpaper,
    })
}

fn on_link(link: Link) -> OnLink {
    Arc::new(move |raw| match link.incoming(raw) {
        Ok(intent) => intent.is_some(),
        Err(error) => {
            tracing::warn!(%error, "ignored an invalid app link");
            false
        }
    })
}

fn net_config(config: &Config, images_upstream: String) -> NetConfig {
    let mut net = NetConfig::new(&config.data_dir, &config.cache_dir);
    net.images_upstream = images_upstream;
    net.client_prefix = CLIENT_PREFIX.to_owned();
    net.user_agent = format!("soundcloud-desktop-health/{}", config.version);
    net.app_version = config.version.clone();
    net.system_proxy = Some(Arc::new(OsSystemProxy::new()));
    net.dns_not_found_texts = scd_netprobe::dns_not_found_texts();
    net
}

fn netcheck_config() -> NetCheckConfig {
    NetCheckConfig {
        probe: Some(Arc::new(OsNetProbe::new())),
        ..NetCheckConfig::default()
    }
}

fn scrobble_config(endpoints: sc_scrobble::Endpoints) -> ScrobbleConfig {
    ScrobbleConfig {
        lastfm: lastfm_keys(),
        endpoints,
        ..ScrobbleConfig::default()
    }
}

fn lastfm_keys() -> Option<LastfmKeys> {
    Some(LastfmKeys {
        key: option_env!("LASTFM_API_KEY")?.to_owned(),
        secret: option_env!("LASTFM_API_SECRET")?.to_owned(),
    })
}
