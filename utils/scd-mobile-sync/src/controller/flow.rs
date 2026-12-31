use std::sync::atomic::Ordering;

use sc_rpc::RpcError;

use crate::bundle;
use crate::sandbox::{self, DescribeInput};
use crate::state::{MobileSyncState, Phase, SyncSnapshot};

use super::state::{BUNDLE_REFRESH_SEC, Controller, prompt_state, unix_now};

impl Controller {
    pub async fn evaluate_snapshot(&self, snapshot: SyncSnapshot) -> MobileSyncState {
        if self.config.keys.is_empty() {
            return self.slice.get();
        }
        let now = unix_now();
        let (running, cached, should_fetch, session) = {
            let inner = self.inner.lock().await;
            let stale = inner.bundle.is_none()
                || now.saturating_sub(inner.bundle_fetched_at) >= BUNDLE_REFRESH_SEC;
            (inner.running, inner.bundle.clone(), stale, inner.session)
        };
        if running {
            return self.slice.get();
        }
        let bundle = if should_fetch {
            match self.sync_bundle().await {
                Ok(Some(b)) => b,
                Ok(None) => match cached {
                    Some(b) => b,
                    None => return self.slice.get(),
                },
                Err(error) => {
                    tracing::warn!(%error, "mobile sync bundle fetch failed");
                    match cached {
                        Some(b) => b,
                        None => return self.slice.get(),
                    }
                }
            }
        } else {
            match cached {
                Some(b) => b,
                None => return self.slice.get(),
            }
        };
        let highest = self.config.serial_store.highest_serial();
        if bundle::check(
            &bundle,
            &self.config.keys,
            &self.config.app_version,
            now,
            highest,
        )
        .is_err()
        {
            return self.slice.get();
        }
        let script = bundle.script.clone();
        let app_version = self.config.app_version.clone();
        let snap = snapshot.clone();
        let described = tokio::task::spawn_blocking(move || {
            sandbox::eval_describe(
                &script,
                DescribeInput {
                    app_version: &app_version,
                    snapshot: &snap,
                },
            )
        })
        .await;
        let Ok(Ok(trigger)) = described else {
            return self.slice.get();
        };

        let mut inner = self.inner.lock().await;
        if inner.running || inner.session != session {
            return self.slice.get();
        }
        inner.trigger = Some(trigger.clone());
        if !trigger.should_prompt {
            let cur = self.slice.get();
            if cur.phase == Phase::NeedsConsent || cur.can_start {
                self.slice.set(MobileSyncState::default());
            }
            return self.slice.get();
        }

        if inner.challenge_required {
            let next = prompt_state(
                snapshot.pending_total,
                &trigger,
                now < inner.dismissed_until,
            );
            self.slice.set(next.clone());
            return next;
        }

        if now < inner.silent_backoff_until {
            let next = prompt_state(snapshot.pending_total, &trigger, true);
            self.slice.set(next.clone());
            return next;
        }

        let ready = prompt_state(snapshot.pending_total, &trigger, true);
        self.slice.set(ready.clone());
        inner.running = true;
        inner.interactive = false;
        self.cancel.store(false, Ordering::Release);
        drop(inner);
        let this = self.clone();
        let pending = snapshot.pending_total;
        self.runtime.spawn(async move {
            this.run_bundle(session, bundle, false, pending, Some(trigger))
                .await;
        });
        ready
    }

    pub async fn start(&self) -> Result<MobileSyncState, RpcError> {
        let (has_bundle, session) = {
            let inner = self.inner.lock().await;
            (inner.bundle.is_some(), inner.session)
        };
        if !has_bundle && !self.config.keys.is_empty() {
            let _ = self.sync_bundle().await;
        }
        let now = unix_now();
        let mut inner = self.inner.lock().await;
        if inner.session != session {
            return Ok(self.slice.get());
        }
        if inner.running && inner.interactive {
            return Ok(self.slice.get());
        }
        let Some(bundle) = inner.bundle.clone() else {
            return Err(RpcError::new(
                "mobile_sync_bundle_missing",
                "mobile_sync_bundle_missing",
            ));
        };
        let highest = self.config.serial_store.highest_serial();
        bundle::check(
            &bundle,
            &self.config.keys,
            &self.config.app_version,
            now,
            highest,
        )
        .map_err(|reject| RpcError::new(reject.code(), reject.code()))?;
        let run_session = if inner.running {
            self.cancel.store(true, Ordering::Release);
            inner.session = inner.session.wrapping_add(1);
            inner.session
        } else {
            session
        };
        inner.running = true;
        inner.interactive = true;
        inner.silent_backoff_until = 0;
        let trigger = inner.trigger.clone();
        self.cancel.store(false, Ordering::Release);
        let prev = self.slice.get();
        let starting = MobileSyncState {
            phase: Phase::Syncing,
            can_start: false,
            pending: prev.pending,
            synced: 0,
            failed: 0,
            allow_manual_done: false,
            title_key: prev.title_key,
            prompt_key: prev.prompt_key,
            message_key: None,
            error: None,
        };
        self.slice.set(starting.clone());
        drop(inner);

        let this = self.clone();
        let pending = prev.pending;
        self.runtime.spawn(async move {
            this.run_bundle(run_session, bundle, true, pending, trigger)
                .await;
        });
        Ok(starting)
    }
}
