use sc_player::{DECK_KEY, NOW_KEY, QUEUE_KEY};
use tokio::sync::mpsc;

use crate::metadata::secs_to_duration;
use crate::types::{MediaKeyEvent, PlaybackState};

pub(super) fn playback_of(playing: bool, pos_secs: f64) -> PlaybackState {
    let position = Some(secs_to_duration(pos_secs));
    if playing {
        PlaybackState::Playing { position }
    } else {
        PlaybackState::Paused { position }
    }
}

pub(super) fn is_metadata_slice(key: &str) -> bool {
    key == DECK_KEY || key == QUEUE_KEY || key == NOW_KEY
}

pub(super) async fn next_event(
    rx: &mut Option<mpsc::UnboundedReceiver<MediaKeyEvent>>,
) -> MediaKeyEvent {
    match rx {
        Some(receiver) => match receiver.recv().await {
            Some(event) => event,
            None => {
                *rx = None;
                std::future::pending().await
            }
        },
        None => std::future::pending().await,
    }
}
