use rodio::Player;
use serde::Serialize;

use super::PreviewRequest;
use crate::engine::{Core, TICK};

pub const MIN_STEP: f32 = 0.0005;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PreviewEvent {
    Ended { generation: u64 },
}

#[derive(Default)]
pub struct PreviewState {
    player: Option<Player>,
    volume: f32,
    target: f32,
    fade_in_ms: u64,
    step: f32,
    stop_at_zero: bool,
    outgoing: Option<Outgoing>,
    report: bool,
    ended: bool,
    start_ms: u64,
    end_ms: Option<u64>,
    generation: u64,
    pub(super) pending: super::pending::Pending,
}

struct Outgoing {
    player: Player,
    volume: f32,
    step: f32,
}

fn step_for(volume: f32, fade_ms: u64) -> f32 {
    let ticks = (fade_ms as f32 / TICK.as_millis() as f32).max(1.0);
    (volume / ticks).max(MIN_STEP)
}

impl PreviewState {
    pub fn is_active(&self) -> bool {
        self.player.is_some() || self.outgoing.is_some()
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn start(
        &mut self,
        player: Player,
        request: &PreviewRequest,
        initial: f32,
        target: f32,
        started_ms: u64,
    ) {
        let fade_in_ms = request.fade_in_ms.max(request.crossfade_ms);
        if let Some(old) = self.player.take() {
            self.retire(old, request.crossfade_ms);
        }
        self.player = Some(player);
        self.volume = initial;
        self.target = target;
        self.fade_in_ms = fade_in_ms;
        self.step = if fade_in_ms > 0 {
            step_for(target, fade_in_ms)
        } else {
            0.0
        };
        self.stop_at_zero = false;
        self.report = request.report;
        self.ended = false;
        self.start_ms = started_ms;
        self.end_ms = request.end_ms.filter(|end| *end > started_ms);
        self.generation = request.generation;
    }

    fn retire(&mut self, old: Player, crossfade_ms: u64) {
        if let Some(previous) = self.outgoing.take() {
            previous.player.stop();
        }
        if crossfade_ms == 0 || self.stop_at_zero {
            old.stop();
            return;
        }
        let volume = self.volume;
        self.outgoing = Some(Outgoing {
            player: old,
            volume,
            step: step_for(volume.max(MIN_STEP), crossfade_ms),
        });
    }

    pub fn stop(&mut self, fade_ms: u64, generation: u64) {
        self.pending.cancel(generation);
        if generation != 0 && generation != self.generation {
            return;
        }
        self.report = false;
        if fade_ms == 0 || self.volume <= f32::EPSILON {
            if let Some(old) = self.player.take() {
                old.stop();
            }
            if let Some(outgoing) = self.outgoing.take() {
                outgoing.player.stop();
            }
            self.volume = 0.0;
            self.target = 0.0;
            self.step = 0.0;
            self.stop_at_zero = false;
            self.start_ms = 0;
            self.end_ms = None;
            return;
        }
        if self.player.is_none() {
            return;
        }
        self.step = step_for(self.volume.max(MIN_STEP), fade_ms);
        self.target = 0.0;
        self.stop_at_zero = true;
    }

    pub fn pause(&mut self, paused: bool, generation: u64) {
        if generation != self.generation {
            return;
        }
        if let Some(ref player) = self.player {
            if paused {
                player.pause();
            } else {
                player.play();
            }
        }
    }

    pub fn set_volume(&mut self, volume: f64) {
        if self.stop_at_zero || self.player.is_none() {
            return;
        }
        let target = (volume as f32).clamp(0.0, 2.0);
        self.target = target;
        if self.step > 0.0 {
            self.step = step_for((self.volume - target).abs(), self.fade_in_ms);
        }
        if target == 0.0 || self.step == 0.0 || (self.volume - target).abs() <= f32::EPSILON {
            self.volume = target;
            if let Some(ref player) = self.player {
                player.set_volume(target);
            }
        }
    }

    pub fn position_ms(&self) -> Option<u64> {
        let player = self.player.as_ref().filter(|player| !player.empty())?;
        Some(
            self.start_ms
                .saturating_add(player.get_pos().as_millis() as u64),
        )
    }

    fn fade_outgoing(&mut self) {
        let Some(outgoing) = self.outgoing.as_mut() else {
            return;
        };
        outgoing.volume = (outgoing.volume - outgoing.step).max(0.0);
        outgoing.player.set_volume(outgoing.volume);
        if outgoing.volume <= 0.0
            && let Some(done) = self.outgoing.take()
        {
            done.player.stop();
        }
    }

    fn fade_current(&mut self) {
        if self.player.is_none() || (self.volume - self.target).abs() <= f32::EPSILON {
            return;
        }
        let next = if self.volume < self.target {
            (self.volume + self.step).min(self.target)
        } else {
            (self.volume - self.step).max(self.target)
        };
        self.volume = next;
        if let Some(ref player) = self.player {
            player.set_volume(next);
        }
        if self.stop_at_zero
            && next <= 0.0
            && let Some(old) = self.player.take()
        {
            old.stop();
        }
    }

    fn progress(&mut self) -> Option<u64> {
        if !self.report {
            return None;
        }
        let player = self.player.as_ref()?;
        let generation = self.generation;
        if player.empty() {
            return self.finish(generation);
        }
        if player.is_paused() {
            return None;
        }
        let ms = self
            .start_ms
            .saturating_add(player.get_pos().as_millis() as u64);
        if self.end_ms.is_some_and(|end| ms >= end) {
            if let Some(done) = self.player.take() {
                done.stop();
            }
            return self.finish(generation);
        }
        None
    }

    fn finish(&mut self, generation: u64) -> Option<u64> {
        if self.ended {
            return None;
        }
        self.ended = true;
        Some(generation)
    }
}

pub fn tick(core: &Core) {
    let ended = {
        let mut preview = core.preview.lock().unwrap();
        preview.fade_outgoing();
        preview.fade_current();
        preview.progress()
    };
    if let Some(generation) = ended {
        core.preview_events
            .send(PreviewEvent::Ended { generation })
            .ok();
    }
}
