use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use voice_engine::{Output, Stream};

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

#[derive(Clone, Default)]
pub struct Heard(pub Arc<Mutex<Vec<f32>>>);

impl Heard {
    pub fn samples(&self) -> Vec<f32> {
        self.0.lock().unwrap().clone()
    }

    pub fn voiced(&self) -> usize {
        self.samples().iter().filter(|s| **s != 0.0).count()
    }

    pub fn clear(&self) {
        self.0.lock().unwrap().clear();
    }

    pub fn tones(&self) -> Vec<f32> {
        let mut tones = self.samples();
        tones.retain(|s| *s != 0.0);
        tones.dedup();
        tones
    }
}

pub struct FakeOutput {
    pub calls: Calls,
    pub heard: Heard,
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
        let heard = self.heard.clone();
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
                heard.0.lock().unwrap().extend_from_slice(&played);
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
