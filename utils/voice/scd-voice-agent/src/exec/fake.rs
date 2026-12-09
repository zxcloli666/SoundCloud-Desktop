use std::collections::HashSet;
use std::sync::{Mutex, PoisonError};

use sc_player::SavedQueue;
use serde_json::{Value, json};
use voice_engine::{CommandEvent, DecisionEvent, EntityEvent, ScoredEvent, Source};

use super::port::Port;
use super::view::{Playing, Repeat, View};

pub struct Fake {
    pub calls: Mutex<Vec<(String, Value)>>,
    pub enqueued: Mutex<Vec<Value>>,
    pub view: Mutex<View>,
    pub missing: Mutex<HashSet<String>>,
    pub plays: Mutex<bool>,
}

pub fn track(n: u32) -> Playing {
    Playing {
        urn: format!("soundcloud:tracks:{n}"),
        title: format!("Title {n}"),
        artist: format!("Artist {n}"),
        duration: 200.0,
    }
}

pub fn playing_view() -> View {
    View {
        track: Some(track(1)),
        queue: (1..=3).map(|n| track(n).urn).collect(),
        position: 42.0,
        playing: true,
        volume: 50,
        muted_volume: 0,
        ..View::default()
    }
}

impl Fake {
    pub fn new(view: View) -> Self {
        Self {
            calls: Mutex::default(),
            enqueued: Mutex::default(),
            view: Mutex::new(view),
            missing: Mutex::default(),
            plays: Mutex::new(true),
        }
    }

    pub fn calls(&self) -> Vec<(String, Value)> {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn change(&self, change: impl FnOnce(&mut View)) {
        change(&mut self.view.lock().unwrap_or_else(PoisonError::into_inner));
    }
}

impl Port for Fake {
    fn view(&self) -> View {
        self.view
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn saved(&self) -> Option<SavedQueue> {
        None
    }

    fn restore(&self, _: SavedQueue, _: bool) {}

    fn has(&self, method: &str) -> bool {
        !self
            .missing
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains(method)
    }

    fn call(&self, method: &str, args: Value) -> Result<Value, String> {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((method.to_owned(), args.clone()));
        match method {
            "player.pause" => self.change(|v| v.playing = false),
            "player.resume" => self.change(|v| v.playing = true),
            "player.seek" => self.change(|v| v.position = args["pos"].as_f64().unwrap_or(0.0)),
            "player.set_volume" => {
                self.change(|v| v.volume = args["volume"].as_f64().unwrap_or(0.0).round() as u32)
            }
            "player.set_rate" => {
                self.change(|v| {
                    v.rate = sc_player::clamp_rate(args["rate"].as_f64().unwrap_or(1.0))
                });
            }
            "player.reset_rate" => self.change(|v| v.rate = sc_player::RATE_DEFAULT),
            "player.set_shuffle" => {
                self.change(|v| v.shuffle = args["on"].as_bool().unwrap_or(false))
            }
            "player.set_repeat" => self.change(|v| {
                v.repeat = match args["mode"].as_str() {
                    Some("one") => Repeat::One,
                    Some("all") => Repeat::All,
                    _ => Repeat::Off,
                }
            }),
            "library.like" => self.change(|v| v.liked = args["on"].as_bool().unwrap_or(false)),
            "player.next" => self.change(|v| {
                v.track = Some(track(2));
                v.position = 0.0;
            }),
            "library.play" => {
                if !*self.plays.lock().unwrap_or_else(PoisonError::into_inner) {
                    return Ok(json!(false));
                }
                self.change(|v| {
                    v.track = Some(track(9));
                    v.queue = vec![track(9).urn, track(10).urn];
                    v.playing = true;
                    v.position = 0.0;
                });
                return Ok(json!(true));
            }
            _ => {}
        }
        Ok(Value::Null)
    }

    fn enqueue(&self, key: Value) -> bool {
        self.enqueued
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(key);
        self.change(|v| v.queue.push(track(11).urn));
        true
    }
}

pub fn entity(kind: &'static str, id: &str, name: &str, artist: &str) -> EntityEvent {
    EntityEvent {
        kind,
        name: name.to_owned(),
        artist: artist.to_owned(),
        popularity: 0,
        id: id.to_owned(),
    }
}

pub fn command(
    intent: &'static str,
    number: Option<u32>,
    decision: Option<DecisionEvent>,
) -> CommandEvent {
    CommandEvent {
        id: "c1".into(),
        source: Source::Typed,
        heard: "слова".into(),
        normalized: "слова".into(),
        intent,
        kind_hint: None,
        number,
        decision,
        chatless: false,
        candidates: Vec::new(),
        group: None,
        step: None,
        steps: None,
    }
}

pub fn act(entity: EntityEvent) -> DecisionEvent {
    DecisionEvent::Act {
        pick: ScoredEvent {
            entity,
            score: 1.0,
            said: None,
        },
    }
}
