use std::num::NonZero;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use rodio::Source;
use sc_audio::Engine as Audio;
use sc_audio::master::Master;
use tokio::runtime::Handle;
use voice_audio::RefTap;
use voice_engine::{Output, Resampled, Stream};

const PUMP_IDLE: Duration = Duration::from_millis(5);
const HUSH_POLL: Duration = Duration::from_millis(20);

struct Spoken {
    samples: Resampled,
    rate: NonZero<u32>,
}

impl Iterator for Spoken {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        self.samples.next()
    }
}

impl Source for Spoken {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> NonZero<u16> {
        NonZero::<u16>::MIN
    }

    fn sample_rate(&self) -> NonZero<u32> {
        self.rate
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

pub struct MasterOutput {
    audio: Audio,
    master: Arc<Master>,
    rt: Handle,
    tap: RefTap,
    pump: Mutex<Option<(Arc<AtomicBool>, JoinHandle<()>)>>,
    hush: Mutex<Arc<AtomicBool>>,
}

impl MasterOutput {
    pub fn new(audio: Audio, rt: Handle, tap: RefTap) -> Self {
        Self {
            master: audio.master(),
            audio,
            rt,
            tap,
            pump: Mutex::new(None),
            hush: Mutex::new(Arc::new(AtomicBool::new(false))),
        }
    }

    fn stop_pump(&self) {
        let running = self
            .pump
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some((stop, thread)) = running {
            stop.store(true, Ordering::Relaxed);
            let _ = thread.join();
        }
    }
}

impl Output for MasterOutput {
    fn duck(&self, level: f32) {
        self.master.set_duck(level);
    }

    fn reference(&self, on: bool) {
        self.stop_pump();
        if !on {
            return;
        }
        let Some(mut reference) = self.master.attach_reference() else {
            return;
        };
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let tap = self.tap.clone();
        let thread = std::thread::Builder::new()
            .name("voice-reference".into())
            .spawn(move || {
                let mut buf = vec![0.0f32; 2048];
                while !flag.load(Ordering::Relaxed) {
                    let n = reference.read(&mut buf);
                    if n == 0 {
                        std::thread::sleep(PUMP_IDLE);
                        continue;
                    }
                    tap.push(&buf[..n], 1, reference.sample_rate());
                }
            });
        if let Ok(thread) = thread {
            *self.pump.lock().unwrap_or_else(PoisonError::into_inner) = Some((stop, thread));
        }
    }

    fn device(&self) -> Option<String> {
        let devices = self.rt.block_on(self.audio.output_devices()).ok()?;
        devices
            .into_iter()
            .find(|device| device.is_active)
            .map(|device| device.name)
    }

    fn speak(&self, stream: Stream) -> Result<Receiver<()>, String> {
        self.hush();
        let rate = self.master.rate().unwrap_or(stream.rate());
        let rate = NonZero::new(rate).ok_or("speech has no sample rate")?;
        let samples = stream.at_rate(rate.get());
        let speech = self.master.speak(Spoken { samples, rate });
        let flag = Arc::new(AtomicBool::new(false));
        *self.hush.lock().unwrap_or_else(PoisonError::into_inner) = flag.clone();
        let (done, ended) = channel();
        std::thread::Builder::new()
            .name("voice-speech".into())
            .spawn(move || {
                loop {
                    match speech.ended().recv_timeout(HUSH_POLL) {
                        Ok(()) | Err(RecvTimeoutError::Disconnected) => break,
                        Err(RecvTimeoutError::Timeout) => {
                            if flag.load(Ordering::Relaxed) {
                                speech.stop();
                            }
                        }
                    }
                }
                let _ = done.send(());
            })
            .map_err(|e| e.to_string())?;
        Ok(ended)
    }

    fn hush(&self) {
        self.hush
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .store(true, Ordering::Relaxed);
    }
}
