use std::path::PathBuf;
use std::sync::Mutex;

use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use sc_cache::{ExportJob, Transcoder, TranscoderState};
use tokio::sync::watch;

use crate::{acquire, export, m4a, probe};

pub struct FfmpegTranscoder {
    install_dir: PathBuf,
    state: watch::Sender<TranscoderState>,
    ffmpeg: Mutex<Option<PathBuf>>,
}

impl FfmpegTranscoder {
    pub fn new(install_dir: PathBuf) -> Self {
        let initial = if cfg!(target_os = "android") {
            // Android builds do not ship or download an external ffmpeg binary.
            TranscoderState::Unavailable
        } else {
            TranscoderState::Preparing
        };
        Self {
            install_dir,
            state: watch::Sender::new(initial),
            ffmpeg: Mutex::new(None),
        }
    }

    pub async fn acquire(&self) {
        self.state.send_replace(TranscoderState::Preparing);
        match acquire::acquire(&self.install_dir).await {
            Some(path) => {
                tracing::info!("ffmpeg ready: {}", path.display());
                *self.slot() = Some(path);
                self.state.send_replace(TranscoderState::Ready);
            }
            None => {
                tracing::warn!("ffmpeg unavailable, transcoding disabled");
                *self.slot() = None;
                self.state.send_replace(TranscoderState::Unavailable);
            }
        }
    }

    fn slot(&self) -> std::sync::MutexGuard<'_, Option<PathBuf>> {
        self.ffmpeg
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn path(&self) -> Option<PathBuf> {
        self.slot().clone()
    }
}

const UNAVAILABLE: &str = "ffmpeg is not available";

impl Transcoder for FfmpegTranscoder {
    fn state(&self) -> watch::Receiver<TranscoderState> {
        self.state.subscribe()
    }

    fn mp3_supported(&self) -> BoxFuture<'static, bool> {
        let ffmpeg = self.path();
        async move {
            match ffmpeg {
                Some(ffmpeg) => probe::has_mp3_encoder(&ffmpeg).await,
                None => false,
            }
        }
        .boxed()
    }

    fn to_m4a(&self, input: PathBuf, dest: PathBuf) -> BoxFuture<'static, Result<(), String>> {
        let ffmpeg = self.path();
        async move {
            let ffmpeg = ffmpeg.ok_or(UNAVAILABLE)?;
            m4a::to_m4a(&ffmpeg, &input, &dest).await
        }
        .boxed()
    }

    fn probe_duration_ms(&self, path: PathBuf) -> BoxFuture<'static, Option<u64>> {
        let ffmpeg = self.path();
        async move { probe::duration_ms(&ffmpeg?, &path).await }.boxed()
    }

    fn export(&self, job: ExportJob) -> BoxFuture<'static, Result<(), String>> {
        let ffmpeg = self.path();
        async move {
            let ffmpeg = ffmpeg.ok_or(UNAVAILABLE)?;
            export::export(&ffmpeg, job).await
        }
        .boxed()
    }
}
