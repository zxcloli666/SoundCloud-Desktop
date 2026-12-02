use std::future::Future;
use std::sync::{Arc, Mutex, PoisonError};

use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot};
use voice_chat::ChatEvent;

use super::stream::Refused;

pub fn starts_ahead(heard: &str, chat_on: bool, resting: bool) -> bool {
    chat_on && !resting && !heard.trim().is_empty()
}

#[derive(Default)]
struct Buffer {
    held: Vec<ChatEvent>,
    listener: Option<mpsc::UnboundedSender<ChatEvent>>,
    dropped: bool,
}

struct Pending {
    id: String,
    buffer: Arc<Mutex<Buffer>>,
    closed: oneshot::Receiver<Result<(), Refused>>,
    cancel: Box<dyn FnOnce() + Send>,
}

pub struct Adopted {
    buffer: Arc<Mutex<Buffer>>,
    closed: oneshot::Receiver<Result<(), Refused>>,
}

impl Adopted {
    pub async fn run(self, tx: mpsc::UnboundedSender<ChatEvent>) -> Result<(), Refused> {
        let held = {
            let mut buf = self.buffer.lock().unwrap_or_else(PoisonError::into_inner);
            let held = std::mem::take(&mut buf.held);
            buf.listener = Some(tx.clone());
            held
        };
        for event in held {
            if tx.send(event).is_err() {
                break;
            }
            tokio::task::yield_now().await;
        }
        self.closed.await.unwrap_or(Err(Refused::NETWORK))
    }
}

#[derive(Default)]
pub struct Ahead {
    current: Mutex<Option<Pending>>,
}

impl Ahead {
    pub fn start<F, Fut>(
        &self,
        rt: &Handle,
        id: String,
        send: F,
        cancel: impl FnOnce() + Send + 'static,
    ) where
        F: FnOnce(mpsc::UnboundedSender<ChatEvent>) -> Fut + Send + 'static,
        Fut: Future<Output = Result<(), Refused>> + Send + 'static,
    {
        self.leave();
        let buffer = Arc::new(Mutex::new(Buffer::default()));
        let (done_tx, done_rx) = oneshot::channel();
        let (ev_tx, mut ev_rx) = mpsc::unbounded_channel();
        let forward = buffer.clone();
        rt.spawn(async move {
            while let Some(event) = ev_rx.recv().await {
                let mut buf = forward.lock().unwrap_or_else(PoisonError::into_inner);
                if buf.dropped {
                    continue;
                }
                if let Some(listener) = &buf.listener {
                    let _ = listener.send(event);
                } else {
                    buf.held.push(event);
                }
            }
        });
        rt.spawn(async move {
            let res = send(ev_tx).await;
            let _ = done_tx.send(res);
        });
        *self.current.lock().unwrap_or_else(PoisonError::into_inner) = Some(Pending {
            id,
            buffer,
            closed: done_rx,
            cancel: Box::new(cancel),
        });
    }

    pub fn keep_only(&self, id: &str) {
        let drop_it = self
            .current
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .is_some_and(|pending| pending.id != id);
        if drop_it {
            self.leave();
        }
    }

    pub fn drop_id(&self, id: &str) {
        let drop_it = self
            .current
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .is_some_and(|pending| pending.id == id);
        if drop_it {
            self.leave();
        }
    }

    pub fn take(&self, id: &str) -> Option<Adopted> {
        let mut slot = self.current.lock().unwrap_or_else(PoisonError::into_inner);
        if slot.as_ref().is_some_and(|pending| pending.id == id) {
            let pending = slot.take()?;
            Some(Adopted {
                buffer: pending.buffer,
                closed: pending.closed,
            })
        } else {
            None
        }
    }

    pub fn leave(&self) {
        let pending = self
            .current
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(pending) = pending {
            {
                let mut buf = pending
                    .buffer
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner);
                buf.dropped = true;
                buf.listener = None;
                buf.held.clear();
            }
            (pending.cancel)();
        }
    }
}
