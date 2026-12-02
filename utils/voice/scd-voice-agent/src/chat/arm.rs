use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::runtime::Handle;
use tokio::task::AbortHandle;

use crate::handle::Clock;
use crate::live::VoiceChat;
use crate::shown::Shown;

pub const DISARM: Duration = Duration::from_secs(4);

#[derive(Default)]
struct State {
    version: u64,
    timer: Option<AbortHandle>,
}

#[derive(Clone)]
pub(crate) struct NotesArm {
    chat: Shown<VoiceChat>,
    state: Arc<Mutex<State>>,
    rt: Handle,
    clock: Clock,
}

impl NotesArm {
    pub(crate) fn new(chat: Shown<VoiceChat>, rt: Handle, clock: Clock) -> Self {
        Self {
            chat,
            state: Arc::default(),
            rt,
            clock,
        }
    }

    pub(crate) fn arm(&self) {
        let mut state = self.lock();
        if let Some(timer) = state.timer.take() {
            timer.abort();
        }
        state.version += 1;
        let version = state.version;
        let until = (self.clock)() + DISARM.as_millis() as i64;
        self.chat.change(|chat| chat.disarm_until = Some(until));
        let arm = self.clone();
        let task = self.rt.spawn(async move {
            tokio::time::sleep(DISARM).await;
            arm.expire(version);
        });
        state.timer = Some(task.abort_handle());
    }

    pub(crate) fn disarm(&self) {
        let mut state = self.lock();
        if let Some(timer) = state.timer.take() {
            timer.abort();
        }
        state.version += 1;
        self.chat.change(|chat| chat.disarm_until = None);
    }

    pub(crate) fn shutdown(&self) {
        let mut state = self.lock();
        if let Some(timer) = state.timer.take() {
            timer.abort();
        }
        state.version += 1;
    }

    fn expire(&self, version: u64) {
        let mut state = self.lock();
        if state.version != version {
            return;
        }
        state.timer = None;
        self.chat.change(|chat| chat.disarm_until = None);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
