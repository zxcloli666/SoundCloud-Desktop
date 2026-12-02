use std::time::Duration;

use sc_app::Store;
use sc_player::Player;

use super::{Session, SessionDeps};
use crate::headset::{self, HeadsetKey};
use crate::metadata::{deck_duration_of, duration_of};
use crate::types::{MediaKeyEvent, MediaShellEvent};

impl Session {
    pub(super) fn handle_key(&self, deps: &SessionDeps, event: MediaKeyEvent) {
        if let Some(key) = HeadsetKey::of(event)
            && let Some(hook) = headset::current(&self.headset)
            && hook.key(key, &self.replay)
        {
            return;
        }
        self.apply_key(deps, event);
    }

    pub(super) fn apply_key(&self, deps: &SessionDeps, event: MediaKeyEvent) {
        match event {
            MediaKeyEvent::Play => deps.player.resume(),
            MediaKeyEvent::Pause | MediaKeyEvent::Stop => deps.player.pause(),
            MediaKeyEvent::Toggle => deps.player.toggle(),
            MediaKeyEvent::Next => deps.player.next(),
            MediaKeyEvent::Previous => deps.player.prev(),
            MediaKeyEvent::Seek(pos) => seek_absolute(&deps.player, &deps.store, pos),
            MediaKeyEvent::SeekRelative(offset) => seek_relative(&deps.player, &deps.store, offset),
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
