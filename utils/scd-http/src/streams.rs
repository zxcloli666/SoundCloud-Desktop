use std::collections::{BTreeMap, HashMap};

use axum::body::Bytes;
use sc_app::{App, Scope};
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use tokio::task::AbortHandle;
use ts_rs::TS;

const BACKLOG: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WsControl {
    Listen {
        streams: Vec<String>,
    },
    Unlisten {
        streams: Vec<String>,
    },
    Visibility {
        visible: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        surface: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StreamsMsg {
    Streams { ids: BTreeMap<String, u8> },
}

pub struct Streams {
    app: App,
    scope: Scope,
    wanted: HashMap<u8, String>,
    live: HashMap<u8, AbortHandle>,
    paused: bool,
    frames: mpsc::Sender<Bytes>,
}

impl Streams {
    pub fn new(app: App, scope: Scope) -> (Self, mpsc::Receiver<Bytes>) {
        let (frames, receiver) = mpsc::channel(BACKLOG);
        let streams = Self {
            app,
            scope,
            wanted: HashMap::new(),
            live: HashMap::new(),
            paused: false,
            frames,
        };
        (streams, receiver)
    }

    pub fn listen(&mut self, names: Vec<String>) -> StreamsMsg {
        let mut ids = BTreeMap::new();
        for name in names {
            if let Some(id) = self.id_of(&name) {
                ids.insert(name, id);
                continue;
            }
            if !self.app.has_stream(self.scope, &name) {
                continue;
            }
            let Some(id) = (1..=u8::MAX).find(|id| !self.wanted.contains_key(id)) else {
                continue;
            };
            if !self.paused && !self.attach(id, &name) {
                continue;
            }
            ids.insert(name.clone(), id);
            self.wanted.insert(id, name);
        }
        StreamsMsg::Streams { ids }
    }

    pub fn unlisten(&mut self, names: &[String]) {
        for name in names {
            if let Some(id) = self.id_of(name) {
                self.wanted.remove(&id);
                if let Some(task) = self.live.remove(&id) {
                    task.abort();
                }
            }
        }
    }

    pub fn set_paused(&mut self, paused: bool) {
        if self.paused == paused {
            return;
        }
        self.paused = paused;
        if paused {
            for (_, task) in self.live.drain() {
                task.abort();
            }
            return;
        }
        let entries: Vec<(u8, String)> = self
            .wanted
            .iter()
            .map(|(id, name)| (*id, name.clone()))
            .collect();
        for (id, name) in entries {
            self.attach(id, &name);
        }
    }

    fn attach(&mut self, id: u8, name: &str) -> bool {
        let Some(mut listener) = self.app.listen(self.scope, name) else {
            return false;
        };
        let frames = self.frames.clone();
        let task = self.app.runtime().spawn(async move {
            while let Some(frame) = listener.next().await {
                let mut bytes = Vec::with_capacity(frame.len() + 1);
                bytes.push(id);
                bytes.extend_from_slice(&frame);
                if frames.send(Bytes::from(bytes)).await.is_err() {
                    return;
                }
            }
        });
        self.live.insert(id, task.abort_handle());
        true
    }

    fn id_of(&self, name: &str) -> Option<u8> {
        self.wanted
            .iter()
            .find(|(_, live)| live.as_str() == name)
            .map(|(id, _)| *id)
    }
}

impl Drop for Streams {
    fn drop(&mut self) {
        for task in self.live.values() {
            task.abort();
        }
    }
}
