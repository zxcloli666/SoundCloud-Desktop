use std::sync::atomic::Ordering;
use std::sync::{Arc, PoisonError};

use sc_app::{Builder, Change, Store};
use tokio::sync::broadcast::error::RecvError;
use voice_engine::{Command, Config};

use super::link::Link;
use super::{access, devices, hotkeys, models};
use crate::register::CONFIG_KEY;

#[derive(Default)]
pub struct Applied {
    config: Option<Config>,
    key: Option<Option<String>>,
}

const PAY_SUBSCRIPTION_KEY: &str = "pay.subscription";

pub fn premium(store: &Store) -> bool {
    slice_premium(store, sc_auth::SLICE_KEY) || slice_premium(store, PAY_SUBSCRIPTION_KEY)
}

fn slice_premium(store: &Store, key: &str) -> bool {
    store
        .get(key)
        .and_then(|slice| slice.value.get("premium").and_then(|value| value.as_bool()))
        .unwrap_or(false)
}

fn watched(key: &str) -> bool {
    key == CONFIG_KEY || key == sc_auth::SLICE_KEY || key == PAY_SUBSCRIPTION_KEY
}

fn push(link: &Link, applied: &mut Applied) {
    let star = premium(&link.app_store);
    if link.star.swap(star, Ordering::Relaxed) != star {
        link.send(Command::Star(star));
    }
    let config = link.engine_config();
    if applied.config.as_ref() != Some(&config) {
        let voice_cfg = link.config();
        let names = crate::wake::display_names(voice_cfg.language, &voice_cfg.speak.voice);
        link.voice.set_wake_names(names);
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
    let cfg = link.config();
    if cfg.mode != crate::types::VoiceMode::Custom
        || cfg.custom_llm.source != crate::types::VoiceLlmSource::LocalQwen
        || !link.active()
    {
        link.direct.llama().stop();
    }
    devices::watch(link, link.active());
    models::publish(link);
    access::publish(link);
    link.publish_llm_status();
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

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
    use serde_json::json;

    use super::{PAY_SUBSCRIPTION_KEY, premium, watched};
    use crate::register::CONFIG_KEY;

    struct Stub;

    impl Window for Stub {
        fn minimize(&self) -> Result<(), PortError> {
            Ok(())
        }
        fn toggle_maximize(&self) -> Result<(), PortError> {
            Ok(())
        }
        fn close(&self) -> Result<(), PortError> {
            Ok(())
        }
        fn start_drag(&self) -> Result<(), PortError> {
            Ok(())
        }
        fn set_fullscreen(&self, _: bool) -> Result<(), PortError> {
            Ok(())
        }
        fn is_fullscreen(&self) -> Result<bool, PortError> {
            Ok(false)
        }
    }

    impl Opener for Stub {
        fn open_url(&self, _: &str) -> Result<(), PortError> {
            Ok(())
        }
        fn reveal_path(&self, _: &Path) -> Result<(), PortError> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn premium_accepts_auth_or_pay_subscription_slice() {
        let dir = tempfile::tempdir().unwrap();
        let config = Config {
            version: "0.1.0".into(),
            data_dir: dir.path().to_path_buf(),
            cache_dir: dir.path().join("cache"),
        };
        let ports = Ports {
            window: Arc::new(Stub),
            opener: Arc::new(Stub),
            picker: Arc::new(NoPicker),
        };
        let mut builder = App::builder(config, tokio::runtime::Handle::current(), ports);
        let auth = builder.slice(sc_auth::SLICE_KEY, json!({ "premium": false }));
        let pay = builder.slice(PAY_SUBSCRIPTION_KEY, json!({ "premium": false }));
        let app = builder.build();

        assert!(!premium(app.store()));
        assert!(watched(CONFIG_KEY));
        assert!(watched(sc_auth::SLICE_KEY));
        assert!(watched(PAY_SUBSCRIPTION_KEY));

        pay.set(json!({ "premium": true }));
        assert!(premium(app.store()));

        pay.set(json!({ "premium": false }));
        assert!(!premium(app.store()));

        auth.set(json!({ "premium": true }));
        assert!(premium(app.store()));
    }
}
