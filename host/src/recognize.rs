use std::sync::Arc;
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use sc_api::Api;
use sc_app::{App, Builder, FileFilter, OpenSpec, PickKind};
use sc_auth::Auth;
use sc_player::Player;
use sc_recognize::{
    AudioCapturePort, CaptureCaps, CaptureError, CaptureSource, CaptureStream,
    ChannelCaptureStream, PcmChunk, Recognize, RecognizeDeps,
};
use sc_rpc::RpcError;
use sc_settings::SettingsHandle;
use sc_store::Store;
use scd_opener::{OpenerError, OpenerHandle, SettingsPage};
use scd_recognize::{AudioCapture, DesktopAudioCapture};
use serde::Deserialize;
use tokio::sync::mpsc;
use ts_rs::TS;

use crate::error::StartError;

const POLL_INTERVAL: Duration = Duration::from_millis(25);
const AUDIO_EXTS: &[&str] = &[
    "mp3", "m4a", "wav", "flac", "ogg", "opus", "aac", "webm", "mp4",
];

#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct RecognizePickFileArgs {
    #[serde(default)]
    #[ts(optional)]
    pub title: Option<String>,
}

pub struct Wiring {
    pub api: Api,
    pub auth: Auth,
    pub player: Player,
    pub settings: SettingsHandle,
    pub opener: OpenerHandle,
}

struct DesktopCapturePort {
    capture: DesktopAudioCapture,
    opener: OpenerHandle,
}

impl AudioCapturePort for DesktopCapturePort {
    fn capabilities(&self) -> CaptureCaps {
        let caps = self.capture.capabilities();
        CaptureCaps {
            mic: caps.mic,
            system_audio: caps.system_audio,
            system_audio_needs_permission: caps.system_audio_needs_permission,
        }
    }

    fn open(&self, source: CaptureSource) -> Result<Box<dyn CaptureStream>, CaptureError> {
        let mapped = match source {
            CaptureSource::System => scd_recognize::CaptureSource::System,
            CaptureSource::Mic => scd_recognize::CaptureSource::Mic,
            CaptureSource::File => return Err(CaptureError::Unavailable),
        };
        let session = self.capture.start(mapped).map_err(map_capture_error)?;
        let (tx, rx) = mpsc::channel(scd_recognize::CHUNK_CHANNEL_CAP);
        std::thread::Builder::new()
            .name("recognize-bridge".into())
            .spawn(move || {
                loop {
                    if tx.is_closed() {
                        break;
                    }
                    match session.chunks.recv_timeout(POLL_INTERVAL) {
                        Ok(chunk) => {
                            let out = PcmChunk {
                                samples: chunk.samples,
                                sample_rate: chunk.sample_rate,
                                channels: chunk.channels,
                            };
                            match tx.try_send(out) {
                                Ok(()) | Err(mpsc::error::TrySendError::Full(_)) => {}
                                Err(mpsc::error::TrySendError::Closed(_)) => break,
                            }
                        }
                        Err(RecvTimeoutError::Timeout) => {}
                        Err(RecvTimeoutError::Disconnected) => break,
                    }
                }
                drop(session);
            })
            .map_err(|err| CaptureError::Other(err.to_string()))?;
        Ok(Box::new(ChannelCaptureStream::new(rx)))
    }

    fn open_settings(&self, kind: CaptureSource) -> Result<(), CaptureError> {
        let page = match kind {
            CaptureSource::System => SettingsPage::AudioCapture,
            CaptureSource::Mic => SettingsPage::Microphone,
            CaptureSource::File => return Ok(()),
        };
        self.opener.open_settings(page).map_err(map_opener_error)
    }
}

fn map_capture_error(err: scd_recognize::CaptureError) -> CaptureError {
    match err {
        scd_recognize::CaptureError::PermissionDenied(_) => CaptureError::PermissionDenied,
        scd_recognize::CaptureError::Unsupported(_) => CaptureError::Unavailable,
        scd_recognize::CaptureError::NoDevice(_) => CaptureError::NoDevice,
        scd_recognize::CaptureError::DeviceLost(msg) | scd_recognize::CaptureError::Other(msg) => {
            CaptureError::Other(msg)
        }
    }
}

fn map_opener_error(err: OpenerError) -> CaptureError {
    match err {
        OpenerError::Unsupported(_) => CaptureError::Unavailable,
        other => CaptureError::Other(other.to_string()),
    }
}

pub fn register(app: &mut Builder, store: &Store, wiring: Wiring) -> Result<Recognize, StartError> {
    let capture: Arc<dyn AudioCapturePort> = Arc::new(DesktopCapturePort {
        capture: DesktopAudioCapture::new(),
        opener: wiring.opener,
    });
    let deps = RecognizeDeps::new(
        wiring.api,
        wiring.auth,
        wiring.player,
        wiring.settings,
        capture,
    );
    let recognize = sc_recognize::register(app, store, deps)?;
    app.method("ui.recognize_pick_file", pick_file);
    Ok(recognize)
}

async fn pick_file(app: App, args: Option<RecognizePickFileArgs>) -> Result<bool, RpcError> {
    let spec = OpenSpec {
        kind: PickKind::File,
        title: args.and_then(|a| a.title),
        filter: Some(FileFilter::new(Some("Audio".to_owned()), AUDIO_EXTS)),
        directory: None,
    };
    let Some(path) = app.ports().picker.open(spec).await?.into_iter().next() else {
        return Ok(false);
    };
    app.state::<Recognize>().start_file(path);
    Ok(true)
}
