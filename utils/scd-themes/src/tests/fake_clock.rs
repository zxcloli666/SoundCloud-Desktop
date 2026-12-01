use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures_util::future::BoxFuture;
use tokio::sync::Notify;

use crate::seams::Clock;

struct ClockState {
    unix_ms: u64,
    mono_ms: u64,
}

pub struct FakeClock {
    state: Mutex<ClockState>,
    notify: Notify,
}

impl FakeClock {
    pub fn new(start_unix_ms: u64) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(ClockState {
                unix_ms: start_unix_ms,
                mono_ms: 0,
            }),
            notify: Notify::new(),
        })
    }

    pub fn advance(&self, duration: Duration) {
        let ms = duration.as_millis() as u64;
        {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.unix_ms += ms;
            state.mono_ms += ms;
        }
        self.notify.notify_waiters();
    }

    fn now_unix_ms(&self) -> u64 {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .unix_ms
    }

    fn now_mono_ms(&self) -> u64 {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .mono_ms
    }
}

pub struct SharedFakeClock {
    inner: Arc<FakeClock>,
}

impl SharedFakeClock {
    pub fn new(start_unix_ms: u64) -> Self {
        Self {
            inner: FakeClock::new(start_unix_ms),
        }
    }

    pub fn advance(&self, duration: Duration) {
        self.inner.advance(duration);
    }

    pub fn as_clock(&self) -> Arc<dyn Clock> {
        Arc::new(ArcClock(Arc::clone(&self.inner)))
    }
}

struct ArcClock(Arc<FakeClock>);

impl Clock for ArcClock {
    fn now_unix_ms(&self) -> u64 {
        self.0.now_unix_ms()
    }

    fn now_mono_ms(&self) -> u64 {
        self.0.now_mono_ms()
    }

    fn sleep(&self, duration: Duration) -> BoxFuture<'static, ()> {
        let clock = Arc::clone(&self.0);
        let deadline = clock.now_mono_ms() + duration.as_millis() as u64;
        Box::pin(async move {
            loop {
                let notified = clock.notify.notified();
                tokio::pin!(notified);
                notified.as_mut().enable();
                if clock.now_mono_ms() >= deadline {
                    return;
                }
                notified.await;
            }
        })
    }
}
