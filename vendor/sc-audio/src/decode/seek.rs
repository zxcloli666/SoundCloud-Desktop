use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rodio::Source;
use rodio::source::SeekError;

use crate::types::{ChannelCount, SampleRate};

struct Order {
    pos: Duration,
    reply: Sender<Result<(), SeekError>>,
}

struct Slot {
    order: Mutex<Option<Order>>,
    pending: AtomicBool,
    alive: AtomicBool,
    held: AtomicBool,
    seek_gen: AtomicU64,
}

impl Slot {
    fn close(&self) {
        let mut guard = self.order.lock().unwrap();
        self.alive.store(false, Ordering::Release);
        self.pending.store(false, Ordering::Release);
        let _ = guard.take();
    }
}

#[derive(Clone)]
pub struct SeekControl {
    slot: Arc<Slot>,
}

#[derive(Clone)]
pub struct TransportState {
    slot: Arc<Slot>,
}

impl TransportState {
    pub fn is_paused(&self) -> bool {
        self.slot.held.load(Ordering::Acquire)
    }

    pub fn seek_gen(&self) -> u64 {
        self.slot.seek_gen.load(Ordering::Acquire)
    }
}

pub enum InPlaceSeek {
    Done(Result<(), SeekError>),
    Unavailable,
}

impl SeekControl {
    pub fn transport(&self) -> TransportState {
        TransportState {
            slot: Arc::clone(&self.slot),
        }
    }

    pub fn cancel(&self) {
        self.slot.pending.store(false, Ordering::Release);
        let _ = self.slot.order.lock().unwrap().take();
    }

    pub fn hold(&self) {
        let mut guard = self.slot.order.lock().unwrap();
        self.slot.held.store(true, Ordering::Release);
        self.slot.pending.store(false, Ordering::Release);
        let _ = guard.take();
    }

    pub fn release(&self) {
        let _guard = self.slot.order.lock().unwrap();
        self.slot.held.store(false, Ordering::Release);
    }

    pub fn try_seek(&self, pos: Duration) -> InPlaceSeek {
        let rx = {
            let mut guard = self.slot.order.lock().unwrap();
            if !self.slot.alive.load(Ordering::Acquire) || self.slot.held.load(Ordering::Acquire) {
                return InPlaceSeek::Unavailable;
            }
            let (tx, rx) = mpsc::channel();
            *guard = Some(Order { pos, reply: tx });
            self.slot.pending.store(true, Ordering::Release);
            rx
        };
        match rx.recv() {
            Ok(res) => InPlaceSeek::Done(res),
            Err(_) => InPlaceSeek::Unavailable,
        }
    }
}

pub struct SeekSource<S> {
    source: S,
    slot: Arc<Slot>,
    channels: usize,
    channel: usize,
}

pub struct MixerGuard<S> {
    source: S,
    slot: Arc<Slot>,
}

impl<S: Source<Item = f32>> SeekSource<S> {
    pub fn wrap<M>(source: S, mixer_output: M) -> (Self, MixerGuard<M>, SeekControl) {
        let channels = source.channels().get() as usize;
        let slot = Arc::new(Slot {
            order: Mutex::new(None),
            pending: AtomicBool::new(false),
            alive: AtomicBool::new(true),
            held: AtomicBool::new(false),
            seek_gen: AtomicU64::new(0),
        });
        (
            Self {
                source,
                slot: Arc::clone(&slot),
                channels,
                channel: 0,
            },
            MixerGuard {
                source: mixer_output,
                slot: Arc::clone(&slot),
            },
            SeekControl { slot },
        )
    }
}

impl<S> Drop for SeekSource<S> {
    fn drop(&mut self) {
        self.slot.close();
    }
}

impl<S> Drop for MixerGuard<S> {
    fn drop(&mut self) {
        self.slot.close();
    }
}

impl<S: Source<Item = f32>> Iterator for SeekSource<S> {
    type Item = f32;

    #[inline]
    fn next(&mut self) -> Option<f32> {
        if self.channel == 0 && self.slot.pending.load(Ordering::Acquire) {
            let order = {
                let mut guard = self.slot.order.lock().unwrap();
                self.slot.pending.store(false, Ordering::Relaxed);
                guard.take()
            };
            if let Some(order) = order {
                let res = self.source.try_seek(order.pos);
                if res.is_ok() {
                    self.slot.seek_gen.fetch_add(1, Ordering::Release);
                }
                let _ = order.reply.send(res);
            }
        }
        let sample = self.source.next()?;
        self.channel += 1;
        if self.channel >= self.channels {
            self.channel = 0;
        }
        Some(sample)
    }
}

impl<S: Source<Item = f32>> Source for SeekSource<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.source.current_span_len()
    }

    fn channels(&self) -> ChannelCount {
        self.source.channels()
    }

    fn sample_rate(&self) -> SampleRate {
        self.source.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.source.total_duration()
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.source.try_seek(pos)
    }
}

impl<S: Source<Item = f32>> Iterator for MixerGuard<S> {
    type Item = f32;

    #[inline]
    fn next(&mut self) -> Option<f32> {
        self.source.next()
    }
}

impl<S: Source<Item = f32>> Source for MixerGuard<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.source.current_span_len()
    }

    fn channels(&self) -> ChannelCount {
        self.source.channels()
    }

    fn sample_rate(&self) -> SampleRate {
        self.source.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.source.total_duration()
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.source.try_seek(pos)
    }
}
