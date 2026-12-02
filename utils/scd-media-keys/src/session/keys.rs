use std::time::Duration;

use sc_app::Store;
use sc_player::Player;

use super::Session;
use crate::headset::{self, HeadsetKey};
use crate::metadata::{deck_duration_of, duration_of};
use crate::types::{MediaKeyEvent, MediaShellEvent};

impl Session {
    pub(super) fn handle_key(&self, event: MediaKeyEvent) {
        if let Some(key) = HeadsetKey::of(event)
            && let Some(hook) = headset::current(&self.headset)
            && hook.key(key, &self.replay)
        {
            return;
        }
        self.apply_key(event);
    }

    pub(super) fn apply_key(&self, event: MediaKeyEvent) {
        match event {
            MediaKeyEvent::Play => self.player.resume(),
            MediaKeyEvent::Pause | MediaKeyEvent::Stop => self.player.pause(),
            MediaKeyEvent::Toggle => self.player.toggle(),
            MediaKeyEvent::Next => self.player.next(),
            MediaKeyEvent::Previous => self.player.prev(),
            MediaKeyEvent::Seek(pos) => seek_absolute(&self.player, &self.store, pos),
            MediaKeyEvent::SeekRelative(offset) => seek_relative(&self.player, &self.store, offset),
            MediaKeyEvent::Raise => self.emit_shell(MediaShellEvent::Raise),
            MediaKeyEvent::Quit => self.emit_shell(MediaShellEvent::Quit),
        }
    }

    fn emit_shell(&self, event: MediaShellEvent) {
        let _ = self.shell_tx.send(event);
        if let Some(callback) = &self.on_shell {
            callback(event);
        }
    }
}

fn seek_absolute(player: &Player, store: &Store, pos: Duration) {
    let Some(track) = player.current() else {
        return;
    };
    let duration = duration_of(&track, deck_duration_of(store, &track.urn));
    player.seek(clamp_position(pos.as_secs_f64(), duration));
}

fn seek_relative(player: &Player, store: &Store, offset: f64) {
    if !offset.is_finite() {
        return;
    }
    let Some(track) = player.current() else {
        return;
    };
    let duration = duration_of(&track, deck_duration_of(store, &track.urn));
    player.seek(clamp_position(player.position() + offset, duration));
}

fn clamp_position(target: f64, duration: Option<Duration>) -> f64 {
    if !target.is_finite() {
        return 0.0;
    }
    match duration.map(|dur| dur.as_secs_f64()) {
        Some(limit) if limit > 0.0 => target.clamp(0.0, limit),
        _ => target.max(0.0),
    }
}
