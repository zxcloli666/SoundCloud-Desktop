use sc_library::Library;
use sc_player::Player;
use tokio::runtime::Handle;

use crate::track_download::TrackDownloader;

const VOLUME_STEP: f64 = 5.0;
const SEEK_STEP_SECS: f64 = 10.0;
pub const VOLUME_CAP_DEFAULT: f64 = 150.0;
pub const VOLUME_CAP_BOOST: f64 = 200.0;

pub fn max_volume(boost_200: bool) -> f64 {
    if boost_200 {
        VOLUME_CAP_BOOST
    } else {
        VOLUME_CAP_DEFAULT
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaAction {
    PlayPause,
    Next,
    Prev,
    VolumeUp,
    VolumeDown,
    Mute,
    Like,
    Dislike,
    SeekForward,
    SeekBack,
}

pub fn dispatch(
    action: MediaAction,
    player: &Player,
    library: &Library,
    downloader: &TrackDownloader,
    runtime: &Handle,
    max_volume: f64,
) {
    match action {
        MediaAction::PlayPause => player.toggle(),
        MediaAction::Next => player.next(),
        MediaAction::Prev => player.prev(),
        MediaAction::VolumeUp => {
            let next = (f64::from(player.now().volume) + VOLUME_STEP).min(max_volume);
            player.set_volume(next);
        }
        MediaAction::VolumeDown => {
            player.set_volume(f64::from(player.now().volume) - VOLUME_STEP);
        }
        MediaAction::Mute => player.toggle_mute(),
        MediaAction::Like | MediaAction::Dislike => {
            if let Some(track) = player.current()
                && !sc_local::is_local_urn(&track.urn)
            {
                let liked = library.reaction(&track.urn).liked;
                let urn = track.urn.clone();
                let library = library.clone();
                let downloader = downloader.clone();
                runtime.spawn(async move {
                    if action == MediaAction::Dislike {
                        toggle_dislike(&library, &urn).await;
                    } else {
                        downloader.like(&library, &urn, !liked).await;
                    }
                });
            }
        }
        MediaAction::SeekForward => seek_by(player, SEEK_STEP_SECS),
        MediaAction::SeekBack => seek_by(player, -SEEK_STEP_SECS),
    }
}

pub(crate) async fn toggle_dislike(library: &Library, urn: &str) {
    if library.reaction(urn).disliked {
        library.set_disliked(urn, false).await;
    } else {
        library.dislike(urn).await;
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
