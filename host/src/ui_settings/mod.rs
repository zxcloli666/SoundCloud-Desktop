mod search_data;
mod search_hits;
mod search_index;
mod search_text;
mod types;

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sc_app::{App, Builder, Change, FileFilter, SaveSpec, Slice};
use sc_rpc::RpcError;
use sc_settings::SettingsHandle;
use serde_json::{Value, json};
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

pub use self::search_data::{catalog, phrases_for};
pub use self::types::{
    SettingsMountArgs, SettingsSearchArgs, SettingsSearchHit, SettingsSearchKind,
    SettingsSearchView, SettingsStorageView, SettingsTranscodeView, SoundSection,
    UI_SETTINGS_SEARCH_KEY, UI_SETTINGS_STORAGE_KEY,
};

const STORAGE_POLL: Duration = Duration::from_secs(3);

pub struct SettingsSlices {
    pub search: Slice<SettingsSearchView>,
    pub storage: Slice<SettingsStorageView>,
}

#[derive(Default)]
struct MountState {
    active: bool,
    page: Option<String>,
    query: String,
    voice_visible: bool,
}

#[derive(Clone)]
struct SettingsController {
    mount: Arc<Mutex<MountState>>,
    search_engine: Arc<search_data::SearchEngine>,
    slices: Arc<Mutex<Option<SettingsSlices>>>,
}

impl SettingsController {
    fn new() -> Self {
        Self {
            mount: Arc::new(Mutex::new(MountState::default())),
            search_engine: Arc::new(search_data::SearchEngine::default()),
            slices: Arc::new(Mutex::new(None)),
        }
    }

    fn attach(&self, slices: SettingsSlices) {
        *self.slices.lock().unwrap_or_else(PoisonError::into_inner) = Some(slices);
    }

    fn publish_search(&self, view: SettingsSearchView) {
        if let Some(s) = self
            .slices
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            s.search.set(view);
        }
    }

    fn publish_storage(&self, view: SettingsStorageView) {
        if let Some(s) = self
            .slices
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            s.storage.set(view);
        }
    }

    fn run_search(&self, app: &App) -> SettingsSearchView {
        let lang = app.state::<SettingsHandle>().read(|s| s.language);
        let chat_shown = is_chat_shown(app);
        let (query, voice_visible) = {
            let guard = self.mount.lock().unwrap_or_else(PoisonError::into_inner);
            (guard.query.clone(), guard.voice_visible)
        };
        let view = self
            .search_engine
            .query(lang, chat_shown, voice_visible, &query);
        self.publish_search(view.clone());
        view
    }

    fn is_storage_mounted(&self) -> bool {
        let guard = self.mount.lock().unwrap_or_else(PoisonError::into_inner);
        guard.active && guard.page.as_deref() == Some("storage")
    }
}

fn is_chat_shown(app: &App) -> bool {
    let config = app.store().get(sc_chat_app::CONFIG_KEY);
    let enabled = config
        .as_ref()
        .and_then(|msg| msg.value.get("enabled"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let phase = app.store().get(sc_chat_app::STATUS_KEY).and_then(|msg| {
        msg.value
            .get("phase")
            .and_then(Value::as_str)
            .map(str::to_owned)
    });
    enabled || matches!(phase.as_deref(), Some("ready" | "syncing" | "setup"))
}

async fn read_storage(app: &App) -> SettingsStorageView {
    let audio_bytes = dispatch_u64(app, "cache.size").await;
    let liked_bytes = dispatch_u64(app, "cache.liked_size").await;
    let image_bytes = dispatch_u64(app, "image_cache.size").await;
    let video_bytes = dispatch_u64(app, "video.cache_size").await;
    let raw = app
        .dispatch("cache.transcode_status", Value::Null)
        .await
        .unwrap_or(Value::Null);
    let transcode = SettingsTranscodeView {
        ffmpeg: raw
            .get("ffmpeg")
            .and_then(Value::as_str)
            .unwrap_or("idle")
            .to_owned(),
        incoming: raw.get("incoming").and_then(Value::as_u64).unwrap_or(0) as u32,
        incoming_bytes: raw
            .get("incomingBytes")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        transcoding: raw.get("transcoding").and_then(Value::as_u64).unwrap_or(0) as u32,
        clean: raw.get("clean").and_then(Value::as_u64).unwrap_or(0) as u32,
        clean_bytes: raw.get("cleanBytes").and_then(Value::as_u64).unwrap_or(0),
    };
    SettingsStorageView {
        audio_bytes,
        liked_bytes,
        image_bytes,
        video_bytes,
        total_bytes: audio_bytes
            .saturating_add(liked_bytes)
            .saturating_add(image_bytes)
            .saturating_add(video_bytes),
        transcode,
        loading: false,
    }
}

async fn dispatch_u64(app: &App, method: &str) -> u64 {
    app.dispatch(method, Value::Null)
        .await
        .ok()
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
}

pub fn register(app: &mut Builder) -> SettingsSlices {
    let slices = SettingsSlices {
        search: app.slice(UI_SETTINGS_SEARCH_KEY, SettingsSearchView::default()),
        storage: app.slice(UI_SETTINGS_STORAGE_KEY, SettingsStorageView::default()),
    };
    app.provide(SettingsController::new());
    app.method("ui.settings_mount", mount);
    app.method("ui.settings_search", search);
    app.method("ui.settings_storage_refresh", storage_refresh);
    app.method("ui.settings_pick_obs_txt", pick_obs_txt);
    slices
}

pub fn bind(app: &App, slices: SettingsSlices) -> AbortHandle {
    let app = app.clone();
    let rt = app.runtime().clone();
    let controller = app.state::<SettingsController>().clone();
    controller.attach(slices);
    let mut bus = app.store().bus().subscribe();

    rt.spawn(async move {
        let mut tick = tokio::time::interval(STORAGE_POLL);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                _ = tick.tick() => {
                    if controller.is_storage_mounted() {
                        let view = read_storage(&app).await;
                        controller.publish_storage(view);
                    }
                }
                msg = bus.recv() => {
                    match msg {
                        Ok(Change::Slice(changed)) => {
                            let key = changed.key.as_ref();
                            if key == sc_settings::SLICE_KEY
                                || key == sc_chat_app::CONFIG_KEY
                                || key == sc_chat_app::STATUS_KEY
                            {
                                let has_query = !controller
                                    .mount
                                    .lock()
                                    .unwrap_or_else(PoisonError::into_inner)
                                    .query
                                    .trim()
                                    .is_empty();
                                if has_query {
                                    let _ = controller.run_search(&app);
                                }
                            } else if (key == sc_cache::SAVED_KEY || key == sc_cache::BULK_KEY)
                                && controller.is_storage_mounted()
                            {
                                let view = read_storage(&app).await;
                                controller.publish_storage(view);
                            }
                        }
                        Ok(Change::Event(_)) => {}
                        Err(RecvError::Closed) => return,
                        Err(RecvError::Lagged(_)) => {}
                    }
                }
            }
        }
    })
    .abort_handle()
}

async fn mount(app: App, args: SettingsMountArgs) -> Result<(), RpcError> {
    let controller = app.state::<SettingsController>().clone();
    let refresh = {
        let mut g = controller
            .mount
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        g.active = args.active;
        g.page = args.page;
        if !args.active {
            g.query.clear();
        }
        g.active && g.page.as_deref() == Some("storage")
    };
    if !args.active {
        controller.publish_search(SettingsSearchView::default());
    }
    if refresh {
        controller.publish_storage(read_storage(&app).await);
    }
    Ok(())
}

async fn search(app: App, args: SettingsSearchArgs) -> Result<SettingsSearchView, RpcError> {
    let controller = app.state::<SettingsController>().clone();
    {
        let mut g = controller
            .mount
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        g.query = args.query;
        if let Some(v) = args.voice_visible {
            g.voice_visible = v;
        }
    }
    Ok(controller.run_search(&app))
}

async fn storage_refresh(app: App, _: ()) -> Result<SettingsStorageView, RpcError> {
    let controller = app.state::<SettingsController>().clone();
    let view = read_storage(&app).await;
    controller.publish_storage(view.clone());
    Ok(view)
}

async fn pick_obs_txt(app: App, _: ()) -> Result<Option<String>, RpcError> {
    let spec = SaveSpec {
        title: None,
        name: "now-playing.txt".to_owned(),
        filter: Some(FileFilter::new(Some("Text".to_owned()), &["txt"])),
        directory: None,
    };
    let picked = app.ports().picker.save(spec).await?;
    let Some(path) = picked else {
        return Ok(None);
    };
    let text = path.to_string_lossy().into_owned();
    let _ = app
        .dispatch("settings.desktop_patch", json!({ "obsTxtPath": text }))
        .await;
    Ok(Some(text))
}
