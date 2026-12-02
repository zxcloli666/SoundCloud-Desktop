use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use call_client::{AgentConfig, Identity, IdentityStore, ProvisionInput, run_agent_session};
use sc_net::{Net, NetEvent};
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;

use crate::candidates::{self, ORIGIN_ZONE};
use crate::{CallHandle, CallStatus};

const DEFAULT_POW_BITS: u32 = 22;
const ENV_POW_BITS: &str = "CALL_POW_DIFFICULTY_BITS";
const HEARTBEAT_INTERVAL_MS: u64 = 5000;

enum AttemptOutcome {
    Stopped,
    Unavailable,
    Failed(String),
}

pub(crate) async fn run(handle: CallHandle, generation: u64) {
    if let Err(err) = IdentityStore::default_store()
        && err.is_disabled()
    {
        handle.mark_unavailable(generation);
        return;
    }

    let initial = handle.config.initial_backoff;
    let max = handle.config.max_backoff;
    let mut backoff = initial;
    let mut events = handle.net.subscribe();

    loop {
        if !handle.is_current(generation) {
            return;
        }
        let had_pool = !handle.net.edge().call_pool().is_empty();
        let candidates = candidates::collect(
            &handle.net,
            handle.device_id(),
            handle.config.override_endpoint.as_deref(),
            handle.config.probe_deadline,
            handle.config.probe_stall,
        )
        .await;
        if !handle.is_current(generation) {
            return;
        }
        if candidates.is_empty() {
            tracing::warn!("[Call] no call nodes found in zone {ORIGIN_ZONE}");
        }

        let mut connected = false;
        for endpoint in candidates {
            if !handle.is_current(generation) {
                return;
            }
            let became_active = Arc::new(AtomicBool::new(false));
            let outcome = run_attempt(&handle, generation, &endpoint, &became_active).await;
            if became_active.load(Ordering::Relaxed) {
                connected = true;
            }
            match outcome {
                AttemptOutcome::Unavailable => {
                    handle.mark_unavailable(generation);
                    return;
                }
                AttemptOutcome::Stopped => break,
                AttemptOutcome::Failed(error) => {
                    tracing::warn!("[Call] agent at {endpoint} terminated: {error}");
                    handle.set_status(generation, CallStatus::Failed { error });
                }
            }
        }

        if !handle.is_current(generation) || handle.is_disabled_state() {
            return;
        }
        let (wait, next) = next_backoff(backoff, initial, max, connected);
        backoff = next;
        if sleep_or_pool_ready(&handle.net, &mut events, wait, had_pool).await {
            backoff = initial;
        }
    }
}

async fn run_attempt(
    handle: &CallHandle,
    generation: u64,
    endpoint: &str,
    became_active: &Arc<AtomicBool>,
) -> AttemptOutcome {
    handle.set_status(generation, CallStatus::Provisioning);
    let store = match IdentityStore::default_store() {
        Ok(store) => store,
        Err(err) if err.is_disabled() => return AttemptOutcome::Unavailable,
        Err(err) => return AttemptOutcome::Failed(fmt_chain(&err)),
    };
    let identity = match store.load() {
        Ok(Some(identity)) => identity,
        Ok(None) => match provision_new(&store, endpoint, pow_bits(), &handle.app_version).await {
            Ok(identity) => identity,
            Err(outcome) => return outcome,
        },
        Err(err) if err.is_disabled() => return AttemptOutcome::Unavailable,
        Err(err) => return AttemptOutcome::Failed(fmt_chain(&err)),
    };

    handle.set_status(generation, CallStatus::Connecting);
    let http = match candidates::build_http(&handle.net) {
        Ok(http) => http,
        Err(err) => return AttemptOutcome::Failed(fmt_chain(&err)),
    };

    let (ready_tx, ready_rx) = tokio::sync::oneshot::channel();
    let session = run_agent_session(
        AgentConfig {
            endpoint_url: endpoint.to_owned(),
            identity: Arc::new(identity),
            http,
            heartbeat_interval_ms: HEARTBEAT_INTERVAL_MS,
            app_version: handle.app_version.clone(),
        },
        move || {
            let _ = ready_tx.send(());
        },
    );
    tokio::pin!(session);
    let result = tokio::select! {
        biased;
        ready = ready_rx => {
            if ready.is_ok() {
                became_active.store(true, Ordering::Relaxed);
                handle.set_status(generation, CallStatus::Active);
                tracing::info!("[Call] agent active");
            }
            session.await
        }
        result = &mut session => result,
    };
    match result {
        Ok(()) => AttemptOutcome::Stopped,
        Err(err) if err.is_disabled() => AttemptOutcome::Unavailable,
        Err(err) => AttemptOutcome::Failed(fmt_chain(&err)),
    }
}

async fn provision_new(
    store: &IdentityStore,
    endpoint_url: &str,
    pow_difficulty_bits: u32,
    app_version: &str,
) -> Result<Identity, AttemptOutcome> {
    let identity = match call_client::provision(
        endpoint_url,
        ProvisionInput {
            app_version: app_version.to_owned(),
            platform: std::env::consts::OS.to_owned(),
            pow_difficulty_bits,
        },
    )
    .await
    {
        Ok(identity) => identity,
        Err(err) if err.is_disabled() => return Err(AttemptOutcome::Unavailable),
        Err(err) => return Err(AttemptOutcome::Failed(fmt_chain(&err))),
    };
    match store.save(&identity) {
        Ok(()) => Ok(identity),
        Err(err) if err.is_disabled() => Err(AttemptOutcome::Unavailable),
        Err(err) => Err(AttemptOutcome::Failed(fmt_chain(&err))),
    }
}

pub(crate) async fn sleep_or_pool_ready(
    net: &Net,
    events: &mut broadcast::Receiver<NetEvent>,
    wait: Duration,
    had_pool: bool,
) -> bool {
    if had_pool {
        tokio::time::sleep(wait).await;
        return false;
    }
    if !net.edge().call_pool().is_empty() {
        return true;
    }
    let sleep = tokio::time::sleep(wait);
    tokio::pin!(sleep);
    loop {
        tokio::select! {
            _ = &mut sleep => return false,
            event = events.recv() => match event {
                Ok(_) | Err(RecvError::Lagged(_)) => {
                    if !net.edge().call_pool().is_empty() {
                        return true;
                    }
                }
                Err(RecvError::Closed) => {
                    sleep.await;
                    return false;
                }
            },
        }
    }
}

fn pow_bits() -> u32 {
    std::env::var(ENV_POW_BITS)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(DEFAULT_POW_BITS)
}

pub(crate) fn next_backoff(
    current: Duration,
    initial: Duration,
    max: Duration,
    connected: bool,
) -> (Duration, Duration) {
    if connected {
        (initial, initial)
    } else {
        (current, (current * 2).min(max))
    }
}

pub(crate) fn fmt_chain<E: Error + ?Sized>(error: &E) -> String {
    let mut out = error.to_string();
    let mut source = error.source();
    while let Some(next) = source {
        out.push_str(" | ");
        out.push_str(&next.to_string());
        source = next.source();
    }
    out
}
