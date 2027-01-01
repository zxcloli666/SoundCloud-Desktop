use std::sync::{Arc, Weak};
use std::time::Duration;

use sc_api::{Call, SUBSCRIPTION_PATH, Session};
use serde::Deserialize;
use tokio::sync::watch;
use tokio::time::{Instant, MissedTickBehavior};

use crate::auth::{Auth, AuthChange, Inner};

const COOLDOWN: Duration = Duration::from_secs(30);
const BOOT_TIMEOUT: Duration = Duration::from_secs(8);
const POLL: Duration = Duration::from_secs(30);

#[derive(Deserialize)]
struct Subscription {
    premium: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Check {
    Boot,
    Poll,
    Suspect,
    Fresh,
}

impl Check {
    fn cooled(self) -> bool {
        matches!(self, Self::Poll | Self::Suspect)
    }

    fn fresh(self) -> bool {
        matches!(self, Self::Suspect | Self::Fresh)
    }
}

fn subscription_call(check: Check) -> Call {
    let mut call = Call::get(SUBSCRIPTION_PATH);
    if check == Check::Boot {
        call = call.timeout(BOOT_TIMEOUT);
    }
    if check.fresh() {
        call = call.query("refresh", "1");
    }
    call
}

async fn run_check_weak(weak: Weak<Inner>, generation: u64, initial: Check) {
    let mut active = initial;
    loop {
        let api = {
            let Some(inner) = weak.upgrade() else {
                return;
            };
            inner.api.clone()
        };
        let answer = api.call::<Subscription>(subscription_call(active)).await;
        let Some(inner) = weak.upgrade() else {
            return;
        };
        let auth = Auth(inner);
        let changed = match answer {
            Ok(subscription) => auth.apply_premium(generation, subscription.premium),
            Err(error) => {
                if auth.current(generation) {
                    tracing::info!(
                        "[Premium] check failed, keeping premium={}: {error}",
                        auth.premium()
                    );
                }
                false
            }
        };
        let next = {
            let mut state = auth.state();
            if state.generation != generation {
                return;
            }
            if std::mem::take(&mut state.premium_pending_fresh) && auth.logged_in() {
                state.premium_at = Some(Instant::now());
                Some(Check::Fresh)
            } else {
                state.premium_busy = false;
                None
            }
        };
        if next.is_none() {
            auth.notify_premium_done();
        }
        if changed {
            auth.flush().await;
        }
        match next {
            Some(follow) => active = follow,
            None => return,
        }
    }
}

impl Auth {
    pub async fn refresh_premium(&self) -> bool {
        let generation = self.state().generation;
        self.check(generation, Check::Fresh).await;
        self.premium()
    }

    pub fn trigger_premium_check(&self) {
        let generation = self.state().generation;
        self.check_premium(generation, Check::Fresh);
    }

    pub(crate) fn suspect_premium(&self) {
        let generation = self.state().generation;
        self.check_premium(generation, Check::Suspect);
    }

    pub(crate) fn check_premium(&self, generation: u64, check: Check) {
        let _ = self.enqueue(generation, check);
    }

    pub(crate) fn poll_premium(&self) {
        let weak = Arc::downgrade(&self.0);
        self.0.runtime.spawn(async move {
            let mut ticks = tokio::time::interval_at(Instant::now() + POLL, POLL);
            ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                ticks.tick().await;
                let Some(inner) = weak.upgrade() else {
                    return;
                };
                let auth = Auth(inner);
                let (generation, validated) = {
                    let state = auth.state();
                    (state.generation, state.validated)
                };
                if validated {
                    auth.check(generation, Check::Poll).await;
                }
            }
        });
    }

    pub(crate) fn notify_premium_done(&self) {
        self.0.premium_done.send_modify(|n| *n = n.wrapping_add(1));
    }

    async fn check(&self, generation: u64, check: Check) {
        let Some(mut done) = self.enqueue(generation, check) else {
            return;
        };
        loop {
            {
                let state = self.state();
                if state.generation != generation
                    || (!state.premium_busy && !state.premium_pending_fresh)
                {
                    return;
                }
            }
            if done.changed().await.is_err() {
                return;
            }
        }
    }

    fn enqueue(&self, generation: u64, check: Check) -> Option<watch::Receiver<u64>> {
        let now = Instant::now();
        let (spawn, rx) = {
            let mut state = self.state();
            let cooling = check.cooled()
                && state
                    .premium_at
                    .is_some_and(|at| now.saturating_duration_since(at) < COOLDOWN);
            if state.generation != generation || !self.logged_in() || cooling {
                return None;
            }
            let rx = self.0.premium_done.subscribe();
            if state.premium_busy {
                if check == Check::Fresh {
                    state.premium_pending_fresh = true;
                    (false, rx)
                } else {
                    return None;
                }
            } else {
                state.premium_busy = true;
                state.premium_at = Some(now);
                (true, rx)
            }
        };
        if spawn {
            let weak = Arc::downgrade(&self.0);
            self.0.runtime.spawn(async move {
                run_check_weak(weak, generation, check).await;
            });
        }
        Some(rx)
    }

    fn apply_premium(&self, generation: u64, premium: bool) -> bool {
        let token = {
            let state = self.state();
            if state.generation != generation {
                return false;
            }
            let Some(token) = crate::stored::token(&self.0.doc) else {
                return false;
            };
            let changed = self.0.doc.update(|stored| {
                if stored.premium == premium {
                    return false;
                }
                stored.premium = premium;
                true
            });
            if !changed {
                return false;
            }
            Some(token)
        };
        let Some(token) = token else {
            return false;
        };
        tracing::info!("[Premium] premium={premium}");
        self.0.api.set_session(Some(Session { token, premium }));
        self.send(AuthChange::Premium(premium));
        self.publish();
        true
    }
}

#[cfg(test)]
#[path = "premium_tests.rs"]
mod tests;
