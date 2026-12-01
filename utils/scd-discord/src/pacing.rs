use std::collections::VecDeque;
use std::time::Duration;

use tokio::time::Instant;

const WINDOW: Duration = Duration::from_secs(20);
const PER_WINDOW: usize = 5;
const FIRST_RETRY: Duration = Duration::from_secs(2);
const LAST_RETRY: Duration = Duration::from_secs(60);

#[derive(Default)]
pub(crate) struct Limiter {
    sent: VecDeque<Instant>,
}

impl Limiter {
    pub(crate) fn ready(&mut self, now: Instant) -> Instant {
        while self
            .sent
            .front()
            .is_some_and(|at| now.duration_since(*at) >= WINDOW)
        {
            self.sent.pop_front();
        }
        match self.sent.front() {
            Some(oldest) if self.sent.len() >= PER_WINDOW => *oldest + WINDOW,
            _ => now,
        }
    }

    pub(crate) fn record(&mut self, now: Instant) {
        self.sent.push_back(now);
        while self.sent.len() > PER_WINDOW {
            self.sent.pop_front();
        }
    }
}

#[derive(Default)]
pub(crate) struct Backoff {
    failures: u32,
}

impl Backoff {
    pub(crate) fn next(&mut self) -> Duration {
        let wait = FIRST_RETRY
            .saturating_mul(1u32 << self.failures.min(10))
            .min(LAST_RETRY);
        self.failures = self.failures.saturating_add(1);
        wait
    }

    pub(crate) fn reset(&mut self) {
        self.failures = 0;
    }
}
