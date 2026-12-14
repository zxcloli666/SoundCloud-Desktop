use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sc_app::Builder;
use sc_settings::{Language, SettingsHandle};
use sc_store::{Error as StoreError, Store};
use scd_settings::DesktopSettingsHandle;

use crate::chat::NotesArm;
use crate::handle::{Clock, VoiceHandle};
use crate::held::Held;
use crate::host::{self, Slices, VoiceHost};
use crate::legacy::{self, Reading};
use crate::normalize::normalize;
use crate::rpc;
use crate::types::{VoiceConfig, VoiceLanguage, VoiceMode};
use crate::ui_port::{UI_EVENT, UiPort};
use crate::wake::{display_names, view_with_names};

pub const CONFIG_KEY: &str = "voice.config";
pub const HISTORY_KEY: &str = "voice.history";
pub const NOTES_KEY: &str = "voice.notes";
pub const WAKE_KEY: &str = "voice.wake";

const CONFIG_DOC: &str = "voice-config";
const HISTORY_DOC: &str = "voice-history";
const NOTES_DOC: &str = "voice-notes";
const WAKE_DOC: &str = "voice-wake";
const READINGS_DOC: &str = "voice-readings";
const LEGACY_FILE: &str = "sc-voice.json";
const WAKE_REFRESH: Duration = Duration::from_secs(3600);

pub struct VoiceDeps {
    pub store: Store,
    pub settings: SettingsHandle,
    pub desktop: DesktopSettingsHandle,
    pub clock: Clock,
    pub host: Option<VoiceHost>,
}

pub fn system_clock() -> Clock {
    Arc::new(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|since| since.as_millis() as i64)
            .unwrap_or_default()
    })
}

pub fn register(app: &mut Builder, deps: VoiceDeps) -> Result<VoiceHandle, StoreError> {
    let VoiceDeps {
        store,
        settings,
        desktop,
        clock,
        host,
    } = deps;
    let config_path = store.root().join(format!("{CONFIG_DOC}.json"));
    let fresh = !config_path.exists();
    let missing_mode = !fresh
        && std::fs::read(&config_path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
            .and_then(|value| value.as_object().map(|obj| !obj.contains_key("mode")))
            .unwrap_or(false);
    let config_doc = store.doc::<VoiceConfig>(CONFIG_DOC)?;
    let history_doc = store.doc(HISTORY_DOC)?;
    let notes_doc = store.doc(NOTES_DOC)?;
    let wake_doc = store.doc(WAKE_DOC)?;
    let readings_doc = store.doc::<Vec<Reading>>(READINGS_DOC)?;
    if fresh {
        let defaults = VoiceConfig::defaults(app_language(&settings));
        let legacy_path = app.config().data_dir.join(LEGACY_FILE);
        match legacy::import(&legacy_path, &defaults, clock()) {
            Some(imported) => {
                tracing::info!(
                    history = imported.history.len(),
                    notes = imported.notes.len(),
                    "imported the old voice file"
                );
                config_doc.set(imported.config);
                history_doc.set(imported.history);
                notes_doc.set(imported.notes);
                wake_doc.set(imported.wake);
                readings_doc.set(imported.readings);
            }
            None => config_doc.set(defaults),
        }
    } else {
        let current = config_doc.get();
        let mut migrated = current.clone();
        if missing_mode {
            migrated.mode = if migrated.speak.server {
                VoiceMode::Hybrid
            } else {
                VoiceMode::Pc
            };
        }
        normalize(&mut migrated);
        if migrated != current {
            config_doc.set(migrated);
        }
    }
    let slices = Slices::register(app);
    app.provide(slices.clone());
    let ui_port = UiPort::new(app.event(UI_EVENT));
    app.provide(ui_port);
    let now = clock.clone();
    let cfg = config_doc.get();
    let initial_names = display_names(cfg.language, &cfg.speak.voice);
    let names: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(initial_names.clone()));
    let named = names.clone();
    let disarm = NotesArm::new(slices.chat.clone(), app.runtime().clone(), clock.clone());
    let handle = VoiceHandle {
        config: Held::new(
            config_doc.clone(),
            app.slice(CONFIG_KEY, cfg.view()),
            Arc::new(VoiceConfig::view),
        ),
        history: Held::new(
            history_doc.clone(),
            app.slice(HISTORY_KEY, history_doc.get()),
            Arc::new(Vec::clone),
        ),
        notes: Held::new(
            notes_doc.clone(),
            app.slice(NOTES_KEY, notes_doc.get()),
            Arc::new(Vec::clone),
        ),
        wake: Held::new(
            wake_doc.clone(),
            app.slice(
                WAKE_KEY,
                view_with_names(&wake_doc.get(), clock(), initial_names),
            ),
            Arc::new(move |marks| {
                let current_names = named.lock().unwrap_or_else(PoisonError::into_inner).clone();
                view_with_names(marks, now(), current_names)
            }),
        ),
        names,
        readings: readings_doc,
        desktop,
        clock,
        disarm,
        ticker: Arc::new(Mutex::new(None)),
        stopper: Arc::default(),
    };
    handle.refresh_wake();
    start_ticker(app, &handle);
    app.provide(handle.clone());
    rpc::register_methods(app);
    host::attach(app, &handle, slices, host);
    Ok(handle)
}

fn app_language(settings: &SettingsHandle) -> VoiceLanguage {
    match settings.read(|settings| settings.language) {
        Language::Ru => VoiceLanguage::Ru,
        _ => VoiceLanguage::En,
    }
}

fn start_ticker(app: &Builder, handle: &VoiceHandle) {
    let held = Arc::new(handle.clone());
    let ticking = Arc::downgrade(&held);
    let task = app.runtime().spawn(async move {
        let mut ticks = tokio::time::interval(WAKE_REFRESH);
        ticks.tick().await;
        loop {
            ticks.tick().await;
            let Some(handle) = ticking.upgrade() else {
                return;
            };
            handle.refresh_wake();
        }
    });
    *handle
        .ticker
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some((task.abort_handle(), held));
}
