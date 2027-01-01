use std::sync::Weak;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use super::Engine;
use super::clock::now_ms;
use super::core::Core;
use crate::event::Event;
use crate::output::Command;
use crate::preview;
use crate::silence::SilenceJump;

pub const TICK: Duration = Duration::from_millis(100);
const STALL_THRESHOLD: Duration = Duration::from_millis(2_000);
const STALL_COOLDOWN: Duration = Duration::from_millis(10_000);
const BACKWARD_SEEK_MS: u64 = 500;

enum Step {
    Idle,
    Jump { target: f64, lead_skip: bool },
    Stalled,
}

struct Progress {
    last_pos_ms: u64,
    last_at: Instant,
    cooldown_until: Instant,
}

impl Progress {
    fn new() -> Self {
        let now = Instant::now();
        Self {
            last_pos_ms: 0,
            last_at: now,
            cooldown_until: now,
        }
    }

    fn reset(&mut self, pos_ms: u64) {
        self.last_pos_ms = pos_ms;
        self.last_at = Instant::now();
    }
}

pub fn spawn(core: Weak<Core>) {
    std::thread::Builder::new()
        .name("audio-supervisor".into())
        .spawn(move || {
            let mut progress = Progress::new();
            loop {
                let Some(core) = core.upgrade() else {
                    return;
                };
                let active = core.has_track.load(Ordering::Relaxed)
                    || core.device_reconnected.load(Ordering::Relaxed)
                    || core.preview.lock().unwrap().is_active();
                if active {
                    Engine { core: core.clone() }.supervise(&mut progress);
                    std::thread::sleep(TICK);
                } else {
                    progress.reset(0);
                    let wake = core.wake.clone();
                    drop(core);
                    let (lock, cvar) = &*wake;
                    let mut woken = lock.lock().unwrap();
                    if !*woken {
                        let (guard, _) = cvar
                            .wait_timeout(woken, Duration::from_millis(500))
                            .unwrap();
                        woken = guard;
                    }
                    *woken = false;
                }
            }
        })
        .expect("failed to spawn audio supervisor");
}

impl Engine {
    fn supervise(&self, progress: &mut Progress) {
        let core = &self.core;
        if core.device_reconnected.swap(false, Ordering::Acquire) {
            self.restore_device();
            progress.reset(0);
        }

        preview::tick(core);

        if !core.has_track.load(Ordering::Relaxed) {
            progress.reset(0);
            return;
        }

        match self.inspect(progress) {
            Step::Idle => {}
            Step::Jump { target, lead_skip } => {
                if let Err(error) = self.seek_to(target) {
                    core.emit(error.into());
                }
                if lead_skip {
                    core.emit(Event::LeadSkipped { target });
                } else {
                    core.emit(Event::Seeked { position: target });
                }
                let pos_ms = core
                    .player
                    .lock()
                    .unwrap()
                    .as_ref()
                    .map_or(0, |player| player.get_pos().as_millis() as u64);
                progress.reset(pos_ms);
            }
            Step::Stalled => {
                tracing::warn!("audio stall detected, reconnecting the output");
                core.trace.push(sc_audio_diag::TraceKind::Stall, 0, 0);
                core.emit(Event::DeviceLost);
                core.commands.send(Command::Reconnect).ok();
                progress.cooldown_until = Instant::now() + STALL_COOLDOWN;
                progress.last_at = Instant::now();
            }
        }
    }

    fn restore_device(&self) {
        match self.reload_current_track() {
            Ok(()) => {
                self.core
                    .trace
                    .push(sc_audio_diag::TraceKind::DeviceRestored, 0, 0);
                tracing::info!("audio device reconnected and the track reloaded");
            }
            Err(error) => self.core.emit(error.into()),
        }
        self.core.emit(Event::DeviceRestored);
    }

    fn inspect(&self, progress: &mut Progress) -> Step {
        let core = &self.core;
        let slot = core.player.lock().unwrap();
        let Some(player) = slot.as_ref() else {
            return Step::Idle;
        };

        if player.empty() {
            let suppressed = now_ms() < core.suppress_ended_until_ms.load(Ordering::Relaxed);
            if !core.device_error.load(Ordering::Relaxed)
                && !suppressed
                && !core.ended_notified.swap(true, Ordering::Relaxed)
            {
                if let Some(message) = player
                    .stream
                    .as_ref()
                    .and_then(|stream| stream.take_error())
                {
                    core.emit(Event::Error { message });
                } else {
                    core.emit(Event::Ended {
                        silence_skipped: false,
                    });
                }
            }
            return Step::Idle;
        }

        let raw = player.get_pos().as_secs_f64();
        let position = core.source_pos(player);

        let ab_loop = *core.ab_loop.lock().unwrap();
        match ab_loop {
            Some((a, b)) if position >= b => {
                return Step::Jump {
                    target: a,
                    lead_skip: false,
                };
            }
            Some(_) => {}
            None if player.is_paused() => {}
            None => match core.silence.lock().unwrap().jump(position) {
                Some(SilenceJump::To(target)) => {
                    return Step::Jump {
                        target,
                        lead_skip: true,
                    };
                }
                Some(SilenceJump::End) => {
                    player.stop();
                    core.ended_notified.store(true, Ordering::Relaxed);
                    core.emit(Event::Ended {
                        silence_skipped: true,
                    });
                    return Step::Idle;
                }
                None => {}
            },
        }

        let now = Instant::now();
        let output_ms = (raw * 1000.0) as u64;
        if player.is_paused() || player.is_buffering() {
            progress.last_pos_ms = output_ms;
            progress.last_at = now;
            return Step::Idle;
        }
        if output_ms > progress.last_pos_ms {
            progress.last_pos_ms = output_ms;
            progress.last_at = now;
            return Step::Idle;
        }
        if output_ms < progress.last_pos_ms.saturating_sub(BACKWARD_SEEK_MS) {
            progress.last_pos_ms = output_ms;
            progress.last_at = now;
            return Step::Idle;
        }
        if now_ms() < core.suppress_stall_until_ms.load(Ordering::Relaxed) {
            progress.last_at = now;
            return Step::Idle;
        }
        if now < progress.cooldown_until {
            return Step::Idle;
        }
        if now.duration_since(progress.last_at) > STALL_THRESHOLD {
            return Step::Stalled;
        }
        Step::Idle
    }
}
