use sc_app::{Builder, Change};
use sc_library::Library;
use sc_player::Player;
use scd_hotkeys::{HotkeyAction, HotkeysConfig, HotkeysHandle};
use scd_settings::DesktopSettingsHandle;
use tokio::sync::broadcast::error::RecvError;

use crate::actions::{self, MediaAction};
use crate::miniplayer::MiniPlayerHandle;

fn bindings(desktop: &DesktopSettingsHandle) -> (bool, scd_hotkeys::GlobalHotkeys) {
    let current = desktop.get();
    let mut keys = current.global_hotkeys;
    if current.disable_mini_player {
        keys.mini_player_toggle.clear();
        keys.mini_player_mode.clear();
        keys.mini_player_click_through.clear();
    }
    (current.global_hotkeys_enabled, keys)
}

pub fn register(
    app: &mut Builder,
    config: HotkeysConfig,
    desktop: DesktopSettingsHandle,
    player: Player,
    library: Library,
    miniplayer: MiniPlayerHandle,
) -> HotkeysHandle {
    let runtime = app.runtime().clone();
    let mp = miniplayer.clone();
    let picker = app.state::<crate::tray::PlaylistPickerEvent>().cloned();
    let handle = scd_hotkeys::register(app, config, move |action| match action {
        HotkeyAction::AddToPlaylist => {
            if let Some(picker) = &picker
                && let Some(track) = player.current()
                && !sc_local::is_local_urn(&track.urn)
            {
                picker.open(&track.urn);
            }
        }
        HotkeyAction::MiniPlayerToggle => mp.toggle(),
        HotkeyAction::MiniPlayerMode => {
            let _ = mp.toggle_mode();
        }
        HotkeyAction::MiniPlayerClickThrough => {
            if let Err(error) = mp.toggle_click_through() {
                tracing::warn!(%error, "mini-player click-through hotkey failed");
            }
        }
        other => {
            if let Some(media) = map_action(other) {
                actions::dispatch(media, &player, &library, &runtime);
            }
        }
    });
    miniplayer.bind_hotkeys(handle.clone());
    let mut last = bindings(&desktop);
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
            let next = bindings(&desktop);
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
        | HotkeyAction::MiniPlayerToggle
        | HotkeyAction::MiniPlayerMode
        | HotkeyAction::MiniPlayerClickThrough => None,
    }
}
