use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use rodio::Source;

use super::open_source;
use super::resample::ResampleSource;
use crate::clock::OutputFormat;

pub const MONO_16K_RATE: u32 = 16_000;
const CANCEL_CHECK_STRIDE: usize = 4_096;

#[derive(Debug)]
pub enum DecodeMonoError {
    Read { path: String, message: String },
    Decode(String),
    TooLong,
    Cancelled,
}

impl std::fmt::Display for DecodeMonoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Read { path, message } => write!(f, "read {path}: {message}"),
            Self::Decode(msg) => f.write_str(msg),
            Self::TooLong => f.write_str("audio exceeds maximum duration"),
            Self::Cancelled => f.write_str("decode cancelled"),
        }
    }
}

impl std::error::Error for DecodeMonoError {}

struct MonoMix<S> {
    inner: S,
    channels: usize,
}

impl<S: Source<Item = f32>> MonoMix<S> {
    fn new(inner: S) -> Self {
        let channels = usize::from(inner.channels().get().max(1));
        Self { inner, channels }
    }
}

impl<S: Source<Item = f32>> Iterator for MonoMix<S> {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.channels == 1 {
            return self.inner.next();
        }
        let first = self.inner.next()?;
        let mut sum = first;
        let mut count = 1usize;
        for _ in 1..self.channels {
            let Some(sample) = self.inner.next() else {
                break;
            };
            sum += sample;
            count += 1;
        }
        Some(sum / count as f32)
    }
}

impl<S: Source<Item = f32>> Source for MonoMix<S> {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> rodio::ChannelCount {
        rodio::ChannelCount::new(1).expect("non-zero")
    }

    fn sample_rate(&self) -> rodio::SampleRate {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }
}

pub fn decode_mono_16k(
    path: &Path,
    max_samples: Option<usize>,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<f32>, DecodeMonoError> {
    if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
        return Err(DecodeMonoError::Cancelled);
    }
    let bytes = fs::read(path).map_err(|error| DecodeMonoError::Read {
        path: path.display().to_string(),
        message: error.to_string(),
    })?;
    decode_mono_16k_bytes(Arc::from(bytes), max_samples, cancel)
}

pub fn decode_mono_16k_bytes(
    bytes: Arc<[u8]>,
    max_samples: Option<usize>,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<f32>, DecodeMonoError> {
    if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
        return Err(DecodeMonoError::Cancelled);
    }
    let source = open_source(&bytes).map_err(|error| DecodeMonoError::Decode(error.to_string()))?;
    let expected = source
        .total_duration()
        .map(|duration| (duration.as_secs_f64() * f64::from(MONO_16K_RATE)).ceil() as usize);
    if let (Some(limit), Some(expected)) = (max_samples, expected)
        && expected > limit + MONO_16K_RATE as usize
    {
        return Err(DecodeMonoError::TooLong);
    }
    let mono = MonoMix::new(source);
    let format = OutputFormat {
        sample_rate: MONO_16K_RATE,
        channels: 1,
    };
    let speed = Arc::new(AtomicU64::new(1.0f64.to_bits()));
    let resampled = ResampleSource::new(mono, format, speed, None);
    let initial = expected
        .map(|n| max_samples.map_or(n, |limit| n.min(limit)))
        .unwrap_or(0)
        .min(16 * 60 * MONO_16K_RATE as usize);
    let mut out = Vec::with_capacity(initial);
    for (idx, sample) in resampled.enumerate() {
        if idx % CANCEL_CHECK_STRIDE == 0 && cancel.is_some_and(|flag| flag.load(Ordering::Relaxed))
        {
            return Err(DecodeMonoError::Cancelled);
        }
        if let Some(limit) = max_samples
            && out.len() >= limit
        {
            return Err(DecodeMonoError::TooLong);
        }
        out.push(if sample.is_finite() { sample } else { 0.0 });
    }
    if out.is_empty() {
        return Err(DecodeMonoError::Decode("no audio samples decoded".into()));
    }
    Ok(out)
}

pub fn decode_mono_16k_head(
    path: &Path,
    max_samples: usize,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<f32>, DecodeMonoError> {
    if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
        return Err(DecodeMonoError::Cancelled);
    }
    let bytes = fs::read(path).map_err(|error| DecodeMonoError::Read {
        path: path.display().to_string(),
        message: error.to_string(),
    })?;
    decode_mono_16k_head_bytes(Arc::from(bytes), max_samples, cancel)
}

pub fn decode_mono_16k_head_bytes(
    bytes: Arc<[u8]>,
    max_samples: usize,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<f32>, DecodeMonoError> {
    if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
        return Err(DecodeMonoError::Cancelled);
    }
    let source = open_source(&bytes).map_err(|error| DecodeMonoError::Decode(error.to_string()))?;
    let mono = MonoMix::new(source);
    let format = OutputFormat {
        sample_rate: MONO_16K_RATE,
        channels: 1,
    };
    let speed = Arc::new(AtomicU64::new(1.0f64.to_bits()));
    let resampled = ResampleSource::new(mono, format, speed, None);
    let initial = max_samples.min(16 * 60 * MONO_16K_RATE as usize);
    let mut out = Vec::with_capacity(initial);
    for (idx, sample) in resampled.enumerate() {
        if idx % CANCEL_CHECK_STRIDE == 0 && cancel.is_some_and(|flag| flag.load(Ordering::Relaxed))
        {
            return Err(DecodeMonoError::Cancelled);
        }
        if out.len() >= max_samples {
            break;
        }
        out.push(if sample.is_finite() { sample } else { 0.0 });
    }
    if out.is_empty() {
        return Err(DecodeMonoError::Decode("no audio samples decoded".into()));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "mono16k_tests.rs"]
mod tests;
