use sc_app::{Builder, Change};
use sc_library::Library;
use sc_player::Player;
use scd_hotkeys::{HotkeyAction, HotkeysConfig, HotkeysHandle};
use scd_settings::DesktopSettingsHandle;
use tokio::sync::broadcast::error::RecvError;

use crate::actions::{self, MediaAction};

pub fn register(
    app: &mut Builder,
    config: HotkeysConfig,
    desktop: DesktopSettingsHandle,
    player: Player,
    library: Library,
) -> HotkeysHandle {
    let runtime = app.runtime().clone();
    let handle = scd_hotkeys::register(app, config, move |action| {
        actions::dispatch(map_action(action), &player, &library, &runtime);
    });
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

fn map_action(action: HotkeyAction) -> MediaAction {
    match action {
        HotkeyAction::PlayPause => MediaAction::PlayPause,
        HotkeyAction::Next => MediaAction::Next,
        HotkeyAction::Prev => MediaAction::Prev,
        HotkeyAction::VolumeUp => MediaAction::VolumeUp,
        HotkeyAction::VolumeDown => MediaAction::VolumeDown,
        HotkeyAction::Mute => MediaAction::Mute,
        HotkeyAction::Like => MediaAction::Like,
        HotkeyAction::SeekForward => MediaAction::SeekForward,
        HotkeyAction::SeekBack => MediaAction::SeekBack,
    }
}
