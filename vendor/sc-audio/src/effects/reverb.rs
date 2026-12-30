use std::collections::VecDeque;
use std::f64::consts::TAU;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};

use super::convolver::Convolver;
use super::impulse::{RoomIr, build_room_ir, room_bucket};
use super::params::DEFAULT_WARMTH;

const HIGHPASS_HZ: f64 = 160.0;
const FILTER_Q: f64 = 0.5;
const WARMTH_TOP_HZ: f64 = 12_000.0;
const CROSSFADE_SECS: f32 = 0.18;
const CACHE_LIMIT: usize = 4;
const FLUSH: f64 = 1e-18;
const CROSSFEED_MAIN: f32 = 0.85;
const CROSSFEED_SIDE: f32 = 0.15;

#[derive(Clone, Copy)]
struct Coeffs {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
}

struct Biquad {
    coeffs: Coeffs,
    z1: f64,
    z2: f64,
}

impl Biquad {
    fn highpass(hz: f64, q: f64, sample_rate: f64) -> Self {
        Self {
            coeffs: design_highpass(hz, q, sample_rate),
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn lowpass(hz: f64, q: f64, sample_rate: f64) -> Self {
        Self {
            coeffs: design_lowpass(hz, q, sample_rate),
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn set_lowpass(&mut self, hz: f64, q: f64, sample_rate: f64) {
        self.coeffs = design_lowpass(hz, q, sample_rate);
    }

    #[inline]
    fn run(&mut self, input: f32) -> f32 {
        let c = self.coeffs;
        let x = f64::from(input);
        let y = c.b0 * x + self.z1;
        let z1 = c.b1 * x - c.a1 * y + self.z2;
        let z2 = c.b2 * x - c.a2 * y;
        self.z1 = if z1.abs() < FLUSH { 0.0 } else { z1 };
        self.z2 = if z2.abs() < FLUSH { 0.0 } else { z2 };
        y as f32
    }

    fn clear(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }
}

fn design_highpass(hz: f64, q: f64, sample_rate: f64) -> Coeffs {
    let cutoff = hz.clamp(10.0, sample_rate * 0.45);
    let (sin, cos) = (TAU * cutoff / sample_rate).sin_cos();
    let alpha = sin / (2.0 * q);
    let a0 = 1.0 + alpha;
    Coeffs {
        b0: (1.0 + cos) * 0.5 / a0,
        b1: -(1.0 + cos) / a0,
        b2: (1.0 + cos) * 0.5 / a0,
        a1: -2.0 * cos / a0,
        a2: (1.0 - alpha) / a0,
    }
}

fn design_lowpass(hz: f64, q: f64, sample_rate: f64) -> Coeffs {
    let cutoff = hz.clamp(200.0, sample_rate * 0.45);
    let (sin, cos) = (TAU * cutoff / sample_rate).sin_cos();
    let alpha = sin / (2.0 * q);
    let a0 = 1.0 + alpha;
    Coeffs {
        b0: (1.0 - cos) * 0.5 / a0,
        b1: (1.0 - cos) / a0,
        b2: (1.0 - cos) * 0.5 / a0,
        a1: -2.0 * cos / a0,
        a2: (1.0 - alpha) / a0,
    }
}

fn warmth_hz(warmth: f32, sample_rate: f64) -> f64 {
    let w = f64::from(warmth.clamp(0.0, 1.0));
    (WARMTH_TOP_HZ * 0.1f64.powf(w)).min(sample_rate * 0.45)
}

struct IrWorker {
    tx: Sender<u32>,
    rx: Receiver<Arc<RoomIr>>,
}

impl IrWorker {
    fn spawn(sample_rate: f32) -> Option<Self> {
        let (req_tx, req_rx) = mpsc::channel::<u32>();
        let (res_tx, res_rx) = mpsc::channel::<Arc<RoomIr>>();
        std::thread::Builder::new()
            .name("audio-reverb-ir".into())
            .spawn(move || {
                while let Ok(mut bucket) = req_rx.recv() {
                    while let Ok(newer) = req_rx.try_recv() {
                        bucket = newer;
                    }
                    let ir = build_room_ir(sample_rate, bucket);
                    if res_tx.send(ir).is_err() {
                        break;
                    }
                }
            })
            .ok()?;
        Some(Self {
            tx: req_tx,
            rx: res_rx,
        })
    }
}

pub struct Reverb {
    sample_rate: f32,
    highpass: [Biquad; 2],
    tone: [Biquad; 2],
    warmth: f32,
    current: Option<Convolver>,
    retiring: Option<(Convolver, f32)>,
    fade_step: f32,
    cache: VecDeque<Arc<RoomIr>>,
    worker: Option<IrWorker>,
    wanted_bucket: Option<u32>,
    pending_bucket: Option<u32>,
}

impl Reverb {
    pub fn new(sample_rate: f32, initial_active: bool, initial_room: f32) -> Self {
        let rate = f64::from(sample_rate.max(8_000.0));
        let mut cache = VecDeque::with_capacity(CACHE_LIMIT);
        let mut current = None;
        let mut wanted_bucket = None;
        if initial_active {
            let bucket = room_bucket(initial_room);
            let ir = build_room_ir(sample_rate, bucket);
            cache.push_back(Arc::clone(&ir));
            current = Some(Convolver::new(ir));
            wanted_bucket = Some(bucket);
        }
        Self {
            sample_rate,
            highpass: [
                Biquad::highpass(HIGHPASS_HZ, FILTER_Q, rate),
                Biquad::highpass(HIGHPASS_HZ, FILTER_Q, rate),
            ],
            tone: [
                Biquad::lowpass(warmth_hz(DEFAULT_WARMTH, rate), FILTER_Q, rate),
                Biquad::lowpass(warmth_hz(DEFAULT_WARMTH, rate), FILTER_Q, rate),
            ],
            warmth: DEFAULT_WARMTH,
            current,
            retiring: None,
            fade_step: 1.0 / (CROSSFADE_SECS * sample_rate.max(1.0)),
            cache,
            worker: None,
            wanted_bucket,
            pending_bucket: None,
        }
    }

    pub fn set_room(&mut self, room: f32) {
        self.poll_worker();
        let bucket = room_bucket(room);
        self.wanted_bucket = Some(bucket);
        if self.current.as_ref().is_some_and(|c| c.bucket() == bucket) {
            return;
        }
        if let Some(ir) = self.cached(bucket) {
            self.install(ir);
            return;
        }
        if self.current.is_none() {
            let ir = build_room_ir(self.sample_rate, bucket);
            self.remember(Arc::clone(&ir));
            self.install(ir);
            return;
        }
        if self.pending_bucket == Some(bucket) {
            return;
        }
        if self.worker.is_none() {
            self.worker = IrWorker::spawn(self.sample_rate);
        }
        if let Some(worker) = &self.worker
            && worker.tx.send(bucket).is_ok()
        {
            self.pending_bucket = Some(bucket);
            return;
        }
        let ir = build_room_ir(self.sample_rate, bucket);
        self.remember(Arc::clone(&ir));
        self.install(ir);
    }

    pub fn set_warmth(&mut self, warmth: f32) {
        let clamped = warmth.clamp(0.0, 1.0);
        if (clamped - self.warmth).abs() < 1e-4 {
            return;
        }
        self.warmth = clamped;
        let rate = f64::from(self.sample_rate.max(8_000.0));
        let hz = warmth_hz(clamped, rate);
        for filter in &mut self.tone {
            filter.set_lowpass(hz, FILTER_Q, rate);
        }
    }

    #[inline]
    pub fn process(&mut self, left: f32, right: f32) -> (f32, f32) {
        let send_l = self.tone[0].run(self.highpass[0].run(left));
        let send_r = self.tone[1].run(self.highpass[1].run(right));
        let in_l = send_l * CROSSFEED_MAIN + send_r * CROSSFEED_SIDE;
        let in_r = send_r * CROSSFEED_MAIN + send_l * CROSSFEED_SIDE;

        let Some(current) = self.current.as_mut() else {
            return (0.0, 0.0);
        };
        let (cur_l, cur_r) = current.process(in_l, in_r);

        if let Some((old, level)) = self.retiring.as_mut() {
            let (old_l, old_r) = old.process(in_l, in_r);
            let old_gain = *level;
            let new_gain = 1.0 - old_gain;
            *level = (old_gain - self.fade_step).max(0.0);
            if *level <= 0.0 {
                self.retiring = None;
            }
            return (
                cur_l * new_gain + old_l * old_gain,
                cur_r * new_gain + old_r * old_gain,
            );
        }

        (cur_l, cur_r)
    }

    pub fn clear(&mut self) {
        for filter in &mut self.highpass {
            filter.clear();
        }
        for filter in &mut self.tone {
            filter.clear();
        }
        if let Some(current) = self.current.as_mut() {
            current.clear();
        }
        self.retiring = None;
    }

    fn poll_worker(&mut self) {
        let Some(worker) = &self.worker else {
            return;
        };
        let mut latest = None;
        while let Ok(ir) = worker.rx.try_recv() {
            latest = Some(ir);
        }
        if let Some(ir) = latest {
            if self.pending_bucket == Some(ir.bucket) {
                self.pending_bucket = None;
            }
            self.remember(Arc::clone(&ir));
            if self.wanted_bucket == Some(ir.bucket) {
                self.install(ir);
            }
        }
    }

    fn cached(&self, bucket: u32) -> Option<Arc<RoomIr>> {
        self.cache.iter().find(|ir| ir.bucket == bucket).cloned()
    }

    fn remember(&mut self, ir: Arc<RoomIr>) {
        if self.cache.iter().any(|item| item.bucket == ir.bucket) {
            return;
        }
        if self.cache.len() >= CACHE_LIMIT {
            self.cache.pop_front();
        }
        self.cache.push_back(ir);
    }

    fn install(&mut self, ir: Arc<RoomIr>) {
        let next = Convolver::new(ir);
        if let Some(previous) = self.current.replace(next) {
            self.retiring = Some((previous, 1.0));
        }
    }
}
