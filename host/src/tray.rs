use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use sc_app::{App, Builder, Change, Event};
use sc_app_icon::{AppIcon, IconRgba};
use sc_cache::Cache;
use sc_library::Library;
use sc_player::Player;
use sc_rpc::RpcError;
use sc_settings::SettingsHandle;
use scd_autostart::AutostartHandle;
use scd_settings::{CloseAction, DesktopSettingsHandle, TrayLeftClick};
use scd_tray::{
    ClosePreference, ClosePromptAction, LeftClickAction, MenuQuality, TrayAction, TrayConfig,
    TrayHandle, TrayIconImage,
};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;
use ts_rs::TS;

use crate::actions::{self, MediaAction};
use crate::track_download::TrackDownloader;
use crate::tray_state::{
    is_relevant, look_is_dark, map_stream_quality, menu_state_of, tooltip_of, uq_allowed_of,
};

const TRAY_SIZE: u32 = 64;

pub const OPEN_PLAYLIST_PICKER_EVENT: &str = "ui.open_playlist_picker";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct OpenPlaylistPickerArgs {
    pub urn: String,
}

#[derive(Clone)]
pub(crate) struct PlaylistPickerEvent(Event<OpenPlaylistPickerArgs>, Option<TrayHandle>);

impl PlaylistPickerEvent {
    pub(crate) fn open(&self, urn: &str) {
        let urn = urn.trim();
        if !urn.is_empty() {
            self.0.emit(&OpenPlaylistPickerArgs {
                urn: urn.to_owned(),
            });
            self.show_window();
        }
    }

    pub(crate) fn show_window(&self) {
        if let Some(tray) = &self.1 {
            tray.show_window();
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn register(
    app: &mut Builder,
    config: TrayConfig,
    settings: SettingsHandle,
    desktop: DesktopSettingsHandle,
    autostart: Option<AutostartHandle>,
    app_icon: AppIcon,
    player: Player,
    library: Library,
    cache: Cache,
    started_hidden: Arc<AtomicBool>,
) -> (TrayHandle, AbortHandle) {
    let store = app.store().clone();
    let version = app.config().version.clone();
    let initial_menu = menu_state_of(&store, &version, &settings, &player, &library);
    let initial_tooltip = tooltip_of(&initial_menu);
    let current_desktop = desktop.get();
    let initial_close = map_close_action(current_desktop.close_action);
    let initial_left_click = map_left_click(current_desktop.tray_left_click);
    let initial_icon = app_icon.state();
    let save_desktop = desktop.clone();
    let config = config
        .with_initial_menu(initial_menu.clone())
        .with_tooltip(initial_tooltip.clone())
        .with_close_preference(initial_close)
        .with_left_click(initial_left_click)
        .on_availability(move |available| {
            if let Some(autostart) = &autostart {
                autostart.set_tray_available(available);
            }
        })
        .on_close_save(move |action| {
            let desktop = save_desktop.clone();
            let mapped = match action {
                ClosePromptAction::Tray => CloseAction::Tray,
                ClosePromptAction::Quit => CloseAction::Quit,
            };
            async move {
                let prev = desktop.get();
                let mut next = prev.clone();
                next.close_action = mapped;
                desktop.doc().set(next.clone());
                if let Err(err) = desktop.flush().await {
                    desktop.doc().set(prev);
                    return Err(err.to_string());
                }
                desktop.slice().set_if_changed(next);
                Ok(())
            }
        })
        .with_icon(to_tray_icon(app_icon.icon_rgba(TRAY_SIZE)));

    let runtime = app.runtime().clone();
    let action_player = player.clone();
    let action_library = library.clone();
    let action_downloader = TrackDownloader::new(desktop.clone(), cache, store.clone());
    let action_settings = settings.clone();
    let action_desktop = desktop.clone();
    let action_store = store.clone();
    let handle = scd_tray::register(app, config, move |action| match action {
        TrayAction::SetQuality(quality) => {
            if quality == MenuQuality::Uq && !uq_allowed_of(&action_store) {
                return;
            }
            let mapped = map_stream_quality(quality);
            let _ = action_settings.update(|s| {
                s.stream_quality = mapped;
                Ok(())
            });
        }
        TrayAction::CancelSleep => {
            action_player.sleep_cancel();
        }
        other => {
            if let Some(media) = map_action(other) {
                let cap = actions::max_volume(action_desktop.read(|s| s.volume_boost_200));
                actions::dispatch(
                    media,
                    &action_player,
                    &action_library,
                    &action_downloader,
                    &runtime,
                    cap,
                );
            }
        }
    });

    let initial_dark = look_is_dark(&store);
    handle.set_menu_dark(initial_dark);

    let mut last_menu = initial_menu;
    let mut last_tooltip = initial_tooltip;
    let mut last_close = initial_close;
    let mut last_left_click = initial_left_click;
    let mut last_icon_version = initial_icon.version;
    let mut last_dark = initial_dark;
    let mut was_available = handle.is_available();
    let mut bus = app.store().bus().subscribe();
    let follower = handle.clone();
    let task = app
        .runtime()
        .spawn(async move {
            loop {
                match bus.recv().await {
                    Ok(Change::Slice(slice)) if is_relevant(&slice.key) => {}
                    Ok(Change::Slice(_)) | Ok(Change::Event(_)) => continue,
                    Err(RecvError::Closed) => return,
                    Err(RecvError::Lagged(_)) => {}
                }
                let next_menu = menu_state_of(&store, &version, &settings, &player, &library);
                if next_menu != last_menu {
                    let next_tooltip = tooltip_of(&next_menu);
                    if next_tooltip != last_tooltip {
                        follower.set_tooltip(&next_tooltip);
                        last_tooltip = next_tooltip;
                    }
                    follower.sync_menu(next_menu.clone());
                    last_menu = next_menu;
                }
                let snap = desktop.get();
                let next_close = map_close_action(snap.close_action);
                if next_close != last_close {
                    follower.set_close_preference(next_close);
                    last_close = next_close;
                }
                let next_left_click = map_left_click(snap.tray_left_click);
                if next_left_click != last_left_click {
                    follower.set_left_click(next_left_click);
                    last_left_click = next_left_click;
                }
                let next_icon_version = app_icon.state().version;
                if next_icon_version != last_icon_version {
                    follower.set_icon(to_tray_icon(app_icon.icon_rgba(TRAY_SIZE)));
                    last_icon_version = next_icon_version;
                }
                let next_dark = look_is_dark(&store);
                if next_dark != last_dark {
                    follower.set_menu_dark(next_dark);
                    last_dark = next_dark;
                }
                let now_available = follower.is_available();
                if was_available && !now_available && started_hidden.swap(false, Ordering::Relaxed)
                {
                    follower.show_window();
                }
                was_available = now_available;
            }
        })
        .abort_handle();

    (handle, task)
}

/// Registers the cross-platform playlist picker entry point. When a tray is
/// present, opening the picker also raises the main window.
pub(crate) fn register_playlist_picker(app: &mut Builder, tray: Option<TrayHandle>) {
    let picker_event = app.event::<OpenPlaylistPickerArgs>(OPEN_PLAYLIST_PICKER_EVENT);
    app.provide(PlaylistPickerEvent(picker_event, tray));
    app.method("ui.open_playlist_picker", open_playlist_picker);
}

pub(crate) fn trigger_playlist_picker(app: &App, urn: &str) {
    app.state::<PlaylistPickerEvent>().open(urn);
}

async fn open_playlist_picker(app: App, args: OpenPlaylistPickerArgs) -> Result<(), RpcError> {
    let urn = args.urn.trim();
    if urn.is_empty() {
        return Err(RpcError::new(RpcError::BAD_ARGS, "urn must not be empty"));
    }
    trigger_playlist_picker(&app, urn);
    Ok(())
}

fn to_tray_icon(icon: IconRgba) -> TrayIconImage {
    TrayIconImage {
        rgba: icon.rgba,
        width: icon.width,
        height: icon.height,
    }
}

fn map_action(action: TrayAction) -> Option<MediaAction> {
    match action {
        TrayAction::PlayPause => Some(MediaAction::PlayPause),
        TrayAction::Previous => Some(MediaAction::Prev),
        TrayAction::Next => Some(MediaAction::Next),
        TrayAction::Like => Some(MediaAction::Like),
        TrayAction::ShowWindow
        | TrayAction::ToggleMiniPlayer
        | TrayAction::SetQuality(_)
        | TrayAction::OpenSettings
        | TrayAction::OpenUpdate
        | TrayAction::OpenDownloads
        | TrayAction::OpenSync
        | TrayAction::OpenRoom
        | TrayAction::CancelSleep
        | TrayAction::Quit => None,
    }
}

fn map_close_action(action: CloseAction) -> ClosePreference {
    match action {
        CloseAction::Tray => ClosePreference::Tray,
        CloseAction::Quit => ClosePreference::Quit,
    }
}

fn map_left_click(action: TrayLeftClick) -> LeftClickAction {
    match action {
        TrayLeftClick::MiniPlayer => LeftClickAction::MiniPlayer,
        TrayLeftClick::ShowWindow => LeftClickAction::ShowWindow,
    }
}
