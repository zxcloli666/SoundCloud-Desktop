use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::runtime::Handle;
use tokio::task::AbortHandle;
use tokio::time::Instant;

use crate::history::VoiceToolMark;
use crate::live::VoiceReply;
use crate::shown::Shown;

pub const REPLY_THROTTLE: Duration = Duration::from_millis(50);

#[derive(Default)]
struct State {
    id: String,
    text: String,
    marks: Vec<VoiceToolMark>,
    done: bool,
    failed: Option<String>,
    cancelled: bool,
    dirty: bool,
    version: u64,
    last_write: Option<Instant>,
    timer: Option<AbortHandle>,
}

#[derive(Clone)]
pub struct LiveReply {
    slice: Shown<VoiceReply>,
    state: Arc<Mutex<State>>,
    rt: Handle,
}

impl LiveReply {
    pub fn new(slice: Shown<VoiceReply>, rt: Handle) -> Self {
        Self {
            slice,
            state: Arc::default(),
            rt,
        }
    }

    pub fn open(&self, id: &str, initial: &str) {
        let snapshot = {
            let mut state = self.lock();
            if let Some(timer) = state.timer.take() {
                timer.abort();
            }
            state.version += 1;
            state.id = id.to_owned();
            state.text = initial.to_owned();
            state.marks.clear();
            state.done = false;
            state.failed = None;
            state.cancelled = false;
            state.dirty = false;
            state.last_write = Some(Instant::now());
            view(&state)
        };
        self.slice.put(snapshot);
    }

    pub fn append(&self, id: &str, delta: &str) {
        if delta.is_empty() {
            return;
        }
        let flush_now = {
            let mut state = self.lock();
            if state.cancelled || state.id != id {
                return;
            }
            state.text.push_str(delta);
            state.dirty = true;
            let ready = state
                .last_write
                .is_none_or(|at| at.elapsed() >= REPLY_THROTTLE);
            if ready {
                if let Some(timer) = state.timer.take() {
                    timer.abort();
                }
                state.dirty = false;
                state.last_write = Some(Instant::now());
                Some(view(&state))
            } else {
                if state.timer.is_none() {
                    let wait = REPLY_THROTTLE
                        .saturating_sub(state.last_write.map_or(Duration::ZERO, |at| at.elapsed()));
                    let deadline = Instant::now() + wait;
                    let version = state.version;
                    let live = self.clone();
                    let task = self.rt.spawn(async move {
                        tokio::time::sleep_until(deadline).await;
                        live.flush_version(version);
                    });
                    state.timer = Some(task.abort_handle());
                }
                None
            }
        };
        if let Some(snapshot) = flush_now {
            self.slice.put(snapshot);
        }
    }

    pub fn mark(&self, id: &str, mark: VoiceToolMark) {
        let snapshot = {
            let mut state = self.lock();
            if state.cancelled || state.id != id {
                return;
            }
            if let Some(timer) = state.timer.take() {
                timer.abort();
            }
            state.marks.push(mark);
            state.dirty = false;
            state.last_write = Some(Instant::now());
            view(&state)
        };
        self.slice.put(snapshot);
    }

    pub fn finish(&self, id: &str, failed: Option<String>) {
        let snapshot = {
            let mut state = self.lock();
            if state.cancelled || state.id != id {
                return;
            }
            if let Some(timer) = state.timer.take() {
                timer.abort();
            }
            state.done = true;
            state.failed = failed;
            state.dirty = false;
            state.last_write = Some(Instant::now());
            view(&state)
        };
        self.slice.put(snapshot);
    }

    pub fn cancel(&self, id: &str) {
        let mut state = self.lock();
        if state.id == id || id.is_empty() {
            state.cancelled = true;
            state.dirty = false;
            if let Some(timer) = state.timer.take() {
                timer.abort();
            }
        }
    }

    pub fn shutdown(&self) {
        let mut state = self.lock();
        state.cancelled = true;
        if let Some(timer) = state.timer.take() {
            timer.abort();
        }
    }

    fn flush_version(&self, version: u64) {
        let snapshot = {
            let mut state = self.lock();
            state.timer = None;
            if state.cancelled || !state.dirty || state.version != version {
                return;
            }
            state.dirty = false;
            state.last_write = Some(Instant::now());
            view(&state)
        };
        self.slice.put(snapshot);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn view(state: &State) -> VoiceReply {
    VoiceReply {
        id: state.id.clone(),
        text: state.text.clone(),
        marks: state.marks.clone(),
        done: state.done,
        failed: state.failed.clone(),
    }
}
