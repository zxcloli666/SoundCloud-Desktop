use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sc_api::{Api, Call, Session};
use sc_app::Slice;
use sc_model::UserProfile;
use sc_rpc::RpcError;
use sc_store::Doc;
use serde::de::IgnoredAny;
use tokio::runtime::Handle;
use tokio::sync::{broadcast, watch};
use tokio::task::AbortHandle;
use tokio::time::Instant;

use crate::account::AccountView;
use crate::recovery::Recovery;
use crate::stored::{Stored, usable};
use crate::view::{AuthSession, RecoveryView};

const CHANGES: usize = 64;
const REVOKE_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthChange {
    SignedIn,
    SignedOut,
    Premium(bool),
    Recovered,
}

pub(crate) struct Inner {
    pub api: Api,
    pub doc: Doc<Stored>,
    pub runtime: Handle,
    slice: Slice<AuthSession>,
    account_slice: Slice<AccountView>,
    changes: broadcast::Sender<AuthChange>,
    token: watch::Sender<Option<String>>,
    pub premium_done: watch::Sender<u64>,
    state: Mutex<State>,
}

impl Drop for Inner {
    fn drop(&mut self) {
        if let Ok(mut state) = self.state.lock() {
            stop(&mut state.retry);
            stop(&mut state.loading);
        }
    }
}

#[derive(Default)]
pub(crate) struct State {
    pub generation: u64,
    pub validated: bool,
    pub user: Option<UserProfile>,
    pub recovery: Recovery,
    pub signed_in_at: u64,
    pub retry: Option<AbortHandle>,
    pub loading: Option<AbortHandle>,
    pub premium_busy: bool,
    pub premium_pending_fresh: bool,
    pub premium_at: Option<Instant>,
}

impl State {
    fn restart(&mut self) {
        self.generation += 1;
        self.validated = false;
        self.user = None;
        self.recovery.forget();
        stop(&mut self.retry);
        stop(&mut self.loading);
        self.premium_busy = false;
        self.premium_pending_fresh = false;
        self.premium_at = None;
    }
}

#[derive(Clone)]
pub struct Auth(pub(crate) Arc<Inner>);

impl Auth {
    pub(crate) fn new(
        api: Api,
        doc: Doc<Stored>,
        slice: Slice<AuthSession>,
        account_slice: Slice<AccountView>,
        runtime: Handle,
    ) -> Self {
        let (changes, _) = broadcast::channel(CHANGES);
        let token = watch::Sender::new(crate::stored::token(&doc));
        let premium_done = watch::Sender::new(0);
        Self(Arc::new(Inner {
            api,
            doc,
            runtime,
            slice,
            account_slice,
            changes,
            token,
            premium_done,
            state: Mutex::new(State::default()),
        }))
    }

    pub(crate) fn publish_account(&self, view: AccountView) {
        self.0.account_slice.set_if_changed(view);
    }

    pub fn reload_user(&self) {
        if !self.logged_in() {
            return;
        }
        let generation = {
            let mut state = self.state();
            state.loading = None;
            state.generation
        };
        self.load(generation);
    }

    pub(crate) fn start(&self) {
        let stored = self.0.doc.get();
        let session = crate::stored::token(&self.0.doc).map(|token| Session {
            token,
            premium: stored.premium,
        });
        let logged_in = session.is_some();
        self.0.api.set_session(session);
        self.publish();
        self.listen();
        self.poll_premium();
        if logged_in {
            let generation = self.state().generation;
            self.load(generation);
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<AuthChange> {
        self.0.changes.subscribe()
    }

    pub fn token(&self) -> watch::Receiver<Option<String>> {
        self.0.token.subscribe()
    }

    pub fn session(&self) -> AuthSession {
        self.0.slice.get()
    }

    pub fn logged_in(&self) -> bool {
        crate::stored::token(&self.0.doc).is_some()
    }

    pub fn premium(&self) -> bool {
        self.0.doc.read(|stored| stored.premium)
    }

    pub async fn set_session(&self, token: &str) -> Result<(), RpcError> {
        if !usable(token) {
            return Err(RpcError::new("bad_token", "the session token is empty"));
        }
        let token = token.trim().to_string();
        let was_premium = self.premium();
        let generation = {
            let mut state = self.state();
            crate::stored::save_session(&self.0.doc, &token).map_err(|error| {
                RpcError::new("keystore", format!("cannot store auth token: {error}"))
            })?;
            state.restart();
            state.signed_in_at = unix_ms();
            self.0.api.set_session(Some(Session {
                token: token.clone(),
                premium: false,
            }));
            self.0.token.send_replace(Some(token));
            state.generation
        };
        tracing::info!("[Auth] signed in");
        self.notify_premium_done();
        self.send(AuthChange::SignedIn);
        if was_premium {
            self.send(AuthChange::Premium(false));
        }
        self.publish();
        self.flush().await;
        self.load(generation);
        Ok(())
    }

    pub async fn logout(&self) -> Result<(), RpcError> {
        self.sign_out(true).await
    }

    pub(crate) async fn clear_session(&self) -> Result<(), RpcError> {
        self.sign_out(false).await
    }

    async fn sign_out(&self, revoke: bool) -> Result<(), RpcError> {
        let old = {
            let mut state = self.state();
            let old = Stored {
                token: crate::stored::token(&self.0.doc),
                premium: self.0.doc.read(|stored| stored.premium),
            };
            crate::stored::clear_session(&self.0.doc).map_err(|error| {
                RpcError::new("keystore", format!("cannot clear auth token: {error}"))
            })?;
            state.restart();
            self.0.api.set_session(None);
            self.0.token.send_if_modified(|current| {
                let had = current.is_some();
                *current = None;
                had
            });
            old
        };
        self.notify_premium_done();
        if let Some(token) = old.token {
            tracing::info!("[Auth] signed out");
            self.send(AuthChange::SignedOut);
            if old.premium {
                self.send(AuthChange::Premium(false));
            }
            if revoke {
                self.revoke(token);
            }
        }
        self.publish();
        self.publish_account(AccountView::default());
        self.flush().await;
        Ok(())
    }

    fn revoke(&self, token: String) {
        let api = self.0.api.clone();
        self.0.runtime.spawn(async move {
            let call = Call::post("/auth/logout")
                .header("x-session-id", token)
                .silent(&[401, 403])
                .quiet()
                .timeout(REVOKE_TIMEOUT);
            match api.call::<IgnoredAny>(call).await {
                Ok(_) => tracing::info!("[Auth] server logout done"),
                Err(error) => tracing::warn!("[Auth] server logout failed: {error}"),
            }
        });
    }

    pub(crate) fn state(&self) -> MutexGuard<'_, State> {
        self.0.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn current(&self, generation: u64) -> bool {
        self.state().generation == generation
    }

    pub(crate) fn publish(&self) {
        let state = self.state();
        let stored = self.0.doc.get();
        let session = AuthSession {
            logged_in: crate::stored::token(&self.0.doc).is_some(),
            validated: state.validated,
            user: state.user.clone(),
            premium: stored.premium,
            recovery: RecoveryView {
                phase: state.recovery.phase,
                reason: state.recovery.reason,
                busy: state.recovery.busy,
                failure: state.recovery.failure,
                signed_in_at: state.signed_in_at,
            },
        };
        if self.0.slice.read(|shown| *shown != session) {
            self.0.slice.set(session);
        }
        drop(state);
    }

    pub(crate) fn send(&self, change: AuthChange) {
        let _ = self.0.changes.send(change);
    }

    pub(crate) async fn flush(&self) {
        if let Err(error) = self.0.doc.flush().await {
            tracing::error!("[Auth] saving the session failed: {error}");
        }
    }
}

pub(crate) fn stop(task: &mut Option<AbortHandle>) {
    if let Some(task) = task.take() {
        task.abort();
    }
}

pub(crate) fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as u64)
}
