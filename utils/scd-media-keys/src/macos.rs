use std::ffi::c_int;
use std::sync::{Arc, Mutex, PoisonError};

use souvlaki::{MediaControls, MediaMetadata, MediaPlayback, PlatformConfig};
use tokio::sync::mpsc;

use crate::driver::{MediaKeysDriver, NoopDriver};
use crate::platform::{
    DISPLAY_NAME, MPRIS_BUS_SUFFIX, MainThread, map_event, to_souvlaki_metadata,
    to_souvlaki_playback,
};
use crate::types::{MediaKeyEvent, PlaybackState, TrackMetadata};

unsafe extern "C" {
    fn pthread_main_np() -> c_int;
}

fn is_main_thread() -> bool {
    unsafe { pthread_main_np() != 0 }
}

struct MacDriver {
    dispatch: Option<MainThread>,
    controls: Arc<Mutex<Option<MediaControls>>>,
}

impl MacDriver {
    fn run_on_main(&self, job: impl FnOnce(&mut Option<MediaControls>) + Send + 'static) {
        let controls = Arc::clone(&self.controls);
        if is_main_thread() {
            let mut guard = controls.lock().unwrap_or_else(PoisonError::into_inner);
            job(&mut guard);
            return;
        }
        let Some(dispatch) = &self.dispatch else {
            tracing::debug!("skipping macos media keys update without main thread dispatcher");
            return;
        };
        dispatch(Box::new(move || {
            let mut guard = controls.lock().unwrap_or_else(PoisonError::into_inner);
            job(&mut guard);
        }));
    }
}

impl MediaKeysDriver for MacDriver {
    fn set_metadata(&self, metadata: &TrackMetadata) {
        let metadata = metadata.clone();
        self.run_on_main(move |slot| {
            if let Some(controls) = slot.as_mut()
                && let Err(error) = controls.set_metadata(to_souvlaki_metadata(&metadata, false))
            {
                tracing::warn!(%error, "macos now playing metadata update failed");
            }
        });
    }

    fn set_playback(&self, playback: PlaybackState) {
        self.run_on_main(move |slot| {
            if let Some(controls) = slot.as_mut()
                && let Err(error) = controls.set_playback(to_souvlaki_playback(playback))
            {
                tracing::warn!(%error, "macos now playing playback update failed");
            }
        });
    }

    fn clear(&self) {
        self.run_on_main(move |slot| {
            if let Some(controls) = slot.as_mut() {
                let _ = controls.set_playback(MediaPlayback::Stopped);
                let _ = controls.set_metadata(MediaMetadata::default());
            }
        });
    }

    fn shutdown(&self) {
        self.run_on_main(move |slot| {
            if let Some(mut controls) = slot.take() {
                let _ = controls.set_playback(MediaPlayback::Stopped);
                let _ = controls.set_metadata(MediaMetadata::default());
                let _ = controls.detach();
            }
        });
    }
}

pub(crate) fn create(
    dispatch: Option<MainThread>,
    events_tx: mpsc::UnboundedSender<MediaKeyEvent>,
) -> Box<dyn MediaKeysDriver> {
    if !is_main_thread() && dispatch.is_none() {
        tracing::info!("macos media keys unavailable without a main thread dispatcher");
        return Box::new(NoopDriver);
    }
    let driver = MacDriver {
        dispatch,
        controls: Arc::new(Mutex::new(None)),
    };
    driver.run_on_main(move |slot| {
        let config = PlatformConfig {
            display_name: DISPLAY_NAME,
            dbus_name: MPRIS_BUS_SUFFIX,
            hwnd: None,
        };
        let mut controls = match MediaControls::new(config) {
            Ok(controls) => controls,
            Err(error) => {
                tracing::warn!(%error, "macos media keys init failed");
                return;
            }
        };
        if let Err(error) = controls.attach(move |event| {
            if let Some(mapped) = map_event(event) {
                let _ = events_tx.send(mapped);
            }
        }) {
            tracing::warn!(%error, "macos media keys attach failed");
            return;
        }
        *slot = Some(controls);
    });
    Box::new(driver)
}
