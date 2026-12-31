use sc_app::{Builder, Change, Event};
use sc_library::Library;
use sc_player::Player;
use scd_hotkeys::{HotkeyAction, HotkeysConfig, HotkeysHandle};
use scd_settings::DesktopSettingsHandle;
use tokio::sync::broadcast::error::RecvError;

use crate::actions::{self, MediaAction};
use crate::miniplayer::MiniPlayerHandle;
use crate::track_download::TrackDownloader;

pub const TOGGLE_EQUALIZER_EVENT: &str = "ui.toggle_equalizer";

pub fn register(
    app: &mut Builder,
    config: HotkeysConfig,
    desktop: DesktopSettingsHandle,
    player: Player,
    library: Library,
    downloader: TrackDownloader,
    miniplayer: Option<MiniPlayerHandle>,
) -> HotkeysHandle {
    let runtime = app.runtime().clone();
    let mp = miniplayer.clone();
    let picker = app.state::<crate::tray::PlaylistPickerEvent>().cloned();
    let eq_event: Event<()> = app.event(TOGGLE_EQUALIZER_EVENT);
    let action_desktop = desktop.clone();
    let handle = scd_hotkeys::register(app, config, move |action| match action {
        HotkeyAction::AddToPlaylist => {
            if let Some(picker) = &picker
                && let Some(track) = player.current()
                && !sc_local::is_local_urn(&track.urn)
            {
                picker.open(&track.urn);
            }
        }
        HotkeyAction::Equalizer => {
            eq_event.emit(&());
            if let Some(picker) = &picker {
                picker.show_window();
            }
        }
        HotkeyAction::MiniPlayerToggle => {
            if let Some(mp) = &mp {
                mp.toggle();
            }
        }
        HotkeyAction::MiniPlayerMode => {
            if let Some(mp) = &mp {
                let _ = mp.toggle_mode();
            }
        }
        HotkeyAction::MiniPlayerClickThrough => {
            if let Some(mp) = &mp
                && let Err(error) = mp.toggle_click_through()
            {
                tracing::warn!(%error, "mini-player click-through hotkey failed");
            }
        }
        other => {
            if let Some(media) = map_action(other) {
                let cap = actions::max_volume(action_desktop.read(|s| s.volume_boost_200));
                actions::dispatch(media, &player, &library, &downloader, &runtime, cap);
            }
        }
    });
    if let Some(miniplayer) = miniplayer {
        miniplayer.bind_hotkeys(handle.clone());
    }
    let current = desktop.get();
    let mut last = (current.global_hotkeys_enabled, current.global_hotkeys);
    handle.apply(last.0, &last.1);

    let mut bus = app.store().bus().subscribe();
    let follower = handle.clone();
    app.runtime().spawn(async move {
        loop {
            match bus.recv().await {
                Ok(Change::Slice(slice)) if &*slice.key != scd_settings::SLICE_KEY => continue,
                Ok(Change::Event(_)) => continue,
                Err(RecvError::Closed) => return,
                Ok(Change::Slice(_)) | Err(RecvError::Lagged(_)) => {}
            }
            let settings = desktop.get();
            let next = (settings.global_hotkeys_enabled, settings.global_hotkeys);
            if next != last {
                follower.apply(next.0, &next.1);
                last = next;
            }
        }
    });
    handle
}

fn map_action(action: HotkeyAction) -> Option<MediaAction> {
    match action {
        HotkeyAction::PlayPause => Some(MediaAction::PlayPause),
        HotkeyAction::Next => Some(MediaAction::Next),
        HotkeyAction::Prev => Some(MediaAction::Prev),
        HotkeyAction::VolumeUp => Some(MediaAction::VolumeUp),
        HotkeyAction::VolumeDown => Some(MediaAction::VolumeDown),
        HotkeyAction::Mute => Some(MediaAction::Mute),
        HotkeyAction::Like => Some(MediaAction::Like),
        HotkeyAction::Dislike => Some(MediaAction::Dislike),
        HotkeyAction::SeekForward => Some(MediaAction::SeekForward),
        HotkeyAction::SeekBack => Some(MediaAction::SeekBack),
        HotkeyAction::AddToPlaylist
        | HotkeyAction::Equalizer
        | HotkeyAction::MiniPlayerToggle
        | HotkeyAction::MiniPlayerMode
        | HotkeyAction::MiniPlayerClickThrough => None,
    }
}
