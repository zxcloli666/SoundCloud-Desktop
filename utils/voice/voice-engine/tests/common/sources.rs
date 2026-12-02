use std::collections::VecDeque;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use voice_audio::source::{Msg, OpenFn, SourceCtx};
use voice_audio::{CaptureError, Device, DeviceList, Transport};

pub fn devices() -> DeviceList {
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

fn wait_stop(ctx: &SourceCtx) {
    while !ctx.stop.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(5));
    }
}

pub fn feeding(samples: Vec<f32>, rate: u32) -> OpenFn {
    Arc::new(move |ctx: SourceCtx| {
        let _ = ctx.ready.send(Ok(()));
        let per = rate as usize / 100;
        let mut all = samples.clone();
        all.extend(std::iter::repeat_n(0.0, rate as usize * 2));
        for chunk in all.chunks(per) {
            if ctx.stop.load(Ordering::Relaxed) {
                return;
            }
            let _ = ctx.out.send(Msg::Chunk {
                input: ctx.input,
                samples: chunk.to_vec(),
                rate,
            });
        }
        wait_stop(&ctx);
    })
}

pub type Clips = Arc<Mutex<VecDeque<Vec<f32>>>>;

pub fn in_real_time(clips: Clips) -> OpenFn {
    Arc::new(move |ctx: SourceCtx| {
        let _ = ctx.ready.send(Ok(()));
        let clip = clips.lock().unwrap().pop_front().unwrap_or_default();
        let started = Instant::now();
        for (at, chunk) in clip.chunks(160).enumerate() {
            if ctx.stop.load(Ordering::Relaxed) {
                return;
            }
            let due = started + Duration::from_millis(10) * at as u32;
            std::thread::sleep(due.saturating_duration_since(Instant::now()));
            let _ = ctx.out.send(Msg::Chunk {
                input: ctx.input,
                samples: chunk.to_vec(),
                rate: 16_000,
            });
        }
        wait_stop(&ctx);
    })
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

pub fn refusing(error: CaptureError) -> OpenFn {
    Arc::new(move |ctx: SourceCtx| {
        let _ = ctx.ready.send(Err(error.clone()));
    })
}
