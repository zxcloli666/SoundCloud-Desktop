mod actions;
mod actions_extra;
mod actions_hotkeys;
mod actions_types;
mod projection;
mod relocate;
mod search_cache;
mod search_data;
mod search_hits;
mod search_index;
mod search_text;
mod storage;
mod types;

use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Slice};
use sc_rpc::RpcError;
use sc_settings::SettingsHandle;
use tokio::sync::Notify;

use crate::capabilities::Capabilities;

use self::storage::{is_chat_shown, read_storage};
use crate::ui_gate::main_visible;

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

pub use projection::bind;

pub struct SettingsSlices {
    pub search: Slice<SettingsSearchView>,
    pub storage: Slice<SettingsStorageView>,
}

#[derive(Default)]
struct MountState {
    storage_request: u64,
    active: bool,
    page: Option<String>,
    query: String,
    voice_visible: bool,
}

impl MountState {
    fn accepts_storage(&self, request: u64) -> bool {
        self.storage_request == request && self.active && self.page.as_deref() == Some("storage")
    }
}

#[derive(Clone)]
struct SettingsController {
    mount: Arc<Mutex<MountState>>,
    search_engine: Arc<search_data::SearchEngine>,
    slices: Arc<Mutex<Option<SettingsSlices>>>,
    refresh: Arc<Notify>,
}

impl SettingsController {
    fn new() -> Self {
        Self {
            mount: Arc::new(Mutex::new(MountState::default())),
            search_engine: Arc::new(search_data::SearchEngine::default()),
            slices: Arc::new(Mutex::new(None)),
            refresh: Arc::default(),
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

    async fn refresh_storage(&self, app: &App) -> SettingsStorageView {
        if !main_visible(app) {
            return self
                .slices
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .as_ref()
                .map(|s| s.storage.get())
                .unwrap_or_default();
        }
        let request = {
            let mut state = self.mount.lock().unwrap_or_else(PoisonError::into_inner);
            state.storage_request = state.storage_request.wrapping_add(1);
            state.storage_request
        };
        let view = read_storage(app).await;
        let state = self.mount.lock().unwrap_or_else(PoisonError::into_inner);
        if !main_visible(app) || !state.accepts_storage(request) {
            return view;
        }
        if let Some(s) = self
            .slices
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            s.storage.set_if_changed(view.clone());
        }
        view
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

async fn mount(app: App, args: SettingsMountArgs) -> Result<(), RpcError> {
    let controller = app.state::<SettingsController>().clone();
    let (refresh_storage, opened_appearance) = {
        let mut g = controller
            .mount
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let was_appearance = g.active && g.page.as_deref() == Some("appearance");
        g.storage_request = g.storage_request.wrapping_add(1);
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
        controller.refresh.notify_one();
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
    Ok(controller.refresh_storage(&app).await)
}
