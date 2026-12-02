use sc_player::VOLUME_MAX;
use serde_json::{Value, json};
use voice_engine::{CommandEvent, EntityEvent};

use super::execute::{SEEK_SECONDS, UNMUTE_FALLBACK, VOLUME_STEP, intent_of};
use super::keys::{entity_key, similar_key};
use super::port::{Port, invoke};
use super::view::View;
use crate::history::VoiceIntent;
use crate::texts::{Reply, ReplyKey, Vars, entity_reply, entity_title, reply};
use crate::types::VoiceLanguage;

fn clamp_volume(volume: i64) -> u32 {
    volume.clamp(0, i64::from(VOLUME_MAX)) as u32
}

fn sent(port: &dyn Port, method: &str, args: Value) -> bool {
    match invoke(port, method, args) {
        Ok(_) => true,
        Err(error) => {
            tracing::warn!(method, %error, "voice call failed");
            false
        }
    }
}

fn played(port: &dyn Port, key: Value) -> bool {
    matches!(
        invoke(port, "library.play", json!({"key": key})),
        Ok(Value::Bool(true))
    )
}

fn volume_to(port: &dyn Port, volume: u32) -> bool {
    sent(port, "player.set_volume", json!({"volume": volume}))
}

fn seek_to(port: &dyn Port, seconds: f64) -> bool {
    sent(port, "player.seek", json!({"pos": seconds}))
}

fn liked(port: &dyn Port, before: &View, on: bool) -> bool {
    let Some(urn) = before.urn() else {
        return false;
    };
    before.liked == on || sent(port, "library.like", json!({"urn": urn, "on": on}))
}

pub struct Run<'a> {
    pub cmd: &'a CommandEvent,
    pub entity: Option<&'a EntityEvent>,
    pub port: &'a dyn Port,
    pub before: &'a View,
    pub language: VoiceLanguage,
}

impl Run<'_> {
    fn say(&self, key: ReplyKey, vars: &Vars) -> Reply {
        reply(self.language, key, vars)
    }

    fn number(&self, key: ReplyKey, n: u32) -> Reply {
        self.say(key, &Vars::number(n))
    }

    fn start(&self, entity: &EntityEvent) -> Option<Reply> {
        played(self.port, entity_key(entity)?)
            .then(|| entity_reply(self.language, entity.kind, &entity.name, &entity.artist))
    }

    fn queue(&self, entity: &EntityEvent) -> Option<Reply> {
        let key = entity_key(entity)?;
        let title = entity_title(entity.kind, &entity.name, &entity.artist);
        self.port
            .enqueue(key)
            .then(|| self.say(ReplyKey::QueueAdd, &Vars::named(&title)))
    }

    fn list(&self, key: Option<Value>, said: ReplyKey) -> Option<Reply> {
        played(self.port, key?).then(|| self.say(said, &Vars::default()))
    }

    fn plain(&self, method: &str, said: ReplyKey) -> Option<Reply> {
        sent(self.port, method, Value::Null).then(|| self.say(said, &Vars::default()))
    }

    fn volume(&self, volume: u32, said: ReplyKey) -> Option<Reply> {
        volume_to(self.port, volume).then(|| self.number(said, volume))
    }

    fn flag(&self, method: &str, args: Value, said: ReplyKey) -> Option<Reply> {
        sent(self.port, method, args).then(|| self.say(said, &Vars::default()))
    }

    fn seek(&self, to: f64, said: ReplyKey, n: u32) -> Option<Reply> {
        seek_to(self.port, to).then(|| self.number(said, n))
    }

    pub fn perform(&self) -> Option<Reply> {
        use ReplyKey as K;
        use VoiceIntent as I;
        let (before, n) = (self.before, self.cmd.number);
        let position = before.position;
        let volume = i64::from(before.volume);
        match intent_of(self.cmd.intent) {
            I::Play => self.start(self.entity?),
            I::QueueAdd => self.queue(self.entity?),
            I::PlayLikes => self.list(Some(json!({"list": "likes"})), K::PlayLikes),
            I::PlayWave => self.list(Some(json!({"list": "homeWave"})), K::PlayWave),
            I::PlaySimilar => self.list(similar_key(before), K::PlaySimilar),
            I::Pause => self.plain("player.pause", K::Pause),
            I::Stop => self.plain("player.pause", K::Stop),
            I::Resume => self.plain("player.resume", K::Resume),
            I::Next => self.plain("player.next", K::Next),
            I::Previous => self.plain("player.prev", K::Previous),
            I::SeekForward => {
                let step = n.unwrap_or(SEEK_SECONDS);
                self.seek(position + f64::from(step), K::SeekForward, step)
            }
            I::SeekBackward => {
                let step = n.unwrap_or(SEEK_SECONDS);
                self.seek((position - f64::from(step)).max(0.0), K::SeekBackward, step)
            }
            I::SeekTo => self.seek(f64::from(n?), K::SeekTo, n?),
            I::VolumeSet => self.volume(clamp_volume(i64::from(n?)), K::VolumeSet),
            I::VolumeUp => {
                let step = i64::from(n.unwrap_or(VOLUME_STEP));
                self.volume(clamp_volume(volume + step), K::VolumeUp)
            }
            I::VolumeDown => {
                let step = i64::from(n.unwrap_or(VOLUME_STEP));
                self.volume(clamp_volume(volume - step), K::VolumeDown)
            }
            I::Mute => volume_to(self.port, 0).then(|| self.say(K::Mute, &Vars::default())),
            I::Unmute => {
                let back = match before.muted_volume {
                    0 => UNMUTE_FALLBACK,
                    kept => kept,
                };
                (before.volume != 0 || volume_to(self.port, back))
                    .then(|| self.say(K::Unmute, &Vars::default()))
            }
            I::Like => liked(self.port, before, true).then(|| self.say(K::Like, &Vars::default())),
            I::Unlike => {
                liked(self.port, before, false).then(|| self.say(K::Unlike, &Vars::default()))
            }
            I::ShuffleOn => self.flag("player.set_shuffle", json!({"on": true}), K::ShuffleOn),
            I::ShuffleOff => self.flag("player.set_shuffle", json!({"on": false}), K::ShuffleOff),
            I::RepeatOne => self.flag("player.set_repeat", json!({"mode": "one"}), K::RepeatOne),
            I::RepeatAll => self.flag("player.set_repeat", json!({"mode": "all"}), K::RepeatAll),
            I::RepeatOff => self.flag("player.set_repeat", json!({"mode": "off"}), K::RepeatOff),
            I::NowPlaying | I::Undo | I::Help | I::None => None,
        }
    }
}
