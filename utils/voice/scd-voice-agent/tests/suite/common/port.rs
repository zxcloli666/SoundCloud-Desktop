use std::sync::{Arc, Mutex};

use sc_player::SavedQueue;
use scd_voice_agent::{Answer, Later, Lists, Playing, Port, Repeat, Source, View, VoiceLanguage};
use serde_json::{Value, json};

pub struct Fake {
    pub calls: Mutex<Vec<(String, Value)>>,
    pub view: Mutex<View>,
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

pub fn fake() -> Arc<Fake> {
    Arc::new(Fake {
        calls: Mutex::default(),
        view: Mutex::new(View {
            track: Some(track(1)),
            queue: vec![track(1).urn, track(2).urn],
            position: 30.0,
            playing: true,
            volume: 50,
            ..View::default()
        }),
        plays: Mutex::new(true),
    })
}

impl Fake {
    pub fn calls(&self) -> Vec<(String, Value)> {
        self.calls.lock().unwrap().clone()
    }

    pub fn methods(&self) -> Vec<String> {
        self.calls().into_iter().map(|(method, _)| method).collect()
    }

    fn change(&self, change: impl FnOnce(&mut View)) {
        change(&mut self.view.lock().unwrap());
    }
}

impl Port for Fake {
    fn view(&self) -> View {
        self.view.lock().unwrap().clone()
    }

    fn saved(&self) -> Option<SavedQueue> {
        None
    }

    fn restore(&self, _: SavedQueue, _: bool) {}

    fn has(&self, _: &str) -> bool {
        true
    }

    fn call(&self, method: &str, args: Value) -> Result<Value, String> {
        self.calls
            .lock()
            .unwrap()
            .push((method.to_owned(), args.clone()));
        match method {
            "player.pause" => self.change(|v| v.playing = false),
            "player.resume" => self.change(|v| v.playing = true),
            "player.next" => self.change(|v| v.track = Some(track(2))),
            "player.set_volume" => {
                self.change(|v| v.volume = args["volume"].as_f64().unwrap_or(0.0).round() as u32)
            }
            "player.set_rate" => {
                self.change(|v| {
                    v.rate = sc_player::clamp_rate(args["rate"].as_f64().unwrap_or(1.0))
                });
            }
            "player.reset_rate" => self.change(|v| v.rate = sc_player::RATE_DEFAULT),
            "player.set_repeat" => self.change(|v| v.repeat = Repeat::All),
            "library.play" => {
                if !*self.plays.lock().unwrap() {
                    return Ok(json!(false));
                }
                self.change(|v| {
                    v.track = Some(track(9));
                    v.queue = vec![track(9).urn];
                });
                return Ok(json!(true));
            }
            _ => {}
        }
        Ok(Value::Null)
    }

    fn enqueue(&self, key: Value) -> bool {
        self.calls.lock().unwrap().push(("enqueue".into(), key));
        true
    }
}

pub struct NoLists;

impl Source for NoLists {
    fn lists(&self) -> Later<'_, Option<Lists>> {
        Box::pin(async { None })
    }

    fn ask(&self, _: VoiceLanguage, _: Vec<String>) -> Later<'_, Option<Answer>> {
        Box::pin(async { None })
    }
}
