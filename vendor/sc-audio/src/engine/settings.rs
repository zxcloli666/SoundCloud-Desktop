use std::sync::atomic::Ordering;

use super::Engine;
use crate::effects::Settings;
use crate::eq;
use crate::silence;

impl Engine {
    pub fn set_volume(&self, gain: f64) {
        let core = &self.core;
        *core.volume.lock().unwrap() = gain.clamp(0.0, 2.0) as f32;
        let volume = core.main_volume();
        if let Some(player) = core.player.lock().unwrap().as_ref() {
            player.set_volume(volume);
        }
    }

    pub fn set_rate(&self, rate: f64) {
        let value = rate.clamp(0.5, 2.0);
        self.core
            .speed_bits
            .store(value.to_bits(), Ordering::Relaxed);
    }

    pub fn set_pitch(&self, ratio: f64) {
        let value = ratio.clamp(0.25, 4.0) as f32;
        let sound = self.core.sound.lock().unwrap();
        sound.pitch.store(value.to_bits(), Ordering::Relaxed);
    }

    pub fn set_eq(&self, enabled: bool, gains: &[f64], preamp: Option<f64>) {
        let gains = eq::band_gains(gains);
        let preamp = eq::resolve_preamp(&gains, preamp);
        let sound = self.core.sound.lock().unwrap();
        if let Ok(mut params) = sound.eq.write() {
            params.enabled = enabled;
            params.gains = gains;
            params.preamp = preamp;
        }
    }

    pub fn set_effects(&self, settings: Settings) {
        self.core.sound.lock().unwrap().effects.set(settings);
    }

    pub fn set_premium(&self, premium: bool) {
        self.core.sound.lock().unwrap().effects.set_premium(premium);
    }

    pub fn set_normalization(&self, enabled: bool) {
        self.core
            .normalization_enabled
            .store(enabled, Ordering::Relaxed);
        let target = if enabled {
            *self.core.normalization_gain.lock().unwrap()
        } else {
            1.0
        };
        if let Some(player) = self.core.player.lock().unwrap().as_ref() {
            player.gain_bits.store(target.to_bits(), Ordering::Relaxed);
        }
    }

    pub fn set_skip_silence(&self, enabled: bool) {
        silence::set_enabled(&self.core, enabled);
    }

    pub fn set_ab_loop(&self, a: Option<f64>, b: Option<f64>) {
        let region = match (a, b) {
            (Some(a), Some(b)) if b > a + 0.05 => Some((a.max(0.0), b)),
            _ => None,
        };
        *self.core.ab_loop.lock().unwrap() = region;
    }
}
