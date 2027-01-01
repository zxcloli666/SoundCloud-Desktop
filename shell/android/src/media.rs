use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sc_audio::Engine;
use scd_media_keys::{MediaKeyEvent, MediaKeysDriver, PlaybackState, TrackMetadata};
use serde_json::json;
use tokio::sync::mpsc::UnboundedSender;

use crate::jni_bridge::JniBridge;

static EVENTS: Mutex<Option<UnboundedSender<MediaKeyEvent>>> = Mutex::new(None);
static ENGINE: Mutex<Option<Engine>> = Mutex::new(None);

pub(crate) fn install_events(tx: UnboundedSender<MediaKeyEvent>) {
    *EVENTS.lock().unwrap_or_else(PoisonError::into_inner) = Some(tx);
}

pub(crate) fn install_engine(engine: Engine) {
    *ENGINE.lock().unwrap_or_else(PoisonError::into_inner) = Some(engine);
}

fn set_focus_duck(ducked: bool) {
    let engine = ENGINE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    if let Some(engine) = engine {
        engine.set_focus_duck(ducked);
    }
}

pub(crate) fn dispatch_event(raw: &str) {
    match raw {
        "duck" => {
            set_focus_duck(true);
            return;
        }
        "unduck" => {
            set_focus_duck(false);
            return;
        }
        _ => {}
    }
    let event = match raw {
        "play" => MediaKeyEvent::Play,
        "pause" => MediaKeyEvent::Pause,
        "toggle" => MediaKeyEvent::Toggle,
        "stop" => MediaKeyEvent::Stop,
        "next" => MediaKeyEvent::Next,
        "previous" | "prev" => MediaKeyEvent::Previous,
        other => {
            let Some(ms) = other.strip_prefix("seek:") else {
                return;
            };
            match ms.parse::<u64>() {
                Ok(ms) => MediaKeyEvent::Seek(Duration::from_millis(ms)),
                Err(_) => return,
            }
        }
    };
    let guard = EVENTS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(tx) = guard.as_ref() {
        let _ = tx.send(event);
    }
}

pub(crate) struct AndroidMediaDriver {
    bridge: Arc<JniBridge>,
}

impl AndroidMediaDriver {
    pub(crate) fn new(bridge: Arc<JniBridge>) -> Self {
        Self { bridge }
    }
}

impl MediaKeysDriver for AndroidMediaDriver {
    fn set_metadata(&self, metadata: &TrackMetadata) {
        let payload = json!({
            "title": metadata.title,
            "artist": metadata.artist,
            "album": metadata.album,
            "cover": metadata.cover_url,
            "durationMs": metadata.duration.map_or(0, |d| d.as_millis() as u64),
        });
        if let Err(error) = self.bridge.media_metadata(&payload.to_string()) {
            eprintln!("scd-android: media metadata update failed: {error}");
        }
    }

    fn set_playback(&self, playback: PlaybackState) {
        let (state, position) = match playback {
            PlaybackState::Playing { position } => ("playing", position),
            PlaybackState::Paused { position } => ("paused", position),
            PlaybackState::Stopped => ("stopped", None),
        };
        let payload = json!({
            "state": state,
            "positionMs": position.map_or(0, |p| p.as_millis() as u64),
        });
        if let Err(error) = self.bridge.media_playback(&payload.to_string()) {
            eprintln!("scd-android: media playback update failed: {error}");
        }
    }

    fn clear(&self) {
        if let Err(error) = self.bridge.media_clear() {
            eprintln!("scd-android: media clear failed: {error}");
        }
    }

    fn periodic_position_sync(&self) -> bool {
        true
    }
}
