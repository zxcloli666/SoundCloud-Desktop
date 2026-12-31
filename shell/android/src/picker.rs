use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

use tokio::sync::oneshot;

pub(crate) enum PickOutcome {
    Paths(Vec<PathBuf>),
    Error(String),
}

pub(crate) struct PickerGuard {
    id: u32,
}

impl PickerGuard {
    pub(crate) fn new(id: u32) -> Self {
        Self { id }
    }
}

impl Drop for PickerGuard {
    fn drop(&mut self) {
        PickerInbox::global().cancel(self.id);
    }
}

pub(crate) struct PickerInbox {
    next_id: AtomicU32,
    waiters: Mutex<HashMap<u32, oneshot::Sender<PickOutcome>>>,
}

static INBOX: OnceLock<PickerInbox> = OnceLock::new();

impl PickerInbox {
    pub(crate) fn global() -> &'static Self {
        INBOX.get_or_init(|| Self {
            next_id: AtomicU32::new(1),
            waiters: Mutex::new(HashMap::new()),
        })
    }

    pub(crate) fn register(&self) -> (u32, oneshot::Receiver<PickOutcome>) {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = oneshot::channel();
        self.waiters
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(id, tx);
        (id, rx)
    }

    pub(crate) fn cancel(&self, id: u32) {
        self.waiters
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&id);
    }

    pub(crate) fn complete(&self, id: u32, outcome: PickOutcome) {
        let sender = self
            .waiters
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&id);
        if let Some(sender) = sender {
            let _ = sender.send(outcome);
        }
    }

    pub(crate) fn fail_all(&self, error: &str) {
        let waiters = {
            let mut guard = self.waiters.lock().unwrap_or_else(PoisonError::into_inner);
            std::mem::take(&mut *guard)
        };
        for (_, sender) in waiters {
            let _ = sender.send(PickOutcome::Error(error.to_owned()));
        }
    }
}
