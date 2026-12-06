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
pub enum StreamMsg {
    Listen { streams: Vec<String> },
    Unlisten { streams: Vec<String> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StreamsMsg {
    Streams { ids: BTreeMap<String, u8> },
}

struct Live {
    name: String,
    task: AbortHandle,
}

pub struct Streams {
    app: App,
    scope: Scope,
    live: HashMap<u8, Live>,
    frames: mpsc::Sender<Bytes>,
}

impl Streams {
    pub fn new(app: App, scope: Scope) -> (Self, mpsc::Receiver<Bytes>) {
        let (frames, receiver) = mpsc::channel(BACKLOG);
        let streams = Self {
            app,
            scope,
            live: HashMap::new(),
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
            let Some(id) = (1..=u8::MAX).find(|id| !self.live.contains_key(id)) else {
                continue;
            };
            let Some(mut listener) = self.app.listen(self.scope, &name) else {
                continue;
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
            ids.insert(name.clone(), id);
            self.live.insert(
                id,
                Live {
                    name,
                    task: task.abort_handle(),
                },
            );
        }
        StreamsMsg::Streams { ids }
    }

    pub fn unlisten(&mut self, names: &[String]) {
        for name in names {
            if let Some(id) = self.id_of(name)
                && let Some(live) = self.live.remove(&id)
            {
                live.task.abort();
            }
        }
    }

    fn id_of(&self, name: &str) -> Option<u8> {
        self.live
            .iter()
            .find(|(_, live)| live.name == name)
            .map(|(id, _)| *id)
    }
}

impl Drop for Streams {
    fn drop(&mut self) {
        for live in self.live.values() {
            live.task.abort();
        }
    }
}
