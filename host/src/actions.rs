use sc_library::Library;
use sc_player::Player;
use tokio::runtime::Handle;

use crate::track_download::TrackDownloader;

const VOLUME_STEP: f64 = 5.0;
const SEEK_STEP_SECS: f64 = 10.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaAction {
    PlayPause,
    Next,
    Prev,
    VolumeUp,
    VolumeDown,
    Mute,
    Like,
    SeekForward,
    SeekBack,
}

pub fn dispatch(
    action: MediaAction,
    player: &Player,
    library: &Library,
    downloader: &TrackDownloader,
    runtime: &Handle,
) {
    match action {
        MediaAction::PlayPause => player.toggle(),
        MediaAction::Next => player.next(),
        MediaAction::Prev => player.prev(),
        MediaAction::VolumeUp => {
            player.set_volume(f64::from(player.now().volume) + VOLUME_STEP);
        }
        MediaAction::VolumeDown => {
            player.set_volume(f64::from(player.now().volume) - VOLUME_STEP);
        }
        MediaAction::Mute => player.toggle_mute(),
        MediaAction::Like => {
            if let Some(track) = player.current()
                && !sc_local::is_local_urn(&track.urn)
            {
                let liked = library.reaction(&track.urn).liked;
                let urn = track.urn.clone();
                let library = library.clone();
                let downloader = downloader.clone();
                runtime.spawn(async move {
                    downloader.like(&library, &urn, !liked).await;
                });
            }
        }
        MediaAction::SeekForward => seek_by(player, SEEK_STEP_SECS),
        MediaAction::SeekBack => seek_by(player, -SEEK_STEP_SECS),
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
