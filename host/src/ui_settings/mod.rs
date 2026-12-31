mod actions;
mod actions_extra;
mod actions_hotkeys;
mod actions_types;
mod relocate;
mod search_cache;
mod search_data;
mod search_hits;
mod search_index;
mod search_text;
mod storage;
mod types;

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sc_app::{App, Builder, Change, Slice};
use sc_rpc::RpcError;
use sc_settings::SettingsHandle;
use scd_storage::StorageRelocateProgress;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

use crate::capabilities::Capabilities;

use self::storage::{is_chat_shown, read_storage};

pub use self::actions_types::{
    CacheClearKind, HotkeyProblemView, ScrobbleTokenError, ScrobbleUiAction, SettingsActionsView,
    SettingsAutostartArgs, SettingsAutostartMinArgs, SettingsClearCacheArgs, SettingsLbConnectArgs,
    SettingsOutputArgs, SettingsRecordHotkeyArgs, SettingsScrobbleActionArgs,
    SettingsSetHotkeyArgs, UI_SETTINGS_ACTIONS_KEY,
};
pub(crate) use self::relocate::RelocateController;
pub use self::relocate::{
    StorageRelocateConfirmArgs, StorageRelocateErrorKind, StorageRelocatePhase,
    StorageRelocateProgressView, StorageRelocateView, UI_SETTINGS_RELOCATE_KEY,
};
pub use self::search_data::{catalog, phrases_for};
pub use self::types::{
    SettingsMountArgs, SettingsSearchArgs, SettingsSearchHit, SettingsSearchKind,
    SettingsSearchView, SettingsStorageView, SoundSection, UI_SETTINGS_SEARCH_KEY,
    UI_SETTINGS_STORAGE_KEY,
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
            s.search.set_if_changed(view);
        }
    }

    fn publish_storage(&self, view: SettingsStorageView) {
        if let Some(s) = self
            .slices
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            s.storage.set_if_changed(view);
        }
    }

    fn run_search(&self, app: &App) -> SettingsSearchView {
        let lang = app.state::<SettingsHandle>().read(|s| s.language);
        let chat_shown = is_chat_shown(app);
        let caps = *app.state::<Capabilities>();
        let (query, voice_visible) = {
            let guard = self.mount.lock().unwrap_or_else(PoisonError::into_inner);
            (guard.query.clone(), guard.voice_visible)
        };
        let view = self
            .search_engine
            .query(lang, chat_shown, voice_visible, &query, &caps);
        self.publish_search(view.clone());
        view
    }

    fn has_query(&self) -> bool {
        !self
            .mount
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .query
            .trim()
            .is_empty()
    }

    fn is_storage_mounted(&self) -> bool {
        let guard = self.mount.lock().unwrap_or_else(PoisonError::into_inner);
        guard.active && guard.page.as_deref() == Some("storage")
    }

    fn is_appearance_mounted(&self) -> bool {
        let guard = self.mount.lock().unwrap_or_else(PoisonError::into_inner);
        guard.active && guard.page.as_deref() == Some("appearance")
    }
}

pub fn register(app: &mut Builder) -> SettingsSlices {
    let caps = *app
        .state::<Capabilities>()
        .unwrap_or(&Capabilities::desktop());
    let slices = SettingsSlices {
        search: app.slice(UI_SETTINGS_SEARCH_KEY, SettingsSearchView::default()),
        storage: app.slice(UI_SETTINGS_STORAGE_KEY, SettingsStorageView::default()),
    };
    let actions_slice = app.slice(UI_SETTINGS_ACTIONS_KEY, SettingsActionsView::default());
    actions::register(app, actions_slice);
    relocate::register(app);
    app.provide(SettingsController::new());
    app.method("ui.settings_mount", mount);
    app.method("ui.settings_search", search);
    app.method("ui.settings_storage_refresh", storage_refresh);
    if caps.obs {
        app.method("ui.settings_pick_obs_txt", actions_extra::pick_obs_txt);
    }
    slices
}

pub fn bind(app: &App, slices: SettingsSlices) -> AbortHandle {
    let app = app.clone();
    let rt = app.runtime().clone();
    let controller = app.state::<SettingsController>().clone();
    let relocate = app.state::<RelocateController>().clone();
    controller.attach(slices);
    let mut bus = app.store().bus().subscribe();
    let mut drawing = app.watch_drawing();

    rt.spawn(async move {
        let mut tick = tokio::time::interval(STORAGE_POLL);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let (mut dirty_search, mut dirty_storage) = (false, false);
        loop {
            let visible = *drawing.borrow();
            let poll_storage = async {
                if visible {
                    tick.tick().await;
                } else {
                    std::future::pending::<()>().await;
                }
            };
            tokio::select! {
                changed = drawing.changed() => {
                    if changed.is_err() {
                        return;
                    }
                    if *drawing.borrow_and_update() {
                        tick.reset();
                        if dirty_search && controller.has_query() {
                            let _ = controller.run_search(&app);
                        }
                        if (dirty_storage || controller.is_storage_mounted())
                            && controller.is_storage_mounted()
                        {
                            controller.publish_storage(read_storage(&app).await);
                        }
                        if controller.is_appearance_mounted() {
                            crate::ui_appearance::on_appearance_open(&app);
                        }
                        relocate.on_show(&app);
                        dirty_search = false;
                        dirty_storage = false;
                    }
                }
                _ = poll_storage => {
                    if controller.is_storage_mounted() {
                        controller.publish_storage(read_storage(&app).await);
                    }
                }
                msg = bus.recv() => match msg {
                    Ok(Change::Slice(changed)) => {
                        let key = changed.key.as_ref();
                        if matches!(key, sc_settings::SLICE_KEY | sc_chat_app::CONFIG_KEY | sc_chat_app::STATUS_KEY) {
                            if !visible {
                                dirty_search = true;
                            } else if controller.has_query() {
                                let _ = controller.run_search(&app);
                            }
                        } else if matches!(key, sc_cache::SAVED_KEY | sc_cache::BULK_KEY) {
                            if !visible {
                                dirty_storage = true;
                            } else if controller.is_storage_mounted() {
                                controller.publish_storage(read_storage(&app).await);
                            }
                        } else if key == scd_storage::SLICE_KEY && visible {
                            relocate.on_location_change(&app);
                        }
                    }
                    Ok(Change::Event(ev)) if ev.name.as_ref() == scd_storage::PROGRESS_EVENT => {
                        if visible
                            && let Ok(progress) = serde_json::from_value::<StorageRelocateProgress>(
                                (*ev.payload).clone(),
                            )
                        {
                            relocate.on_progress(progress);
                        }
                    }
                    Ok(Change::Event(_)) => {}
                    Err(RecvError::Closed) => return,
                    Err(RecvError::Lagged(_)) => {
                        dirty_search = true;
                        dirty_storage = true;
                    }
                },
            }
        }
    })
    .abort_handle()
}

async fn mount(app: App, args: SettingsMountArgs) -> Result<(), RpcError> {
    let controller = app.state::<SettingsController>().clone();
    let (refresh_storage, opened_appearance) = {
        let mut g = controller
            .mount
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let was_appearance = g.active && g.page.as_deref() == Some("appearance");
        g.active = args.active;
        g.page = args.page;
        if !args.active {
            g.query.clear();
        }
        let now_storage = g.active && g.page.as_deref() == Some("storage");
        let now_appearance = g.active && g.page.as_deref() == Some("appearance");
        (now_storage, now_appearance && !was_appearance)
    };
    if !args.active {
        controller.publish_search(SettingsSearchView::default());
        app.state::<crate::ui_appearance::AppearanceController>()
            .close_theme_if_open(&app);
    }
    if refresh_storage {
        controller.publish_storage(read_storage(&app).await);
    }
    if opened_appearance {
        crate::ui_appearance::on_appearance_open(&app);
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
