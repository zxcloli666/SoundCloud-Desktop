use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use voice_engine::{Ask, Candidates, Catalog, Clip, Said, Server};
use voice_nlu::{Kind, Variant};

#[derive(Clone, Copy)]
pub enum Answer {
    Tone,
    Late(Duration),
    Down(&'static str),
    Hold,
}

pub const SERVED: usize = 12_000;
pub const REVISION: &str = "1";

pub struct FakeServer {
    pub answer: Answer,
    pub asked: Mutex<Vec<(String, String, bool)>>,
    pub let_go: AtomicBool,
    pub revision: Mutex<Option<String>>,
}

impl FakeServer {
    pub fn new(answer: Answer) -> Arc<FakeServer> {
        Arc::new(FakeServer {
            answer,
            asked: Mutex::default(),
            let_go: AtomicBool::new(false),
            revision: Mutex::new(Some(REVISION.into())),
        })
    }

    pub fn names(&self, revision: Option<&str>) {
        *self.revision.lock().unwrap() = revision.map(String::from);
    }

    fn tone(&self) -> Said {
        Said {
            clip: tone(),
            revision: self.revision.lock().unwrap().clone(),
        }
    }

    pub fn asked(&self) -> Vec<(String, String, bool)> {
        self.asked.lock().unwrap().clone()
    }
}

impl Server for FakeServer {
    fn say(&self, ask: &Ask, wanted: &dyn Fn() -> bool) -> Result<Said, String> {
        let asked = (ask.voice.to_string(), ask.text.to_string(), ask.kept);
        self.asked.lock().unwrap().push(asked);
        match self.answer {
            Answer::Tone => Ok(self.tone()),
            Answer::Late(after) => {
                std::thread::sleep(after);
                Ok(self.tone())
            }
            Answer::Down(code) => Err(code.into()),
            Answer::Hold => {
                while wanted() {
                    std::thread::sleep(Duration::from_millis(5));
                }
                self.let_go.store(true, Ordering::Relaxed);
                Err("cancelled".into())
            }
        }
    }
}

fn tone() -> Clip {
    Clip {
        samples: vec![0.25; SERVED],
        rate: 24_000,
    }
}

pub struct Offline;

impl Catalog for Offline {
    fn candidates(&self, _: &[Variant], _: &[Kind]) -> Result<Candidates, String> {
        Err("offline".into())
    }
}
