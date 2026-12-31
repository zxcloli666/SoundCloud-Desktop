use std::sync::atomic::Ordering;
use std::time::Duration;

use super::Engine;
use super::load::SwapArgs;
use crate::crossfade;
use crate::decode::{InPlaceSeek, StartAt};
use crate::error::Error;
use crate::event::Event;
use crate::output::Command;

impl Engine {
    pub fn play(&self) {
        let core = &self.core;
        if core.device_error.load(Ordering::Relaxed) {
            core.commands.send(Command::Reconnect).ok();
        }
        if let Some(player) = core.player.lock().unwrap().as_ref() {
            core.audio_clock.set_paused(false);
            player.seek.release();
            player.play();
        }
        crossfade::set_paused(core, false);
        core.wake_supervisor();
        if self.has_track() {
            core.emit(Event::Playing);
        }
    }

    pub fn pause(&self) {
        let core = &self.core;
        if let Some(player) = core.player.lock().unwrap().as_ref() {
            player.pause();
            player.seek.hold();
        }
        {
            let _transport = core.transport.lock().unwrap();
            if let Some(player) = core.player.lock().unwrap().as_ref()
                && player.is_paused()
            {
                core.audio_clock.set_paused(true);
            }
        }
        crossfade::set_paused(core, true);
        if self.has_track() {
            core.emit(Event::Paused);
        }
    }

    pub fn stop(&self) {
        let core = &self.core;
        core.has_track.store(false, Ordering::Relaxed);
        core.load_gen.fetch_add(1, Ordering::Relaxed);
        core.cancel_pending_load();
        self.flush_staged_crossfade();
        crossfade::finish(core);
        core.audio_clock.clear();
        if let Some(old) = core.player.lock().unwrap().take() {
            old.seek.cancel();
            old.shutdown_stream();
            old.player.stop();
        }
        *core.active_source.lock().unwrap() = None;
        core.emit(Event::Stopped);
    }

    pub fn seek(&self, position: f64) -> Result<(), Error> {
        let started = std::time::Instant::now();
        self.core.trace.push(
            sc_audio_diag::TraceKind::SeekStart,
            (position.max(0.0) * 1000.0) as u64,
            0,
        );
        self.suppress_ended();
        crossfade::finish(&self.core);
        self.seek_to(position)?;
        let elapsed_ms = started.elapsed().as_millis() as u64;
        self.core.stats.record_seek_ms(elapsed_ms);
        self.core.trace.push(
            sc_audio_diag::TraceKind::SeekDone,
            (position.max(0.0) * 1000.0) as u64,
            elapsed_ms,
        );
        tracing::debug!(position, elapsed_ms, "audio seek completed");
        self.core.emit(Event::Seeked { position });
        Ok(())
    }

    pub(super) fn seek_to(&self, position: f64) -> Result<(), Error> {
        let core = &self.core;
        let _transport = core.transport.lock().unwrap();
        self.suppress_ended();
        let position = position.max(0.0);
        let live = {
            let slot = core.player.lock().unwrap();
            slot.as_ref()
                .filter(|player| !player.empty() && !player.is_paused())
                .map(|player| (player.id, player.seek.clone()))
        };
        if let Some((id, seek)) = live {
            match seek.try_seek(Duration::from_secs_f64(position)) {
                InPlaceSeek::Done(Ok(())) => {
                    let seq = core.audio_clock.seek_seq.load(Ordering::Acquire);
                    let slot = core.player.lock().unwrap();
                    if slot.as_ref().is_some_and(|player| player.id == id) {
                        core.audio_clock.on_seek(id, position, seq);
                        core.ended_notified.store(false, Ordering::Relaxed);
                        return Ok(());
                    }
                    drop(slot);
                    return Err(self.missing_or_superseded());
                }
                InPlaceSeek::Done(Err(error)) => {
                    return Err(Error::Seek {
                        position,
                        message: error.to_string(),
                    });
                }
                InPlaceSeek::Unavailable => {}
            }
        }

        let (expected_id, source) = {
            let slot = core.player.lock().unwrap();
            let Some(player) = slot.as_ref() else {
                return Err(Error::NoTrack);
            };
            let Some(source) = core.active_source.lock().unwrap().clone() else {
                return Err(Error::NoTrack);
            };
            (player.id, source)
        };
        let start_at = if position > 0.0 {
            StartAt::Required(Duration::from_secs_f64(position))
        } else {
            StartAt::Zero
        };
        let volume = core.main_volume();
        let (next_id, speed_bits, gain_bits, built) =
            self.paused_player(&source, volume, start_at)?;
        if !self.swap_player(SwapArgs {
            expected_id,
            next_id,
            speed_bits,
            gain_bits,
            next: built,
            volume,
            anchor: position,
        }) {
            return Err(self.missing_or_superseded());
        }
        core.ended_notified.store(false, Ordering::Relaxed);
        Ok(())
    }

    fn missing_or_superseded(&self) -> Error {
        match self.core.active_source.lock().unwrap().is_none() {
            true => Error::NoTrack,
            false => Error::Superseded,
        }
    }

    pub(super) fn reload_current_track(&self) -> Result<(), Error> {
        let core = &self.core;
        let _transport = core.transport.lock().unwrap();
        self.suppress_ended();
        self.suppress_stall();
        crossfade::finish(core);
        let (expected_id, source_position, source) = {
            let slot = core.player.lock().unwrap();
            let Some(player) = slot.as_ref() else {
                return Ok(());
            };
            let Some(source) = core.active_source.lock().unwrap().clone() else {
                return Ok(());
            };
            (player.id, core.source_pos(player), source)
        };

        let volume = *core.volume.lock().unwrap();
        let start_at = if source_position > 0.0 {
            StartAt::BestEffort(Duration::from_secs_f64(source_position))
        } else {
            StartAt::Zero
        };
        let (next_id, speed_bits, gain_bits, built) =
            self.paused_player(&source, volume, start_at)?;
        let anchor = if built.seeked { source_position } else { 0.0 };
        if self.swap_player(SwapArgs {
            expected_id,
            next_id,
            speed_bits,
            gain_bits,
            next: built,
            volume,
            anchor,
        }) {
            core.has_track.store(true, Ordering::Relaxed);
            core.ended_notified.store(false, Ordering::Relaxed);
            core.device_error.store(false, Ordering::Relaxed);
        }
        Ok(())
    }
}
