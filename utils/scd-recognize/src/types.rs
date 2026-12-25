use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::thread::JoinHandle;

use serde::{Deserialize, Serialize};

pub const CHUNK_CHANNEL_CAP: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureSource {
    Mic,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CaptureCaps {
    pub mic: bool,
    pub system_audio: bool,
    pub system_audio_needs_permission: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PcmChunk {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub channels: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureError {
    PermissionDenied(CaptureSource),
    Unsupported(CaptureSource),
    NoDevice(CaptureSource),
    DeviceLost(String),
    Other(String),
}

impl fmt::Display for CaptureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PermissionDenied(CaptureSource::Mic) => {
                f.write_str("microphone permission denied")
            }
            Self::PermissionDenied(CaptureSource::System) => {
                f.write_str("system audio permission denied")
            }
            Self::Unsupported(CaptureSource::Mic) => {
                f.write_str("microphone capture is not supported")
            }
            Self::Unsupported(CaptureSource::System) => {
                f.write_str("system audio capture is not supported on this platform")
            }
            Self::NoDevice(CaptureSource::Mic) => f.write_str("no default input device"),
            Self::NoDevice(CaptureSource::System) => f.write_str("no default output device"),
            Self::DeviceLost(detail) | Self::Other(detail) => f.write_str(detail),
        }
    }
}

impl std::error::Error for CaptureError {}

#[cfg(target_os = "macos")]
pub trait CaptureStop: Send {}

#[cfg(target_os = "macos")]
impl<T: Send> CaptureStop for T {}

pub struct CaptureSession {
    pub chunks: Receiver<PcmChunk>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
    #[cfg(target_os = "macos")]
    guard: Option<Box<dyn CaptureStop>>,
}

impl CaptureSession {
    pub(crate) fn from_worker(
        chunks: Receiver<PcmChunk>,
        stop: Arc<AtomicBool>,
        worker: JoinHandle<()>,
    ) -> Self {
        Self {
            chunks,
            stop,
            worker: Some(worker),
            #[cfg(target_os = "macos")]
            guard: None,
        }
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn from_guard(
        chunks: Receiver<PcmChunk>,
        stop: Arc<AtomicBool>,
        guard: Box<dyn CaptureStop>,
    ) -> Self {
        Self {
            chunks,
            stop,
            worker: None,
            guard: Some(guard),
        }
    }

    pub fn stop(self) {}
}

impl Drop for CaptureSession {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        #[cfg(target_os = "macos")]
        drop(self.guard.take());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

pub trait AudioCapture: Send + Sync {
    fn capabilities(&self) -> CaptureCaps;
    fn start(&self, source: CaptureSource) -> Result<CaptureSession, CaptureError>;
}
