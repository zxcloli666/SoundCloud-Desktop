use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use voice_audio::source::{Msg, OpenFn, SourceCtx};
use voice_audio::{Device, DeviceList, Transport};
use voice_engine::{Ask, Clip, Output, Said, Server, Sink, Stream, Voice};

#[derive(Clone, Default)]
pub struct Calls(pub Arc<Mutex<Vec<String>>>);

impl Calls {
    pub fn list(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }

    fn push(&self, call: String) {
        self.0.lock().unwrap().push(call);
    }
}

pub struct FakeOutput {
    pub calls: Calls,
    pub hushed: Mutex<Arc<AtomicBool>>,
}

impl Output for FakeOutput {
    fn duck(&self, level: f32) {
        self.calls.push(format!("duck {level:.2}"));
    }

    fn reference(&self, on: bool) {
        self.calls.push(format!("reference {on}"));
    }

    fn device(&self) -> Option<String> {
        None
    }

    fn speak(&self, stream: Stream) -> Result<Receiver<()>, String> {
        let calls = self.calls.clone();
        let hushed = Arc::new(AtomicBool::new(false));
        let previous = std::mem::replace(&mut *self.hushed.lock().unwrap(), hushed.clone());
        previous.store(true, Ordering::Relaxed);
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let mut stream = stream;
            let rate = stream.rate();
            let started = Instant::now();
            let mut count = 0;
            while !hushed.load(Ordering::Relaxed) {
                let due = (started.elapsed().as_secs_f64() * rate as f64) as usize;
                let wanted = due.saturating_sub(count);
                let played: Vec<f32> = stream.by_ref().take(wanted).collect();
                count += played.len();
                if played.len() < wanted {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            calls.push(format!("speak {count} at {rate}"));
            let _ = tx.send(());
        });
        Ok(rx)
    }

    fn hush(&self) {
        self.calls.push("hush".into());
        self.hushed.lock().unwrap().store(true, Ordering::Relaxed);
    }
}

pub struct Tone(pub usize);

impl Voice for Tone {
    fn rate(&self) -> u32 {
        24_000
    }

    fn say(&mut self, _: &str, sink: &mut dyn Sink) -> Result<(), String> {
        for _ in 0..self.0 {
            if !sink.wanted() {
                return Ok(());
            }
            sink.audio(vec![0.25; 2400]);
            std::thread::sleep(Duration::from_millis(100));
        }
        Ok(())
    }
}

pub struct Served(pub Clip);

impl Server for Served {
    fn say(&self, _: &Ask, _: &dyn Fn() -> bool) -> Result<Said, String> {
        Ok(Said {
            clip: Clip {
                samples: self.0.samples.clone(),
                rate: self.0.rate,
            },
            revision: None,
        })
    }
}

pub fn silent() -> OpenFn {
    Arc::new(|ctx: SourceCtx| {
        let _ = ctx.ready.send(Ok(()));
        while !ctx.stop.load(Ordering::Relaxed) {
            let _ = ctx.out.send(Msg::Chunk {
                input: ctx.input,
                samples: vec![0.0; 160],
                rate: 16_000,
            });
            std::thread::sleep(Duration::from_millis(10));
        }
    })
}

pub fn feeding(samples: Vec<f32>, rate: u32) -> OpenFn {
    Arc::new(move |ctx: SourceCtx| {
        let _ = ctx.ready.send(Ok(()));
        let started = Instant::now();
        let per = rate as usize / 100;
        let mut all = samples.clone();
        all.extend(std::iter::repeat_n(0.0, rate as usize * 12));
        for (at, chunk) in all.chunks(per).enumerate() {
            if ctx.stop.load(Ordering::Relaxed) {
                return;
            }
            let due = started + Duration::from_millis(10) * at as u32;
            std::thread::sleep(due.saturating_duration_since(Instant::now()));
            let _ = ctx.out.send(Msg::Chunk {
                input: ctx.input,
                samples: chunk.to_vec(),
                rate,
            });
        }
        while !ctx.stop.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(5));
        }
    })
}

pub fn one_device() -> DeviceList {
    DeviceList {
        inputs: vec![Device {
            id: "mic".into(),
            name: "Built-in Microphone".into(),
            transport: Transport::Builtin,
            default: true,
            group: None,
        }],
        outputs: Vec::new(),
    }
}
