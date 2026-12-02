use std::sync::atomic::Ordering;
use std::sync::{Arc, PoisonError};

use sc_app::{Builder, Change, Store};
use tokio::sync::broadcast::error::RecvError;
use voice_engine::{Command, Config, Ear};

use super::link::Link;
use super::{access, devices, hotkeys, models};
use crate::register::CONFIG_KEY;

#[derive(Default)]
pub struct Applied {
    config: Option<Config>,
    key: Option<Option<String>>,
}

pub fn premium(store: &Store) -> bool {
    store
        .get(sc_auth::SLICE_KEY)
        .and_then(|slice| slice.value.get("premium").and_then(|value| value.as_bool()))
        .unwrap_or(false)
}

fn watched(key: &str) -> bool {
    key == CONFIG_KEY || key == sc_auth::SLICE_KEY
}

fn push(link: &Link, applied: &mut Applied) {
    let star = premium(&link.app_store);
    if link.star.swap(star, Ordering::Relaxed) != star {
        link.send(Command::Star(star));
    }
    let config = link.engine_config();
    if applied.config.as_ref() != Some(&config) {
        let voice = link.config().speak.voice;
        let names = Ear::names(config.language, &voice);
        link.voice
            .set_wake_names(names.into_iter().map(str::to_owned).collect());
        link.send(Command::Apply(Box::new(config.clone())));
        applied.config = Some(config);
    }
}

pub async fn settle(link: &Arc<Link>) {
    let working = link.clone();
    let _ = tokio::task::spawn_blocking(move || {
        let mut applied = working
            .applied
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        push(&working, &mut applied);
    })
    .await;
}

fn apply(link: &Arc<Link>) {
    {
        let mut applied = link.applied.lock().unwrap_or_else(PoisonError::into_inner);
        push(link, &mut applied);
        let key = link.config().activation.hotkey.filter(|_| link.active());
        if applied.key.as_ref() != Some(&key) {
            hotkeys::apply(link);
            applied.key = Some(key);
        }
    }
    devices::watch(link, link.active());
    models::publish(link);
    access::publish(link);
}

pub fn follow(app: &Builder, link: &Arc<Link>) -> tokio::task::AbortHandle {
    let store = app.store().clone();
    let mut bus = store.bus().subscribe();
    let weak = Arc::downgrade(link);
    app.runtime()
        .spawn(async move {
            loop {
                let Some(working) = weak.upgrade() else {
                    return;
                };
                let _ = tokio::task::spawn_blocking(move || apply(&working)).await;
                loop {
                    match bus.recv().await {
                        Ok(Change::Slice(slice)) if watched(&slice.key) => break,
                        Ok(_) => {}
                        Err(RecvError::Lagged(_)) => break,
                        Err(RecvError::Closed) => return,
                    }
                }
            }
        })
        .abort_handle()
}
