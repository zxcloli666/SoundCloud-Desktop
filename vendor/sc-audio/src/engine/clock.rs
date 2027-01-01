use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

use rodio::Player;
use tokio::sync::Notify;

use super::Engine;
use super::core::Core;
use crate::clock::ClockSample;
use crate::crossfade;

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

impl Core {
    pub fn current_rate(&self) -> f64 {
        f64::from_bits(self.speed_bits.load(Ordering::Relaxed)).clamp(0.01, 4.0)
    }

    pub fn source_pos(&self, _player: &Player) -> f64 {
        self.audio_clock.position()
    }

    pub fn main_volume(&self) -> f32 {
        *self.volume.lock().unwrap() * crossfade::incoming_gain(self)
    }

    pub fn is_audible(&self) -> bool {
        self.player
            .lock()
            .unwrap()
            .as_ref()
            .is_some_and(|player| !player.is_paused() && !player.empty())
    }
}

impl Engine {
    pub fn position(&self) -> f64 {
        let core = &self.core;
        core.player
            .lock()
            .unwrap()
            .as_ref()
            .map(|player| core.source_pos(player))
            .unwrap_or(0.0)
    }

    pub fn clock_sample(&self) -> ClockSample {
        let core = &self.core;
        let playing = core.is_audible();
        core.audio_clock.sample(playing)
    }

    pub fn output_latency_ms(&self) -> u64 {
        self.core.audio_clock.latency_ms()
    }

    pub fn clock_synced(&self) -> Arc<Notify> {
        self.core.audio_clock.synced()
    }

    pub fn duration(&self) -> Option<f64> {
        *self.core.duration.lock().unwrap()
    }

    pub fn is_playing(&self) -> bool {
        self.core.is_audible()
    }

    pub fn playback_rate(&self) -> f64 {
        if let Some(staged) = self.core.staged_crossfade.lock().unwrap().as_ref() {
            return f64::from_bits(staged.speed_bits.load(Ordering::Relaxed)).clamp(0.01, 4.0);
        }
        self.core.current_rate()
    }

    pub fn pitch_ratio(&self) -> f64 {
        let bits = if let Some(staged) = self.core.staged_crossfade.lock().unwrap().as_ref() {
            staged.sound.pitch.load(Ordering::Relaxed)
        } else {
            self.core
                .sound
                .lock()
                .unwrap()
                .pitch
                .load(Ordering::Relaxed)
        };
        f64::from(f32::from_bits(bits))
    }

    pub fn is_crossfading(&self) -> bool {
        crossfade::active(&self.core)
    }

    pub fn has_track(&self) -> bool {
        self.core.has_track.load(Ordering::Relaxed)
    }

    pub fn is_buffering(&self) -> bool {
        self.core
            .player
            .lock()
            .unwrap()
            .as_ref()
            .is_some_and(|player| player.is_buffering())
    }
}
