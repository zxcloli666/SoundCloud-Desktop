use std::sync::Arc;
use std::sync::atomic::Ordering;

use cpal::{FromSample, Sample};
use rodio::Source;
use rodio::mixer::MixerSource;
use sc_dsp::limiter::LookaheadLimiter;

use super::Master;
use super::ring::Ring;

const DUCK_GLIDE_SECS: f32 = 0.04;
const FOCUS_DUCK_DOWN_SECS: f32 = 0.8;
const FOCUS_DUCK_UP_SECS: f32 = 1.2;
const SNAP: f32 = 1e-4;
const TAP_CHUNK: usize = 256;

#[derive(Clone, Copy, Debug, Default)]
pub struct FillMetrics {
    pub peak_l: f32,
    pub peak_r: f32,
    pub limiter_gr_db: f32,
    pub clips: u64,
}

pub struct Render {
    master: Arc<Master>,
    music: MixerSource,
    voice: MixerSource,
    channels: usize,
    channel: usize,
    gain: f32,
    glide: f32,
    focus_gain: f32,
    focus_down_step: f32,
    focus_up_step: f32,
    speaking: bool,
    limiter: LookaheadLimiter,
    tap: Tap,
}

struct Tap {
    channels: f32,
    sum: f32,
    chunk: [f32; TAP_CHUNK],
    len: usize,
}

impl Render {
    pub fn new(master: Arc<Master>, music: MixerSource, voice: MixerSource) -> Self {
        let channels = music.channels().get() as usize;
        let rate = music.sample_rate().get();
        master.reference_rate.store(rate, Ordering::Relaxed);
        let safe_rate = rate.max(1) as f32;
        Self {
            gain: master.duck_level(),
            glide: 1.0 - (-1.0 / (DUCK_GLIDE_SECS * safe_rate)).exp(),
            focus_gain: master.focus_duck_level(),
            focus_down_step: 1.0 / (FOCUS_DUCK_DOWN_SECS * safe_rate),
            focus_up_step: 1.0 / (FOCUS_DUCK_UP_SECS * safe_rate),
            master,
            music,
            voice,
            channels,
            channel: 0,
            speaking: false,
            limiter: LookaheadLimiter::new(channels, rate),
            tap: Tap {
                channels: channels as f32,
                sum: 0.0,
                chunk: [0.0; TAP_CHUNK],
                len: 0,
            },
        }
    }

    pub fn lookahead_secs(&self) -> f64 {
        self.limiter.lookahead_secs()
    }

    pub fn fill<T: Sample + FromSample<f32>>(&mut self, data: &mut [T]) {
        let _ = self.fill_measured(data, None);
    }

    pub fn fill_measured<T: Sample + FromSample<f32>>(
        &mut self,
        data: &mut [T],
        wav_tap: Option<&sc_audio_diag::WavTap>,
    ) -> FillMetrics {
        let master = self.master.clone();
        let target = master.duck_level();
        let focus_target = master.focus_duck_level();
        let reference = master.reference();
        let record_wav = wav_tap.is_some_and(sc_audio_diag::WavTap::is_enabled);
        let mut wav_buf = if record_wav {
            Vec::with_capacity(data.len())
        } else {
            Vec::new()
        };
        let mut peak_l = 0.0f32;
        let mut peak_r = 0.0f32;
        let mut clips = 0u64;
        for out in data.iter_mut() {
            let ch = self.channel;
            let sample = self.next_sample(target, focus_target, reference);
            let abs = sample.abs();
            if ch == 0 {
                peak_l = peak_l.max(abs);
            } else if ch == 1 {
                peak_r = peak_r.max(abs);
            }
            if abs > 1.001 {
                clips += 1;
            }
            if record_wav {
                wav_buf.push(sample);
            }
            *out = T::from_sample(sample);
        }
        if self.channels == 1 {
            peak_r = peak_l;
        }
        if let Some(ring) = reference {
            self.tap.flush(ring);
        }
        if record_wav && let Some(tap) = wav_tap {
            tap.write_samples(&wav_buf);
        }
        FillMetrics {
            peak_l,
            peak_r,
            limiter_gr_db: self.limiter.gain_reduction_db(),
            clips,
        }
    }

    fn next_sample(&mut self, target: f32, focus_target: f32, reference: Option<&Ring>) -> f32 {
        if self.channel == 0 {
            self.glide_gain(target);
            self.glide_focus_gain(focus_target);
            self.speaking = self.master.is_speaking();
            self.limiter.advance(&mut self.music);
        }
        let mut sample = self.limiter.sample(self.channel) * self.gain * self.focus_gain;
        if self.speaking {
            sample += self.voice.next().unwrap_or(0.0);
        }
        self.channel += 1;
        let frame_done = self.channel == self.channels;
        if frame_done {
            self.channel = 0;
        }
        if let Some(ring) = reference {
            self.tap.add(sample, frame_done, ring);
        }
        sample
    }

    fn glide_gain(&mut self, target: f32) {
        self.gain += (target - self.gain) * self.glide;
        if (self.gain - target).abs() < SNAP {
            self.gain = target;
        }
    }

    fn glide_focus_gain(&mut self, target: f32) {
        if self.focus_gain < target {
            self.focus_gain = (self.focus_gain + self.focus_up_step).min(target);
        } else if self.focus_gain > target {
            self.focus_gain = (self.focus_gain - self.focus_down_step).max(target);
        }
        if (self.focus_gain - target).abs() < SNAP {
            self.focus_gain = target;
        }
    }
}

impl Tap {
    fn add(&mut self, sample: f32, frame_done: bool, ring: &Ring) {
        self.sum += sample;
        if !frame_done {
            return;
        }
        self.chunk[self.len] = self.sum / self.channels;
        self.sum = 0.0;
        self.len += 1;
        if self.len == TAP_CHUNK {
            self.flush(ring);
        }
    }

    fn flush(&mut self, ring: &Ring) {
        ring.push(&self.chunk[..self.len]);
        self.len = 0;
    }
}
