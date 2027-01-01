use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use rodio::Source;
use rodio::source::SeekError;

use super::buffered::{RingState, Shared};
use crate::types::frames_in;

const PREROLL: Duration = Duration::from_millis(100);

pub(super) fn seek_with_preroll(
    source: &mut (dyn Source<Item = f32> + Send),
    pos: Duration,
    cancel: &AtomicBool,
) -> Result<(), SeekError> {
    let sr = source.sample_rate();
    let ch = source.channels().get() as usize;
    let preroll = pos.min(PREROLL);
    if !preroll.is_zero() && source.try_seek(pos - preroll).is_ok() {
        let skip = frames_in(preroll, sr) * ch;
        for index in 0..skip {
            if index & 0xFF == 0 && cancel.load(Ordering::Acquire) {
                return Ok(());
            }
            if source.next().is_none() {
                break;
            }
        }
        return Ok(());
    }
    source.try_seek(pos)
}

fn maybe_clear_underrun(state: &mut RingState, shared: &Shared, resume_samples: usize) {
    if state.underrun
        && (state.buffered_samples >= resume_samples || (state.eof && state.pending_seek.is_none()))
    {
        state.underrun = false;
        shared.buffering.store(false, Ordering::Release);
    }
}

pub(super) fn decode_loop(
    mut inner: Box<dyn Source<Item = f32> + Send>,
    shared: Arc<Shared>,
    chunk_samples: usize,
    cap_samples: usize,
    resume_samples: usize,
) {
    loop {
        if shared.shutdown.load(Ordering::Acquire) {
            return;
        }
        let epoch = {
            let mut state = shared.state.lock().unwrap();
            if let Some(seek_pos) = state.pending_seek.take() {
                shared.cancel.store(false, Ordering::Release);
                *shared.io_error.lock().unwrap() = None;
                state.eof = false;
                state.failed = false;
                state.chunks.clear();
                state.buffered_samples = 0;
                drop(state);

                let result = seek_with_preroll(inner.as_mut(), seek_pos, &shared.cancel);
                if shared.shutdown.load(Ordering::Acquire) {
                    return;
                }
                let mut state = shared.state.lock().unwrap();
                if state.pending_seek.is_some() {
                    continue;
                }
                if let Err(error) = result {
                    if shared.cancel.load(Ordering::Acquire) {
                        continue;
                    }
                    let message = shared
                        .io_error
                        .lock()
                        .unwrap()
                        .take()
                        .unwrap_or_else(|| error.to_string());
                    *shared.stream_error.lock().unwrap() = Some(message);
                    state.failed = true;
                    state.eof = true;
                    maybe_clear_underrun(&mut state, &shared, resume_samples);
                    shared.can_consume.notify_all();
                }
                continue;
            }
            if state.eof {
                let _state = shared
                    .can_produce
                    .wait_while(state, |s| {
                        s.eof
                            && s.pending_seek.is_none()
                            && !shared.shutdown.load(Ordering::Acquire)
                    })
                    .unwrap();
                continue;
            }
            if state.buffered_samples >= cap_samples {
                let _state = shared
                    .can_produce
                    .wait_while(state, |s| {
                        s.buffered_samples >= cap_samples
                            && s.pending_seek.is_none()
                            && !shared.shutdown.load(Ordering::Acquire)
                    })
                    .unwrap();
                continue;
            }
            state.seek_epoch
        };

        let mut chunk = Vec::with_capacity(chunk_samples);
        let mut hit_none = false;
        for _ in 0..chunk_samples {
            if shared.cancel.load(Ordering::Acquire) || shared.shutdown.load(Ordering::Acquire) {
                break;
            }
            match inner.next() {
                Some(sample) => chunk.push(sample),
                None => {
                    hit_none = true;
                    break;
                }
            }
        }

        if shared.shutdown.load(Ordering::Acquire) {
            return;
        }
        let mut state = shared.state.lock().unwrap();
        if state.seek_epoch != epoch || state.pending_seek.is_some() {
            continue;
        }
        if !chunk.is_empty() {
            state.buffered_samples += chunk.len();
            state.chunks.push_back(chunk);
        }
        if hit_none {
            if let Some(message) = shared.io_error.lock().unwrap().take() {
                *shared.stream_error.lock().unwrap() = Some(message);
                state.failed = true;
                state.eof = true;
            } else if !shared.cancel.load(Ordering::Acquire) {
                state.eof = true;
            }
        }
        maybe_clear_underrun(&mut state, &shared, resume_samples);
        shared.can_consume.notify_all();
    }
}
