use sc_app::{Builder, Change};
use sc_library::Library;
use sc_player::Player;
use scd_hotkeys::{HotkeyAction, HotkeysConfig, HotkeysHandle};
use scd_settings::DesktopSettingsHandle;
use tokio::runtime::Handle;
use tokio::sync::broadcast::error::RecvError;

const VOLUME_STEP: f64 = 5.0;
const SEEK_STEP_SECS: f64 = 10.0;

pub fn register(
    app: &mut Builder,
    config: HotkeysConfig,
    desktop: DesktopSettingsHandle,
    player: Player,
    library: Library,
) -> HotkeysHandle {
    let runtime = app.runtime().clone();
    let handle = scd_hotkeys::register(app, config, move |action| {
        dispatch(action, &player, &library, &runtime);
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

fn dispatch(action: HotkeyAction, player: &Player, library: &Library, runtime: &Handle) {
    match action {
        HotkeyAction::PlayPause => player.toggle(),
        HotkeyAction::Next => player.next(),
        HotkeyAction::Prev => player.prev(),
        HotkeyAction::VolumeUp => {
            player.set_volume(f64::from(player.now().volume) + VOLUME_STEP);
        }
        HotkeyAction::VolumeDown => {
            player.set_volume(f64::from(player.now().volume) - VOLUME_STEP);
        }
        HotkeyAction::Mute => player.toggle_mute(),
        HotkeyAction::Like => {
            if let Some(track) = player.current() {
                let liked = library.reaction(&track.urn).liked;
                let urn = track.urn.clone();
                let library = library.clone();
                runtime.spawn(async move {
                    library.like(&urn, !liked).await;
                });
            }
        }
        HotkeyAction::SeekForward => seek_by(player, SEEK_STEP_SECS),
        HotkeyAction::SeekBack => seek_by(player, -SEEK_STEP_SECS),
    }
}

fn seek_by(player: &Player, delta: f64) {
    let Some(track) = player.current() else {
        return;
    };
    let target = player.position() + delta;
    let duration = f64::from(track.duration) / 1000.0;
    let clamped = if duration > 0.0 {
        target.clamp(0.0, duration)
    } else {
        target.max(0.0)
    };
    player.seek(clamped);
}
