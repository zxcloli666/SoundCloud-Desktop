use std::sync::Arc;

use souvlaki::{MediaControlEvent, MediaMetadata, MediaPlayback, MediaPosition, SeekDirection};
use tokio::sync::mpsc;

use crate::driver::MediaKeysDriver;
use crate::types::{MediaKeyEvent, PlaybackState, TrackMetadata};

pub type MainThread = Arc<dyn Fn(Box<dyn FnOnce() + Send>) + Send + Sync>;

pub const DISPLAY_NAME: &str = "SoundCloud Desktop";
pub const MPRIS_BUS_SUFFIX: &str = "soundcloud_desktop";
pub const SEEK_STEP_SECS: f64 = 10.0;

pub(crate) fn create_driver(
    main_thread: Option<MainThread>,
    events_tx: mpsc::UnboundedSender<MediaKeyEvent>,
) -> Box<dyn MediaKeysDriver> {
    #[cfg(target_os = "macos")]
    {
        crate::macos::create(main_thread, events_tx)
    }
    #[cfg(target_os = "windows")]
    {
        let _ = main_thread;
        crate::windows::create(events_tx)
    }
    #[cfg(target_os = "linux")]
    {
        let _ = main_thread;
        crate::linux::create(events_tx)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = (main_thread, events_tx);
        Box::new(crate::driver::NoopDriver)
    }
}

pub(crate) fn map_event(event: MediaControlEvent) -> Option<MediaKeyEvent> {
    match event {
        MediaControlEvent::Play => Some(MediaKeyEvent::Play),
        MediaControlEvent::Pause => Some(MediaKeyEvent::Pause),
        MediaControlEvent::Toggle => Some(MediaKeyEvent::Toggle),
        MediaControlEvent::Stop => Some(MediaKeyEvent::Stop),
        MediaControlEvent::Next => Some(MediaKeyEvent::Next),
        MediaControlEvent::Previous => Some(MediaKeyEvent::Previous),
        MediaControlEvent::SetPosition(MediaPosition(pos)) => Some(MediaKeyEvent::Seek(pos)),
        MediaControlEvent::Seek(SeekDirection::Forward) => {
            Some(MediaKeyEvent::SeekRelative(SEEK_STEP_SECS))
        }
        MediaControlEvent::Seek(SeekDirection::Backward) => {
            Some(MediaKeyEvent::SeekRelative(-SEEK_STEP_SECS))
        }
        MediaControlEvent::SeekBy(SeekDirection::Forward, delta) => {
            Some(MediaKeyEvent::SeekRelative(delta.as_secs_f64()))
        }
        MediaControlEvent::SeekBy(SeekDirection::Backward, delta) => {
            Some(MediaKeyEvent::SeekRelative(-delta.as_secs_f64()))
        }
        MediaControlEvent::Raise => Some(MediaKeyEvent::Raise),
        MediaControlEvent::Quit => Some(MediaKeyEvent::Quit),
        _ => None,
    }
}

pub(crate) fn to_souvlaki_playback(state: PlaybackState) -> MediaPlayback {
    match state {
        PlaybackState::Stopped => MediaPlayback::Stopped,
        PlaybackState::Paused { position } => MediaPlayback::Paused {
            progress: position.map(MediaPosition),
        },
        PlaybackState::Playing { position } => MediaPlayback::Playing {
            progress: position.map(MediaPosition),
        },
    }
}

pub(crate) fn to_souvlaki_metadata(meta: &TrackMetadata, clear_missing: bool) -> MediaMetadata<'_> {
    let title = if meta.title.is_empty() && !clear_missing {
        None
    } else {
        Some(meta.title.as_str())
    };
    let artist = if meta.artist.is_empty() && !clear_missing {
        None
    } else {
        Some(meta.artist.as_str())
    };
    let album = match meta.album.as_deref() {
        Some(album) => Some(album),
        None if clear_missing => Some(""),
        None => None,
    };
    MediaMetadata {
        title,
        artist,
        album,
        cover_url: meta.cover_url.as_deref(),
        duration: meta.duration,
    }
}
