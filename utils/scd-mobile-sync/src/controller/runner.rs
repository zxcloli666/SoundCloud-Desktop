use std::sync::Arc;

use crate::bundle::Bundle;
use crate::guard::Denied;
use crate::rules::OpenTrigger;
use crate::sandbox::{self, RunEnv, RunError};
use crate::state::{MobileSyncState, Phase, ProgressUpdate};

use super::state::{
    Controller, SILENT_EMPTY_BACKOFF_SEC, SILENT_ERROR_BACKOFF_SEC, prompt_state, unix_now,
};

impl Controller {
    pub(super) async fn run_bundle(
        &self,
        session: u64,
        bundle: Bundle,
        interactive: bool,
        pending: u32,
        trigger: Option<OpenTrigger>,
    ) {
        let on_progress: Arc<dyn Fn(ProgressUpdate) + Send + Sync> = if interactive {
            let slice = self.slice.clone();
            let inner = self.inner.clone();
            Arc::new(move |update| {
                let guard = inner.blocking_lock();
                if guard.session != session {
                    return;
                }
                let mut state = slice.get();
                if let Some(phase) = update.phase {
                    state.phase = phase;
                }
                if let Some(pending) = update.pending {
                    state.pending = pending;
                }
                if let Some(synced) = update.synced {
                    state.synced = synced;
                }
                if let Some(failed) = update.failed {
                    state.failed = failed;
                }
                if let Some(allow_manual_done) = update.allow_manual_done {
                    state.allow_manual_done = allow_manual_done;
                }
                if update.message_key.is_some() {
                    state.message_key = update.message_key;
                }
                if update.error.is_some() {
                    state.error = update.error;
                }
                slice.set(state);
            })
        } else {
            Arc::new(|_| {})
        };

        let config = Arc::clone(&self.config);
        let backend = Arc::clone(&self.backend);
        let webview = Arc::clone(&self.webview);
        let cancel = Arc::clone(&self.cancel);
        let runtime = self.runtime.clone();

        tracing::info!(interactive, pending, "[MobileSync] starting run");
        let outcome = tokio::task::spawn_blocking(move || {
            sandbox::eval_run(RunEnv {
                script: &bundle.script,
                app_version: &config.app_version,
                locale: &config.locale,
                allowed_hosts: &bundle.allowed_hosts,
                page_hosts: &bundle.page_hosts,
                consent_granted: interactive,
                limits: config.limits,
                runtime,
                cancel,
                backend,
                webview,
                on_progress,
            })
        })
        .await;

        let now = unix_now();
        let mut notify_finish = false;

        let mut inner = self.inner.lock().await;
        if inner.session != session {
            drop(inner);
            if let Some(hook) = &self.config.on_finish {
                hook();
            }
            return;
        }

        if !interactive {
            let trig = trigger
                .or_else(|| inner.trigger.clone())
                .unwrap_or_default();
            match outcome {
                Ok(Ok(summary)) if summary.status == "challenge_required" => {
                    tracing::info!(
                        synced = summary.synced,
                        "[MobileSync] challenge required, prompting user"
                    );
                    inner.challenge_required = true;
                    let remaining = pending.saturating_sub(summary.synced).max(1);
                    let next = prompt_state(remaining, &trig, now < inner.dismissed_until);
                    self.slice.set(next);
                    notify_finish = summary.synced > 0;
                }
                Ok(Err(RunError::Denied(Denied::NoConsent))) => {
                    tracing::info!("[MobileSync] legacy bundle requires consent, prompting user");
                    inner.challenge_required = true;
                    let next = prompt_state(pending.max(1), &trig, now < inner.dismissed_until);
                    self.slice.set(next);
                }
                Ok(Ok(summary)) if summary.status == "done" => {
                    tracing::info!(
                        synced = summary.synced,
                        failed = summary.failed,
                        "[MobileSync] silent run done"
                    );
                    inner.challenge_required = false;
                    if summary.synced == 0 && summary.failed == 0 {
                        inner.silent_backoff_until = now + SILENT_EMPTY_BACKOFF_SEC;
                    } else if summary.failed > 0 {
                        inner.silent_backoff_until = now + SILENT_ERROR_BACKOFF_SEC;
                    }
                    let remaining = pending.saturating_sub(summary.synced);
                    if remaining > 0 || summary.failed > 0 {
                        let next = prompt_state(remaining.max(1), &trig, true);
                        self.slice.set(next);
                    } else {
                        self.slice.set(MobileSyncState::default());
                    }
                    notify_finish = summary.synced > 0;
                }
                other => {
                    tracing::warn!(outcome = ?other, "[MobileSync] silent run failed, backing off");
                    inner.silent_backoff_until = now + SILENT_ERROR_BACKOFF_SEC;
                    let next = prompt_state(pending.max(1), &trig, true);
                    self.slice.set(next);
                }
            }
            inner.running = false;
            inner.interactive = false;
            drop(inner);
            if notify_finish && let Some(hook) = &self.config.on_finish {
                hook();
            }
            return;
        }

        let can_retry = inner.trigger.as_ref().is_some_and(|t| t.should_prompt);
        let trig = trigger
            .or_else(|| inner.trigger.clone())
            .unwrap_or_default();
        let mut next = self.slice.get();
        next.allow_manual_done = false;
        let cooldown = trig.cooldown_sec.max(900) as i64;
        let mut close_webview = false;
        match outcome {
            Ok(Ok(summary)) if summary.status == "challenge_required" => {
                inner.challenge_required = true;
                next = prompt_state(pending.saturating_sub(summary.synced).max(1), &trig, false);
                notify_finish = summary.synced > 0;
            }
            Ok(Ok(summary)) => {
                next.synced = summary.synced;
                next.failed = summary.failed;
                if summary.status == "cancelled" {
                    inner.challenge_required = true;
                    inner.dismissed_until = now + cooldown;
                    close_webview = true;
                    next.phase = Phase::Idle;
                    next.can_start = can_retry;
                    next.error = None;
                } else if summary.status == "error" {
                    let detail = summary.detail.unwrap_or_else(|| "run_error".to_owned());
                    let err_cooldown = if detail == "ip_restricted" {
                        cooldown.max(3600)
                    } else {
                        cooldown
                    };
                    inner.challenge_required = true;
                    inner.dismissed_until = now + err_cooldown;
                    close_webview = true;
                    next.phase = Phase::Error;
                    next.can_start = true;
                    next.error = Some(detail);
                    notify_finish = summary.synced > 0;
                } else {
                    if summary.failed == 0 || summary.synced > 0 {
                        inner.challenge_required = false;
                        inner.dismissed_until = 0;
                        inner.silent_backoff_until = 0;
                    }
                    next.phase = Phase::Done;
                    next.can_start = false;
                    next.error = None;
                    notify_finish = true;
                }
            }
            Ok(Err(RunError::Cancelled)) => {
                inner.challenge_required = true;
                inner.dismissed_until = now + cooldown;
                close_webview = true;
                next.phase = Phase::Idle;
                next.can_start = can_retry;
                next.error = None;
            }
            Ok(Err(error)) => {
                inner.challenge_required = true;
                inner.dismissed_until = now + cooldown;
                close_webview = true;
                next.phase = Phase::Error;
                next.can_start = true;
                next.error = Some(error.code().to_owned());
            }
            Err(_) => {
                inner.challenge_required = true;
                inner.dismissed_until = now + cooldown;
                close_webview = true;
                next.phase = Phase::Error;
                next.can_start = true;
                next.error = Some("worker_panicked".to_owned());
            }
        }
        tracing::info!(
            phase = ?next.phase,
            synced = next.synced,
            failed = next.failed,
            error = ?next.error,
            "[MobileSync] interactive run finished"
        );
        self.slice.set(next);
        inner.running = false;
        inner.interactive = false;
        drop(inner);
        if close_webview {
            let _ = self.webview.close().await;
        }
        if notify_finish && let Some(hook) = &self.config.on_finish {
            hook();
        }
    }
}
