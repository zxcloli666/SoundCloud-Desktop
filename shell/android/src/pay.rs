use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use async_trait::async_trait;
use sc_pay::{PayPageJudge, PayWindow, PayWindowEnd};
use tokio::runtime::Handle;
use tokio::sync::Mutex as AsyncMutex;
use tokio::sync::mpsc::{self, UnboundedSender};

use crate::jni_bridge::JniBridge;

enum PayEvent {
    Done,
    Closed,
    Failed,
}

struct PaySession {
    judge: PayPageJudge,
    runtime: Handle,
    events: UnboundedSender<PayEvent>,
    gate: Arc<AsyncMutex<()>>,
    sequence: Arc<AtomicU64>,
}

static SESSIONS: OnceLock<Mutex<HashMap<u64, PaySession>>> = OnceLock::new();
static NEXT_ID: AtomicU64 = AtomicU64::new(1);
static CURRENT_ID: AtomicU64 = AtomicU64::new(0);

fn sessions() -> &'static Mutex<HashMap<u64, PaySession>> {
    SESSIONS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn remove_session(id: u64) {
    sessions()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(&id);
}

fn send_event(id: u64, event: PayEvent) {
    let sender = sessions()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&id)
        .map(|session| {
            session.sequence.fetch_add(1, Ordering::SeqCst);
            session.events.clone()
        });
    if let Some(sender) = sender {
        let _ = sender.send(event);
    }
}

pub(crate) struct AndroidPayWindow {
    bridge: Arc<JniBridge>,
    runtime: Handle,
}

impl AndroidPayWindow {
    pub(crate) fn new(bridge: Arc<JniBridge>, runtime: Handle) -> Self {
        Self { bridge, runtime }
    }
}

#[async_trait]
impl PayWindow for AndroidPayWindow {
    async fn open(&self, url: String, judge: PayPageJudge) -> PayWindowEnd {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let (sender, mut receiver) = mpsc::unbounded_channel();
        sessions()
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(
                id,
                PaySession {
                    judge,
                    runtime: self.runtime.clone(),
                    events: sender,
                    gate: Arc::new(AsyncMutex::new(())),
                    sequence: Arc::new(AtomicU64::new(0)),
                },
            );
        CURRENT_ID.store(id, Ordering::SeqCst);
        if let Err(error) = self.bridge.pay_open(id, &url) {
            eprintln!("scd-android: pay window failed to open: {error}");
            remove_session(id);
            let _ = CURRENT_ID.compare_exchange(id, 0, Ordering::SeqCst, Ordering::SeqCst);
            return PayWindowEnd::Failed;
        }
        let end = match receiver.recv().await {
            Some(PayEvent::Done) => {
                let _ = self.bridge.pay_close(id);
                PayWindowEnd::Done
            }
            Some(PayEvent::Failed) => PayWindowEnd::Failed,
            _ => PayWindowEnd::Closed,
        };
        remove_session(id);
        let _ = CURRENT_ID.compare_exchange(id, 0, Ordering::SeqCst, Ordering::SeqCst);
        end
    }

    fn close(&self) {
        let id = CURRENT_ID.swap(0, Ordering::SeqCst);
        if id == 0 {
            return;
        }
        send_event(id, PayEvent::Closed);
        let _ = self.bridge.pay_close(id);
    }
}

pub(crate) fn allows(id: u64, url: &str) -> bool {
    sessions()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&id)
        .is_some_and(|session| session.judge.allows(url))
}

pub(crate) fn loaded(id: u64, url: String) {
    let session = {
        let guard = sessions().lock().unwrap_or_else(PoisonError::into_inner);
        guard.get(&id).map(|session| {
            let sequence = session.sequence.fetch_add(1, Ordering::SeqCst) + 1;
            (
                session.judge.clone(),
                session.runtime.clone(),
                session.events.clone(),
                Arc::clone(&session.gate),
                Arc::clone(&session.sequence),
                sequence,
            )
        })
    };
    let Some((judge, runtime, events, gate, sequence_counter, current)) = session else {
        return;
    };
    runtime.spawn(async move {
        let _guard = gate.lock().await;
        if sequence_counter.load(Ordering::SeqCst) != current {
            return;
        }
        if !judge.check(url).await {
            return;
        }
        if sequence_counter.load(Ordering::SeqCst) == current {
            let _ = events.send(PayEvent::Done);
        }
    });
}

pub(crate) fn closed(id: u64) {
    send_event(id, PayEvent::Closed);
}

pub(crate) fn failed(id: u64) {
    send_event(id, PayEvent::Failed);
}
