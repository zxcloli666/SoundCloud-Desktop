use std::sync::{Arc, Weak};
use std::time::Duration;

use sc_api::{ApiError, Call, REFRESH_PATH};
use sc_model::UserProfile;
use serde::de::IgnoredAny;
use tokio::time::Instant;

use crate::auth::{Auth, AuthChange, stop, unix_ms};
use crate::recovery::RecoveryReason;
use crate::user::ME_PATH;

const DEAD: [u16; 2] = [401, 409];

impl Auth {
    pub fn note_gap(&self) {
        let begun = {
            let mut state = self.state();
            if !self.logged_in() || !state.recovery.should_start(Instant::now()) {
                return;
            }
            stop(&mut state.retry);
            state.recovery.begin(false)
        };
        let Some(renewal) = begun else {
            return;
        };
        self.publish();
        let weak = Arc::downgrade(&self.0);
        let api = self.0.api.clone();
        self.0
            .runtime
            .spawn(async move { renew_weak(weak, api, renewal, false).await });
    }

    pub async fn renew(&self) {
        let begun = {
            let mut state = self.state();
            if !self.logged_in() {
                return;
            }
            stop(&mut state.retry);
            state.recovery.begin(true)
        };
        let Some(renewal) = begun else {
            return;
        };
        self.publish();
        self.renew_as(renewal, true).await;
    }

    pub fn ask_relogin(&self, reason: RecoveryReason) {
        let asked = {
            let mut state = self.state();
            self.logged_in() && state.recovery.ask(reason)
        };
        if asked {
            self.publish();
        }
    }

    pub fn dismiss(&self) {
        self.state().recovery.reset();
        self.publish();
    }

    pub fn set_oauth_active(&self, active: bool) {
        self.state().recovery.oauth_active = active;
    }

    pub(crate) fn note_works(&self) {
        let recovered = self.state().recovery.note_success(Instant::now());
        if recovered {
            self.publish();
        }
    }

    async fn renew_as(&self, renewal: u64, manual: bool) {
        let generation = self.state().generation;
        let answer = self.refresh().await;
        let recovered = answer.is_ok();
        let retry = {
            let mut state = self.state();
            if state.generation != generation {
                return;
            }
            match answer {
                Ok(user) => {
                    state.recovery.succeeded(Instant::now());
                    if manual {
                        state.signed_in_at = unix_ms();
                    }
                    state.user = Some(user);
                    state.validated = true;
                    None
                }
                Err(error) => {
                    let dead = error.status().is_some_and(|status| DEAD.contains(&status));
                    tracing::warn!("[Recovery] renew failed, dead={dead}: {error}");
                    state.recovery.failed(renewal, manual, dead)
                }
            }
        };
        if recovered {
            self.send(AuthChange::Recovered);
        }
        self.publish();
        if let Some(delay) = retry {
            self.schedule_retry(delay);
        }
    }

    async fn refresh(&self) -> Result<UserProfile, ApiError> {
        refresh_api(&self.0.api).await
    }

    fn schedule_retry(&self, delay: Duration) {
        let scheduled_at = Instant::now();
        let weak = Arc::downgrade(&self.0);
        let task = self.0.runtime.spawn(async move {
            tokio::time::sleep(delay).await;
            if let Some(inner) = weak.upgrade() {
                Auth(inner).retry(scheduled_at).await;
            }
        });
        let mut state = self.state();
        stop(&mut state.retry);
        state.retry = Some(task.abort_handle());
    }

    async fn retry(&self, scheduled_at: Instant) {
        let begun = {
            let mut state = self.state();
            state.retry = None;
            if !self.logged_in() || !state.recovery.retry_due(scheduled_at) {
                return;
            }
            state.recovery.begin(false)
        };
        let Some(renewal) = begun else {
            return;
        };
        self.publish();
        self.renew_as(renewal, false).await;
    }
}

async fn refresh_api(api: &sc_api::Api) -> Result<UserProfile, ApiError> {
    let refresh = Call::post(REFRESH_PATH).quiet();
    api.call::<IgnoredAny>(refresh).await?;
    api.call(Call::get(ME_PATH)).await
}

async fn renew_weak(weak: Weak<crate::auth::Inner>, api: sc_api::Api, renewal: u64, manual: bool) {
    let generation = {
        let Some(inner) = weak.upgrade() else {
            return;
        };
        Auth(inner).state().generation
    };
    let answer = refresh_api(&api).await;
    let Some(inner) = weak.upgrade() else {
        return;
    };
    let auth = Auth(inner);
    let recovered = answer.is_ok();
    let retry = {
        let mut state = auth.state();
        if state.generation != generation {
            return;
        }
        match answer {
            Ok(user) => {
                state.recovery.succeeded(Instant::now());
                if manual {
                    state.signed_in_at = unix_ms();
                }
                state.user = Some(user);
                state.validated = true;
                None
            }
            Err(error) => {
                let dead = error.status().is_some_and(|status| DEAD.contains(&status));
                tracing::warn!("[Recovery] renew failed, dead={dead}: {error}");
                state.recovery.failed(renewal, manual, dead)
            }
        }
    };
    if recovered {
        auth.send(AuthChange::Recovered);
    }
    auth.publish();
    if let Some(delay) = retry {
        auth.schedule_retry(delay);
    }
}
