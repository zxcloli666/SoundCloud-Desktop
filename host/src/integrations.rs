use std::sync::Arc;

use sc_app::Builder;
use sc_cache::Cache;
use sc_library::Library;
use sc_local::Local;
use sc_lyrics::Lyrics;
use sc_net::Net;
use sc_player::Player;
use sc_rooms::Rooms;
use sc_settings::SettingsHandle;
use sc_store::Store;
use scd_autostart::AutostartHandle;
use scd_boot::BootHandle;
use scd_discord::{DiscordConfig, DiscordHandle};
use scd_hotkeys::{HotkeysConfig, HotkeysHandle};
use scd_instance::InstanceHandle;
use scd_media_keys::{MediaKeysConfig, MediaKeysHandle, MediaShellEvent};
use scd_obs::{ObsConfig, ObsHandle};
use scd_settings::DesktopSettingsHandle;
use scd_themes::{ThemesConfig, ThemesHandle};
use scd_tray::{TrayAction, TrayHandle};
use scd_updater::UpdaterHandle;
use tokio::task::AbortHandle;

use crate::error::StartError;
use crate::hotkeys;
use crate::lyrics;
use crate::miniplayer::MiniPlayerHandle;
use crate::palette;
use crate::rooms;
use crate::track_download::TrackDownloader;
use crate::updates;

pub struct Wiring {
    pub store: Store,
    pub net: Net,
    pub settings: SettingsHandle,
    pub desktop: DesktopSettingsHandle,
    pub autostart: AutostartHandle,
    pub player: Player,
    pub library: Library,
    pub cache: Cache,
    pub lyrics: Lyrics,
    pub local: Local,
    pub rooms: Rooms,
    pub instance: InstanceHandle,
    pub updater: UpdaterHandle,
    pub boot: BootHandle,
    pub tray: TrayHandle,
    pub miniplayer: MiniPlayerHandle,
    pub themes: ThemesConfig,
    pub hotkeys: HotkeysConfig,
    pub discord: DiscordConfig,
    pub obs: ObsConfig,
    pub media_keys: MediaKeysConfig,
}

pub struct Registered {
    pub themes: ThemesHandle,
    pub hotkeys: HotkeysHandle,
    pub discord: DiscordHandle,
    pub obs: ObsHandle,
    pub media_keys: MediaKeysHandle,
    pub tasks: Vec<AbortHandle>,
}

pub fn register(app: &mut Builder, wiring: Wiring) -> Result<Registered, StartError> {
    let themes = scd_themes::register(
        app,
        wiring.themes,
        &wiring.store,
        wiring.net.clone(),
        wiring.settings.clone(),
        wiring.desktop.clone(),
        wiring.instance.clone(),
    )?;
    let colors = sc_palette::register(
        app,
        sc_palette::Deps {
            net: wiring.net.clone(),
            player: wiring.player.clone(),
        },
    );
    let mut tasks = vec![palette::follow(app, colors, themes.clone())];
    let downloader = TrackDownloader::new(
        wiring.desktop.clone(),
        wiring.cache.clone(),
        app.store().clone(),
    );
    let hotkeys = hotkeys::register(
        app,
        wiring.hotkeys,
        wiring.desktop.clone(),
        wiring.player.clone(),
        wiring.library,
        downloader,
        wiring.miniplayer,
    );
    let discord = scd_discord::register(
        app,
        wiring.discord,
        wiring.player.clone(),
        wiring.settings.clone(),
        wiring.desktop.clone(),
    );
    tasks.push(lyrics::follow(
        app,
        wiring.lyrics,
        discord.clone(),
        wiring.desktop.clone(),
    ));
    tasks.push(rooms::follow(app, wiring.rooms, discord.clone()));
    let obs = scd_obs::register(
        app,
        wiring.obs,
        wiring.net,
        wiring.player.clone(),
        wiring.settings.clone(),
        wiring.desktop.clone(),
    );
    tasks.push(updates::follow(
        app,
        updates::UpdateFollow {
            updater: wiring.updater,
            boot: wiring.boot,
            instance: wiring.instance,
            tray: wiring.tray.clone(),
            themes: themes.clone(),
            settings: wiring.settings,
            desktop: wiring.desktop,
            autostart: wiring.autostart,
        },
    ));
    let tray_for_media = wiring.tray;
    let local = wiring.local;
    let media_keys = scd_media_keys::register(
        app,
        wiring
            .media_keys
            .with_local_covers(Arc::new(move |urn| local.cover_path(urn)))
            .on_shell(move |event| match event {
                MediaShellEvent::Raise => tray_for_media.trigger_action(TrayAction::ShowWindow),
                MediaShellEvent::Quit => tray_for_media.trigger_action(TrayAction::Quit),
            }),
        wiring.player,
    );
    Ok(Registered {
        themes,
        hotkeys,
        discord,
        obs,
        media_keys,
        tasks,
    })
}
