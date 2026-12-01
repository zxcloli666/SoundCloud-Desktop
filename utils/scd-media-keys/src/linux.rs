use std::sync::{Mutex, PoisonError};

use souvlaki::{MediaControls, MediaMetadata, MediaPlayback, PlatformConfig};
use tokio::sync::mpsc::UnboundedSender;

use crate::driver::{MediaKeysDriver, NoopDriver};
use crate::platform::{
    DISPLAY_NAME, MPRIS_BUS_SUFFIX, map_event, to_souvlaki_metadata, to_souvlaki_playback,
};
use crate::types::{MediaKeyEvent, PlaybackState, TrackMetadata};

struct LinuxDriver {
    controls: Mutex<Option<MediaControls>>,
}

impl MediaKeysDriver for LinuxDriver {
    fn set_metadata(&self, metadata: &TrackMetadata) {
        let mut guard = self.controls.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(controls) = guard.as_mut()
            && let Err(error) = controls.set_metadata(to_souvlaki_metadata(metadata, false))
        {
            tracing::warn!(%error, "linux mpris metadata update failed");
        }
    }

    fn set_playback(&self, playback: PlaybackState) {
        let mut guard = self.controls.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(controls) = guard.as_mut()
            && let Err(error) = controls.set_playback(to_souvlaki_playback(playback))
        {
            tracing::warn!(%error, "linux mpris playback update failed");
        }
    }

    fn clear(&self) {
        let mut guard = self.controls.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(controls) = guard.as_mut() {
            let _ = controls.set_metadata(MediaMetadata::default());
            let _ = controls.set_playback(MediaPlayback::Stopped);
        }
    }

    fn periodic_position_sync(&self) -> bool {
        true
    }

    fn shutdown(&self) {
        let mut guard = self.controls.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(mut controls) = guard.take() {
            let _ = controls.set_metadata(MediaMetadata::default());
            let _ = controls.set_playback(MediaPlayback::Stopped);
            let _ = controls.detach();
        }
    }
}

pub(crate) fn create(events_tx: UnboundedSender<MediaKeyEvent>) -> Box<dyn MediaKeysDriver> {
    let config = PlatformConfig {
        display_name: DISPLAY_NAME,
        dbus_name: MPRIS_BUS_SUFFIX,
        hwnd: None,
    };
    let mut controls = match MediaControls::new(config) {
        Ok(controls) => controls,
        Err(error) => {
            tracing::warn!(%error, "linux mpris init failed");
            return Box::new(NoopDriver);
        }
    };
    if let Err(error) = controls.attach(move |event| {
        if let Some(mapped) = map_event(event) {
            let _ = events_tx.send(mapped);
        }
    }) {
        tracing::warn!(%error, "linux mpris attach failed");
        return Box::new(NoopDriver);
    }
    Box::new(LinuxDriver {
        controls: Mutex::new(Some(controls)),
    })
}
