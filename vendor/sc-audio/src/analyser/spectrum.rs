use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use tokio::sync::broadcast;

use super::{AnalyserBuffer, FFT_SIZE};
use sc_dsp::analyser::{Bands, NUM_BINS};

const FRAME_INTERVAL: Duration = Duration::from_millis(33);
const SILENT_POLLS_BEFORE_ZEROS: u32 = 4;
const BACKLOG: usize = 4;

pub type Frame = Arc<[f32]>;

pub struct Spectrum {
    buffer: Arc<AnalyserBuffer>,
    frames: broadcast::Sender<Frame>,
    running: Mutex<bool>,
}

impl Spectrum {
    pub fn new(buffer: Arc<AnalyserBuffer>) -> Arc<Self> {
        Arc::new(Self {
            buffer,
            frames: broadcast::channel(BACKLOG).0,
            running: Mutex::new(false),
        })
    }

    pub fn subscribe(self: &Arc<Self>) -> broadcast::Receiver<Frame> {
        let mut running = self.running.lock().unwrap();
        let receiver = self.frames.subscribe();
        if !*running {
            *running = true;
            self.buffer.samples.lock().unwrap().clear();
            self.buffer.enabled.store(true, Ordering::Relaxed);
            let weak = Arc::downgrade(self);
            let spawned = std::thread::Builder::new()
                .name("audio-fft".into())
                .spawn(move || run(weak));
            if spawned.is_err() {
                *running = false;
                self.buffer.enabled.store(false, Ordering::Relaxed);
            }
        }
        receiver
    }

    fn listeners_left(&self) -> bool {
        if self.frames.receiver_count() > 0 {
            return true;
        }
        let mut running = self.running.lock().unwrap();
        if self.frames.receiver_count() > 0 {
            return true;
        }
        *running = false;
        self.buffer.enabled.store(false, Ordering::Relaxed);
        self.buffer.samples.lock().unwrap().clear();
        false
    }

    fn latest(&self) -> Option<Vec<f32>> {
        let queue = self.buffer.samples.lock().unwrap();
        let start = queue.len().checked_sub(FFT_SIZE)?;
        Some(queue.iter().skip(start).copied().collect())
    }

    fn send(&self, frame: Vec<f32>) {
        self.frames.send(frame.into()).ok();
    }
}

fn run(weak: Weak<Spectrum>) {
    let mut bands = Bands::new();
    let mut quiet_polls = 0u32;
    let mut zeros_sent = true;
    let mut previous = Vec::new();

    loop {
        std::thread::sleep(FRAME_INTERVAL);
        let Some(spectrum) = weak.upgrade() else {
            return;
        };
        if !spectrum.listeners_left() {
            return;
        }

        let fresh = spectrum.latest().filter(|samples| *samples != previous);
        let Some(samples) = fresh else {
            quiet_polls = quiet_polls.saturating_add(1);
            if !zeros_sent && quiet_polls >= SILENT_POLLS_BEFORE_ZEROS {
                spectrum.send(vec![0.0; NUM_BINS]);
                zeros_sent = true;
            }
            continue;
        };

        previous.clone_from(&samples);
        if Bands::is_silent(&samples) {
            quiet_polls = quiet_polls.saturating_add(1);
            if !zeros_sent {
                spectrum.send(vec![0.0; NUM_BINS]);
                zeros_sent = true;
            }
            continue;
        }
        quiet_polls = 0;

        let rate = spectrum.buffer.sample_rate.load(Ordering::Relaxed) as f32;
        spectrum.send(bands.frame(&samples, rate));
        zeros_sent = false;
    }
}
