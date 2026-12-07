use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::runtime::Handle;
use tokio::task::AbortHandle;

use crate::handle::VoiceHandle;

pub const CONFIRM_MS: Duration = Duration::from_secs(10);

#[derive(Default)]
struct State {
    version: u64,
    pending_at: Option<i64>,
    timer: Option<AbortHandle>,
}

#[derive(Clone)]
pub struct WakeConfirm {
    voice: VoiceHandle,
    rt: Handle,
    timeout: Duration,
    state: Arc<Mutex<State>>,
}

impl WakeConfirm {
    pub fn new(voice: VoiceHandle, rt: Handle) -> Self {
        Self::with_timeout(voice, rt, CONFIRM_MS)
    }

    pub fn with_timeout(voice: VoiceHandle, rt: Handle, timeout: Duration) -> Self {
        Self {
            voice,
            rt,
            timeout,
            state: Arc::default(),
        }
    }

    pub fn heard(&self) {
        let mut state = self.lock();
        if let Some(timer) = state.timer.take() {
            timer.abort();
        }
        state.version += 1;
        let version = state.version;
        let at = self.voice.now();
        state.pending_at = Some(at);
        let this = self.clone();
        let timeout = self.timeout;
        let task = self.rt.spawn(async move {
            tokio::time::sleep(timeout).await;
            this.expire(version);
        });
        state.timer = Some(task.abort_handle());
    }

    pub fn confirmed(&self) {
        let at = {
            let mut state = self.lock();
            if let Some(timer) = state.timer.take() {
                timer.abort();
            }
            state.version += 1;
            state.pending_at.take()
        };
        if let Some(at) = at {
            self.voice.mark_wake_at(at, true);
        }
    }

    pub fn shutdown(&self) {
        let mut state = self.lock();
        if let Some(timer) = state.timer.take() {
            timer.abort();
        }
        state.pending_at = None;
        state.version += 1;
    }

    fn expire(&self, version: u64) {
        let at = {
            let mut state = self.lock();
            if state.version != version {
                return;
            }
            state.timer = None;
            state.pending_at.take()
        };
        if let Some(at) = at {
            self.voice.mark_wake_at(at, false);
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
