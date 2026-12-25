use sc_library::LibraryToggle;
use sc_player::{PlayerRepeat, PlayerSeek, PlayerShuffle, PlayerVolume, RepeatMode, SavedQueue};
use serde_json::Value;

use super::port::{Port, invoke};
use super::view::{Repeat, View};
use crate::history::VoiceIntent;

pub const TTL_MS: i64 = 30 * 60 * 1000;
pub const STACK_CAP: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scope {
    Track,
    Playing,
    Position,
    Volume,
    Like,
    Shuffle,
    Repeat,
    Queue,
}

pub fn scope_of(intent: VoiceIntent) -> &'static [Scope] {
    use VoiceIntent::*;
    match intent {
        Play | PlayLikes | PlayWave | PlaySimilar | Next | Previous => &[Scope::Track],
        Pause | Resume | Stop => &[Scope::Playing],
        SeekForward | SeekBackward | SeekTo => &[Scope::Position],
        VolumeUp | VolumeDown | VolumeSet | Mute | Unmute => &[Scope::Volume],
        Like | Unlike => &[Scope::Like],
        ShuffleOn | ShuffleOff => &[Scope::Shuffle],
        RepeatOne | RepeatAll | RepeatOff => &[Scope::Repeat],
        QueueAdd => &[Scope::Queue],
        NowPlaying | Recognize | Undo | Help | None => &[],
    }
}

pub fn keeps_queue(scope: &[Scope]) -> bool {
    scope
        .iter()
        .any(|s| matches!(s, Scope::Track | Scope::Queue))
}

pub struct Step {
    pub scope: &'static [Scope],
    pub before: View,
    pub after: View,
    pub saved: Option<SavedQueue>,
}

pub struct Entry {
    pub id: String,
    pub at: i64,
    pub steps: Vec<Step>,
}

#[derive(Default)]
pub struct Stack(Vec<Entry>);

fn holds(scope: Scope, step: &Step, now: &View) -> bool {
    let (before, after) = (&step.before, &step.after);
    match scope {
        Scope::Track => {
            let Some(started) = after.urn() else {
                return false;
            };
            now.queue.first() == after.queue.first() && now.queue.iter().any(|urn| urn == started)
        }
        Scope::Playing => now.same_track(after) && now.playing == after.playing,
        Scope::Position => now.same_track(after),
        Scope::Volume => now.volume == after.volume,
        Scope::Like => now.same_track(after) && now.liked == after.liked,
        Scope::Shuffle => now.shuffle == after.shuffle,
        Scope::Repeat => now.repeat == after.repeat,
        Scope::Queue => {
            let added: Vec<&String> = after
                .queue
                .iter()
                .filter(|urn| !before.queue.contains(urn))
                .collect();
            !added.is_empty() && added.iter().all(|urn| now.queue.contains(urn))
        }
    }
}

pub fn still_valid(entry: &Entry, at: i64, now: &View) -> bool {
    if at - entry.at > TTL_MS {
        return false;
    }
    let mut checked: Vec<Scope> = Vec::new();
    for step in entry.steps.iter().rev() {
        for &scope in step.scope {
            if checked.contains(&scope) {
                continue;
            }
            checked.push(scope);
            if !holds(scope, step, now) {
                return false;
            }
        }
    }
    !checked.is_empty()
}

impl Stack {
    pub fn push(&mut self, id: &str, step: Step, at: i64) {
        match self.0.last_mut() {
            Some(top) if top.id == id => top.steps.push(step),
            _ => {
                self.0.push(Entry {
                    id: id.to_owned(),
                    at,
                    steps: vec![step],
                });
                if self.0.len() > STACK_CAP {
                    self.0.remove(0);
                }
            }
        }
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn top_valid(&self, at: i64, now: &View) -> Option<&Entry> {
        self.0.last().filter(|entry| still_valid(entry, at, now))
    }

    pub fn valid(&self, id: &str, at: i64, now: &View) -> bool {
        self.0
            .iter()
            .any(|entry| entry.id == id && still_valid(entry, at, now))
    }

    pub fn take(&mut self, id: &str) -> Option<Entry> {
        let at = self.0.iter().position(|entry| entry.id == id)?;
        Some(self.0.remove(at))
    }

    pub fn forget_stale(&mut self, at: i64) {
        self.0.retain(|entry| at - entry.at <= TTL_MS);
    }
}

fn restore(step: Step, port: &dyn Port) {
    let Step {
        scope,
        before,
        mut saved,
        ..
    } = step;
    for part in scope {
        let done = match part {
            Scope::Track | Scope::Queue => {
                if let Some(saved) = saved.take() {
                    port.restore(saved, before.playing);
                }
                Ok(())
            }
            Scope::Playing => {
                let method = if before.playing {
                    "player.resume"
                } else {
                    "player.pause"
                };
                invoke(port, method, Value::Null).map(drop)
            }
            Scope::Position => invoke(
                port,
                "player.seek",
                serde_json::to_value(PlayerSeek {
                    pos: before.position,
                })
                .unwrap_or(Value::Null),
            )
            .map(drop),
            Scope::Volume => invoke(
                port,
                "player.set_volume",
                serde_json::to_value(PlayerVolume {
                    volume: f64::from(before.volume),
                })
                .unwrap_or(Value::Null),
            )
            .map(drop),
            Scope::Like => match before.urn() {
                Some(urn) => invoke(
                    port,
                    "library.like",
                    serde_json::to_value(LibraryToggle {
                        urn: urn.to_owned(),
                        on: before.liked,
                    })
                    .unwrap_or(Value::Null),
                )
                .map(drop),
                None => Ok(()),
            },
            Scope::Shuffle => invoke(
                port,
                "player.set_shuffle",
                serde_json::to_value(PlayerShuffle { on: before.shuffle }).unwrap_or(Value::Null),
            )
            .map(drop),
            Scope::Repeat => invoke(
                port,
                "player.set_repeat",
                serde_json::to_value(PlayerRepeat {
                    mode: match before.repeat {
                        Repeat::Off => RepeatMode::Off,
                        Repeat::One => RepeatMode::One,
                        Repeat::All => RepeatMode::All,
                    },
                })
                .unwrap_or(Value::Null),
            )
            .map(drop),
        };
        if let Err(error) = done {
            tracing::warn!(%error, "voice undo step failed");
        }
    }
}

pub fn revert(entry: Entry, port: &dyn Port) {
    for step in entry.steps.into_iter().rev() {
        restore(step, port);
    }
}
