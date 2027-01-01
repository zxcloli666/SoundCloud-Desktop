use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use rodio::Source;
use rodio::source::SeekError;

use super::player::StartAt;
use super::stream::{ByteStream, open_stream_source};
use super::stream_worker::{decode_loop, seek_with_preroll};
use crate::error::Error;
use crate::types::{ChannelCount, SampleRate, frames_in};

const CHUNK_TARGET_SAMPLES: usize = 2048;
const PREBUFFER: Duration = Duration::from_millis(150);
const RESUME_BUFFER: Duration = Duration::from_millis(100);
const WAIT_SLICE: Duration = Duration::from_millis(50);

pub(super) struct RingState {
    pub(super) chunks: VecDeque<Vec<f32>>,
    pub(super) buffered_samples: usize,
    pub(super) eof: bool,
    pub(super) failed: bool,
    pub(super) underrun: bool,
    pub(super) pending_seek: Option<Duration>,
    pub(super) seek_epoch: u64,
}

pub(super) struct Shared {
    pub(super) state: Mutex<RingState>,
    pub(super) can_produce: Condvar,
    pub(super) can_consume: Condvar,
    pub(super) buffering: Arc<AtomicBool>,
    pub(super) cancel: Arc<AtomicBool>,
    pub(super) shutdown: AtomicBool,
    pub(super) stream_error: Mutex<Option<String>>,
    pub(super) io_error: Arc<Mutex<Option<String>>>,
}

impl Shared {
    pub(super) fn shutdown(&self) {
        self.shutdown.store(true, Ordering::Release);
        self.cancel.store(true, Ordering::Release);
        let _guard = self.state.lock().unwrap();
        self.can_produce.notify_all();
        self.can_consume.notify_all();
    }
}

#[derive(Clone)]
pub struct StreamHandle {
    shared: Arc<Shared>,
}

impl StreamHandle {
    pub fn buffering_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.shared.buffering)
    }

    pub fn is_buffering(&self) -> bool {
        self.shared.buffering.load(Ordering::Acquire)
    }

    pub fn take_error(&self) -> Option<String> {
        self.shared.stream_error.lock().unwrap().take()
    }

    pub fn shutdown(&self) {
        self.shared.shutdown();
    }
}

pub(super) struct BufferedStreamSource {
    shared: Arc<Shared>,
    channels: ChannelCount,
    sample_rate: SampleRate,
    total_duration: Option<Duration>,
    seekable: bool,
    staging: Vec<f32>,
    staging_pos: usize,
}

impl BufferedStreamSource {
    pub(super) fn open(
        stream: Arc<dyn ByteStream>,
        start_at: StartAt,
        cancel: Arc<AtomicBool>,
    ) -> Result<(Self, StreamHandle, bool), Error> {
        let io_error = Arc::new(Mutex::new(None));
        let mut inner = open_stream_source(stream.clone(), cancel.clone(), io_error.clone())?;
        let channels = inner.channels();
        let sample_rate = inner.sample_rate();
        let total_duration = inner
            .total_duration()
            .or_else(|| stream.expected_duration());
        let seekable = stream.supports_range() && stream.total_len().is_some();

        let seeked = apply_initial_seek(&mut inner, &stream, start_at, &cancel, &io_error)?;

        let ch = channels.get() as usize;
        let chunk_samples = (CHUNK_TARGET_SAMPLES / ch).max(1) * ch;
        let cap_samples = ((sample_rate.get() as usize * ch * 5) / 2).max(chunk_samples * 4);
        let prebuffer_samples = (frames_in(PREBUFFER, sample_rate) * ch).max(chunk_samples);
        let resume_samples = (frames_in(RESUME_BUFFER, sample_rate) * ch)
            .max(chunk_samples)
            .min(cap_samples / 2);

        let shared = Arc::new(Shared {
            state: Mutex::new(RingState {
                chunks: VecDeque::new(),
                buffered_samples: 0,
                eof: false,
                failed: false,
                underrun: false,
                pending_seek: None,
                seek_epoch: 0,
            }),
            can_produce: Condvar::new(),
            can_consume: Condvar::new(),
            buffering: Arc::new(AtomicBool::new(false)),
            cancel: cancel.clone(),
            shutdown: AtomicBool::new(false),
            stream_error: Mutex::new(None),
            io_error,
        });

        let thread_shared = Arc::clone(&shared);
        std::thread::Builder::new()
            .name("audio-stream-decode".into())
            .spawn(move || {
                decode_loop(
                    inner,
                    thread_shared,
                    chunk_samples,
                    cap_samples,
                    resume_samples,
                );
            })
            .map_err(|error| Error::Task(error.to_string()))?;

        wait_prebuffer(&shared, &cancel, prebuffer_samples)?;

        let handle = StreamHandle {
            shared: Arc::clone(&shared),
        };
        let source = Self {
            shared,
            channels,
            sample_rate,
            total_duration,
            seekable,
            staging: Vec::new(),
            staging_pos: 0,
        };
        Ok((source, handle, seeked))
    }
}

fn apply_initial_seek(
    inner: &mut Box<dyn Source<Item = f32> + Send>,
    stream: &Arc<dyn ByteStream>,
    start_at: StartAt,
    cancel: &Arc<AtomicBool>,
    io_error: &Arc<Mutex<Option<String>>>,
) -> Result<bool, Error> {
    match start_at {
        StartAt::Zero => Ok(false),
        StartAt::Required(pos) if pos.is_zero() => Ok(false),
        StartAt::BestEffort(pos) if pos.is_zero() => Ok(false),
        StartAt::Required(pos) => {
            seek_with_preroll(inner.as_mut(), pos, cancel).map_err(|error| {
                if cancel.load(Ordering::Acquire) {
                    Error::Superseded
                } else {
                    Error::Seek {
                        position: pos.as_secs_f64(),
                        message: error.to_string(),
                    }
                }
            })?;
            if cancel.load(Ordering::Acquire) {
                return Err(Error::Superseded);
            }
            Ok(true)
        }
        StartAt::BestEffort(pos) => match seek_with_preroll(inner.as_mut(), pos, cancel) {
            Ok(()) => {
                if cancel.load(Ordering::Acquire) {
                    return Err(Error::Superseded);
                }
                Ok(true)
            }
            Err(_) => {
                if cancel.load(Ordering::Acquire) {
                    return Err(Error::Superseded);
                }
                *io_error.lock().unwrap() = None;
                *inner = open_stream_source(stream.clone(), cancel.clone(), io_error.clone())?;
                Ok(false)
            }
        },
    }
}

fn wait_prebuffer(
    shared: &Shared,
    cancel: &AtomicBool,
    prebuffer_samples: usize,
) -> Result<(), Error> {
    let mut state = shared.state.lock().unwrap();
    while state.buffered_samples < prebuffer_samples
        && !state.eof
        && !state.failed
        && !shared.shutdown.load(Ordering::Acquire)
        && !cancel.load(Ordering::Acquire)
    {
        let (guard, _) = shared.can_consume.wait_timeout(state, WAIT_SLICE).unwrap();
        state = guard;
    }
    if cancel.load(Ordering::Acquire) || shared.shutdown.load(Ordering::Acquire) {
        drop(state);
        shared.shutdown();
        return Err(Error::Superseded);
    }
    if state.failed {
        drop(state);
        let message = shared
            .stream_error
            .lock()
            .unwrap()
            .take()
            .unwrap_or_else(|| "stream decode failed".into());
        shared.shutdown();
        return Err(Error::Decode(message));
    }
    Ok(())
}

impl Drop for BufferedStreamSource {
    fn drop(&mut self) {
        self.shared.shutdown();
    }
}

impl Iterator for BufferedStreamSource {
    type Item = f32;

    #[inline]
    fn next(&mut self) -> Option<f32> {
        if self.staging_pos < self.staging.len() {
            let sample = self.staging[self.staging_pos];
            self.staging_pos += 1;
            return Some(sample);
        }

        let mut state = self.shared.state.lock().unwrap();
        if state.underrun {
            return Some(0.0);
        }
        if let Some(chunk) = state.chunks.pop_front() {
            state.buffered_samples = state.buffered_samples.saturating_sub(chunk.len());
            self.shared.can_produce.notify_one();
            drop(state);
            self.staging = chunk;
            self.staging_pos = 1;
            return Some(self.staging[0]);
        }
        if state.eof && state.pending_seek.is_none() {
            return None;
        }
        state.underrun = true;
        self.shared.buffering.store(true, Ordering::Release);
        Some(0.0)
    }
}

impl Source for BufferedStreamSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        self.channels
    }

    fn sample_rate(&self) -> SampleRate {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        self.total_duration
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        if !self.seekable {
            return Err(SeekError::NotSupported {
                underlying_source: "non-seekable byte stream",
            });
        }
        self.staging.clear();
        self.staging_pos = 0;

        let mut state = self.shared.state.lock().unwrap();
        state.chunks.clear();
        state.buffered_samples = 0;
        state.eof = false;
        state.failed = false;
        state.underrun = true;
        state.pending_seek = Some(pos);
        state.seek_epoch = state.seek_epoch.wrapping_add(1);
        self.shared.cancel.store(true, Ordering::Release);
        self.shared.buffering.store(true, Ordering::Release);
        self.shared.can_produce.notify_all();
        Ok(())
    }
}
