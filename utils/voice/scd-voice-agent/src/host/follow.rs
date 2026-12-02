use std::sync::Arc;
use std::sync::atomic::Ordering;

use sc_app::{Builder, Change, Store};
use tokio::sync::broadcast::error::RecvError;
use voice_engine::{Command, Config, Ear};

use super::link::Link;
use super::{access, devices, hotkeys, models};
use crate::register::CONFIG_KEY;

#[derive(Default)]
struct Applied {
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

fn apply(link: &Arc<Link>, applied: &mut Applied) {
    let config = link.engine_config();
    if applied.config.as_ref() != Some(&config) {
        let voice = link.config().speak.voice;
        let names = Ear::names(config.language, &voice);
        link.voice
            .set_wake_names(names.into_iter().map(str::to_owned).collect());
        link.send(Command::Apply(Box::new(config.clone())));
        applied.config = Some(config);
    }
    let key = link.config().activation.hotkey.filter(|_| link.active());
    if applied.key.as_ref() != Some(&key) {
        hotkeys::apply(link);
        applied.key = Some(key);
    }
    devices::watch(link, link.active());
    models::publish(link);
    access::publish(link);
}

pub fn follow(app: &Builder, link: Arc<Link>) {
    let store = app.store().clone();
    let mut bus = store.bus().subscribe();
    app.runtime().spawn(async move {
        let mut applied = Applied::default();
        loop {
            let star = premium(&store);
            if link.star.swap(star, Ordering::Relaxed) != star {
                link.send(Command::Star(star));
            }
            let working = link.clone();
            applied = tokio::task::spawn_blocking(move || {
                apply(&working, &mut applied);
                applied
            })
            .await
            .unwrap_or_default();
            loop {
                match bus.recv().await {
                    Ok(Change::Slice(slice)) if watched(&slice.key) => break,
                    Ok(_) => {}
                    Err(RecvError::Lagged(_)) => break,
                    Err(RecvError::Closed) => return,
                }
            }
        }
    });
}
