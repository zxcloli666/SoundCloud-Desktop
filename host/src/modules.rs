use std::sync::Arc;

use sc_api::Api;
use sc_app::Builder;
use sc_app_icon::AppIcon;
use sc_diag_app::{DiagConfig, DiagDeps, DiagHandle};
use sc_link::Link;
use sc_net::{HealthHandle, Net};
use sc_notify::Notifier;
use sc_store::Store;
use scd_app_icon::SystemDriver;
use scd_badge::BadgeHandle;
use scd_call::CallHandle;
use scd_chat::DockHandle;
use scd_discord::DiscordHandle;
use scd_hotkeys::HotkeysHandle;
use scd_instance::{InstanceHandle, OnLink};
use scd_media_keys::{MediaKeysHandle, MediaShellEvent};
use scd_notify::NotifyHandle;
use scd_obs::ObsHandle;
use scd_opener::SystemOpener;
use scd_themes::ThemesHandle;
use scd_tray::{TrayAction, TrayHandle};
use scd_updater::UpdaterHandle;
use scd_voice_agent::VoiceHandle;
use scd_wallpaper::WallpaperHandle;
use tokio::sync::watch;
use tokio::task::AbortHandle;

use crate::chat::{self, Wiring};
use crate::chat_follow::{self, Follow};
use crate::configs::{net_config, netcheck_config, scrobble_config};
use crate::device;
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
use crate::voice;

const STATE_DIR: &str = "state";

pub struct Handles {
    pub health: Option<HealthHandle>,
    pub diag: DiagHandle,
    pub app_icon: AppIcon,
    pub window_icon: Option<Arc<SystemDriver>>,
    pub badge: BadgeHandle,
    pub call: CallHandle,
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
    let settings = sc_settings::register(app, &store, setup.locale.as_deref())?;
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
    let updater = scd_updater::register(app, setup.updater, net.clone(), settings.clone());
    let origins = setup.chat.origins(&setup.api);
    let api = Api::new(net.clone(), setup.api);
    sc_api::register(app, &store, &api)?;
    let auth = sc_auth::register(app, &store, &api)?;
    let device_id = device::id(&app.config().data_dir);
    let call = scd_call::register(
        app,
        &store,
        net.clone(),
        auth.clone(),
        device_id.clone(),
        setup.call,
    )?;
    let call_for_netcheck = call.clone();
    let call_state: sc_netcheck::CallStateFn = Arc::new(move || {
        let label = call_for_netcheck.state_label().to_owned();
        Box::pin(async move { Some(label) })
    });
    let netcheck = sc_netcheck::register(
        app,
        net.clone(),
        netcheck_config(call_state, setup.diag.install.clone()),
    );
    let scrobbler =
        sc_scrobble::register(app, net.clone(), &store, scrobble_config(setup.scrobble))?;
    let storage = setup.bases.storage.clone();
    let playback = playback::register(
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
    let mut diag_config = DiagConfig::new(
        app.config().data_dir.clone(),
        setup.log_dir,
        scd_diag::app_meta(&app.config().version, setup.diag.install),
    );
    diag_config.downloads_dir = setup.diag.downloads_dir;
    diag_config.log_sink = setup.diag.log_sink;
    let diag = sc_diag_app::register(
        app,
        diag_config,
        DiagDeps {
            net: net.clone(),
            api: api.clone(),
            auth: auth.clone(),
            settings: settings.clone(),
            netcheck: Some(netcheck),
            cache: Some(playback.cache),
        },
    )
    .map_err(StartError::Diag)?;
    scd_diag::register(app);
    let player = playback.player;
    let library = playback.library;
    let lyrics = playback.lyrics;
    let local = playback.local;
    let audio = playback.audio;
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
            device_id,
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
    let voice_api = api.clone();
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
    let voice_net = net.clone();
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
    let voice = voice::register(
        app,
        voice::Wiring {
            setup: setup.voice,
            api: voice_api,
            net: voice_net,
            audio,
            hotkeys: hotkeys.clone(),
            media_keys: media_keys.clone(),
            storage,
            store,
            settings,
            desktop,
        },
    )?;
    Ok(Handles {
        health,
        diag,
        app_icon,
        window_icon: drivers.window,
        badge,
        call,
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
