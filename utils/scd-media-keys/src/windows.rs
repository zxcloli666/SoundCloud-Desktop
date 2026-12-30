use std::ffi::c_void;
use std::sync::{Mutex, PoisonError, mpsc};
use std::thread::{self, JoinHandle};

use souvlaki::{MediaControls, MediaMetadata, MediaPlayback, PlatformConfig};
use tokio::sync::mpsc::UnboundedSender;

use crate::driver::{MediaKeysDriver, NoopDriver};
use crate::platform::{
    DISPLAY_NAME, MPRIS_BUS_SUFFIX, map_event, to_souvlaki_metadata, to_souvlaki_playback,
};
use crate::types::{MediaKeyEvent, PlaybackState, TrackMetadata};

enum Command {
    Attach(isize),
    Metadata(TrackMetadata),
    Playback(PlaybackState),
    Clear,
    Shutdown,
}

struct WindowsDriver {
    tx: Mutex<Option<mpsc::Sender<Command>>>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl WindowsDriver {
    fn send(&self, cmd: Command) {
        if let Some(tx) = self
            .tx
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            let _ = tx.send(cmd);
        }
    }
}

impl MediaKeysDriver for WindowsDriver {
    fn set_metadata(&self, metadata: &TrackMetadata) {
        self.send(Command::Metadata(metadata.clone()));
    }

    fn set_playback(&self, playback: PlaybackState) {
        self.send(Command::Playback(playback));
    }

    fn clear(&self) {
        self.send(Command::Clear);
    }

    fn attach_window(&self, hwnd: isize) {
        if hwnd != 0 {
            self.send(Command::Attach(hwnd));
        }
    }

    fn shutdown(&self) {
        if let Some(tx) = self
            .tx
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            let _ = tx.send(Command::Shutdown);
        }
        if let Some(thread) = self
            .thread
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            let _ = thread.join();
        }
    }
}

pub(crate) fn create(events_tx: UnboundedSender<MediaKeyEvent>) -> Box<dyn MediaKeysDriver> {
    let (tx, rx) = mpsc::channel();
    let thread = match thread::Builder::new()
        .name("scd-media-keys".to_owned())
        .spawn(move || worker(rx, events_tx))
    {
        Ok(thread) => thread,
        Err(error) => {
            tracing::warn!(%error, "windows media keys worker failed to start");
            return Box::new(NoopDriver);
        }
    };
    Box::new(WindowsDriver {
        tx: Mutex::new(Some(tx)),
        thread: Mutex::new(Some(thread)),
    })
}

fn worker(rx: mpsc::Receiver<Command>, events_tx: UnboundedSender<MediaKeyEvent>) {
    let mut controls: Option<MediaControls> = None;
    let mut last_metadata: Option<TrackMetadata> = None;
    let mut last_playback: Option<PlaybackState> = None;

    while let Ok(cmd) = rx.recv() {
        match cmd {
            Command::Attach(hwnd) => {
                if let Some(mut previous) = controls.take() {
                    let _ = previous.set_playback(MediaPlayback::Stopped);
                    let _ = previous.detach();
                }
                let config = PlatformConfig {
                    display_name: DISPLAY_NAME,
                    dbus_name: MPRIS_BUS_SUFFIX,
                    hwnd: Some(hwnd as *mut c_void),
                };
                let mut next = match MediaControls::new(config) {
                    Ok(controls) => controls,
                    Err(error) => {
                        tracing::warn!(%error, "windows smtc init failed");
                        continue;
                    }
                };
                let tx = events_tx.clone();
                if let Err(error) = next.attach(move |event| {
                    if let Some(mapped) = map_event(event) {
                        let _ = tx.send(mapped);
                    }
                }) {
                    tracing::warn!(%error, "windows smtc attach failed");
                    continue;
                }
                if let Some(meta) = &last_metadata {
                    apply_metadata(&mut next, meta);
                }
                if let Some(playback) = last_playback {
                    apply_playback(&mut next, playback);
                }
                controls = Some(next);
            }
            Command::Metadata(meta) => {
                if let Some(active) = controls.as_mut() {
                    apply_metadata(active, &meta);
                }
                last_metadata = Some(meta);
            }
            Command::Playback(playback) => {
                if let Some(active) = controls.as_mut() {
                    apply_playback(active, playback);
                }
                last_playback = Some(playback);
            }
            Command::Clear => {
                last_metadata = None;
                last_playback = Some(PlaybackState::Stopped);
                if let Some(active) = controls.as_mut() {
                    apply_clear(active);
                }
            }
            Command::Shutdown => break,
        }
    }

    if let Some(mut active) = controls.take() {
        apply_clear(&mut active);
        let _ = active.detach();
    }
}

fn apply_metadata(controls: &mut MediaControls, meta: &TrackMetadata) {
    let mut safe = meta.clone();
    if safe
        .cover_url
        .as_deref()
        .is_some_and(|u| u.starts_with("http://") || u.starts_with("https://"))
    {
        safe.cover_url = None;
    }
    if let Err(error) = controls.set_metadata(to_souvlaki_metadata(&safe, true)) {
        tracing::warn!(%error, "windows smtc metadata update failed");
    }
}

fn apply_playback(controls: &mut MediaControls, playback: PlaybackState) {
    if let Err(error) = controls.set_playback(to_souvlaki_playback(playback)) {
        tracing::warn!(%error, "windows smtc playback update failed");
    }
}

fn apply_clear(controls: &mut MediaControls) {
    let empty = MediaMetadata {
        title: Some(""),
        artist: Some(""),
        album: Some(""),
        cover_url: None,
        duration: None,
    };
    let _ = controls.set_metadata(empty);
    let _ = controls.set_playback(MediaPlayback::Stopped);
}
