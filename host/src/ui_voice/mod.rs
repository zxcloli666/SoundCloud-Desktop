mod build;
mod build_parts;
mod parse;
mod rpc;
mod types;

use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Slice};
use scd_voice_agent::tools::pages::page_name;
use scd_voice_agent::{
    ACCESS_KEY, CHAT_KEY, CONFIG_KEY, HEARD_KEY, ISLAND_KEY, MODEL_FAMILY, MODELS_KEY, PREVIEW_KEY,
    REPLY_KEY, STATE_KEY, UNDO_KEY, VoiceHeard, VoiceIslandView,
};
use tokio::task::AbortHandle;

use crate::ui_collection::helpers::set_if_changed;
use crate::ui_gate::{Batch, run_projection};

use self::build::{ReplyTracker, build_heard, build_island, build_mic, build_reply};

pub use self::types::{
    UI_ROUTE_KEY, UI_VOICE_HEARD_KEY, UI_VOICE_ISLAND_KEY, UI_VOICE_MIC_KEY, UI_VOICE_REPLY_KEY,
    UiRoute, UiRouteArgs, UiSettingsSectionArgs, VoiceDownloadSummary, VoiceErrorFix, VoiceFixArgs,
    VoiceFixOutcome, VoiceIslandUiView, VoiceMicUiView, VoiceReplyUiView, VoiceSearchArgs,
    VoiceToolMarkView, VoiceToolName,
};

#[derive(Clone)]
pub struct VoiceUiController {
    route_slice: Slice<UiRoute>,
    mic_slice: Slice<VoiceMicUiView>,
    island_slice: Slice<VoiceIslandUiView>,
    heard_slice: Slice<VoiceHeard>,
    reply_slice: Slice<VoiceReplyUiView>,
    tracker: Arc<Mutex<ReplyTracker>>,
}

pub struct VoiceUiSlices {
    controller: VoiceUiController,
}

impl VoiceUiController {
    pub(crate) fn set_route(&self, app: &App, pathname: String) -> UiRoute {
        let page = page_name(&pathname).to_owned();
        let current = self.route_slice.get();
        let settings_section = if page == "settings" {
            current.settings_section
        } else {
            None
        };
        let next = UiRoute {
            pathname,
            page,
            settings_section,
        };
        set_if_changed(&self.route_slice, next.clone());
        if app.drawing() {
            self.sync_island(app);
        }
        next
    }

    pub(crate) fn set_settings_section(&self, app: &App, section: Option<String>) -> UiRoute {
        let current = self.route_slice.get();
        let next = UiRoute {
            pathname: current.pathname,
            page: current.page,
            settings_section: section,
        };
        set_if_changed(&self.route_slice, next.clone());
        if app.drawing() {
            self.sync_island(app);
        }
        next
    }

    pub(crate) fn close_island_if_open(&self, app: &App) -> bool {
        let current = self.island_slice.get();
        if current.view == VoiceIslandView::Hidden {
            return false;
        }
        scd_voice_agent::close_island(app).is_ok()
    }

    fn sync_mic(&self, app: &App) {
        set_if_changed(&self.mic_slice, build_mic(app.store()));
    }

    fn sync_island(&self, app: &App) {
        let route = self.route_slice.get();
        set_if_changed(&self.island_slice, build_island(app.store(), &route));
    }

    fn sync_heard(&self, app: &App) {
        set_if_changed(&self.heard_slice, build_heard(app.store()));
    }

    fn sync_reply(&self, app: &App) {
        let mut tracker = self.tracker.lock().unwrap_or_else(PoisonError::into_inner);
        let next = build_reply(app.store(), &mut tracker);
        drop(tracker);
        set_if_changed(&self.reply_slice, next);
    }

    fn sync_all(&self, app: &App) {
        self.sync_mic(app);
        self.sync_island(app);
        self.sync_heard(app);
        self.sync_reply(app);
    }
}

pub fn register(app: &mut Builder) -> VoiceUiSlices {
    let controller = VoiceUiController {
        route_slice: app.slice(UI_ROUTE_KEY, UiRoute::default()),
        mic_slice: app.slice(UI_VOICE_MIC_KEY, VoiceMicUiView::default()),
        island_slice: app.slice(UI_VOICE_ISLAND_KEY, VoiceIslandUiView::default()),
        heard_slice: app.slice(UI_VOICE_HEARD_KEY, VoiceHeard::default()),
        reply_slice: app.slice(UI_VOICE_REPLY_KEY, VoiceReplyUiView::default()),
        tracker: Arc::default(),
    };
    app.provide(controller.clone());
    rpc::register_methods(app);
    VoiceUiSlices { controller }
}

pub fn bind(app: &App, slices: VoiceUiSlices) -> AbortHandle {
    let controller = slices.controller;
    if *app.watch_drawing().borrow() {
        controller.sync_all(app);
    }
    let proj_app = app.clone();
    let store = app.store().clone();
    let drawing = app.watch_drawing();
    app.runtime()
        .spawn(async move {
            run_projection(store, drawing, move |batch| match batch {
                Batch::All => controller.sync_all(&proj_app),
                Batch::Keys(keys) => handle_keys(&controller, &proj_app, &keys),
            })
            .await;
        })
        .abort_handle()
}

fn handle_keys(ctrl: &VoiceUiController, app: &App, keys: &[String]) {
    let has = |target: &str| keys.iter().any(|k| k == target);
    let has_model_progress = keys.iter().any(|k| k.starts_with(MODEL_FAMILY));

    if has(ACCESS_KEY) || has(CONFIG_KEY) || has(STATE_KEY) {
        ctrl.sync_mic(app);
    }
    if has(HEARD_KEY) {
        ctrl.sync_heard(app);
    }
    if has(REPLY_KEY) {
        ctrl.sync_reply(app);
    }
    if has(ISLAND_KEY)
        || has(STATE_KEY)
        || has(CONFIG_KEY)
        || has(PREVIEW_KEY)
        || has(UNDO_KEY)
        || has(REPLY_KEY)
        || has(CHAT_KEY)
        || has(MODELS_KEY)
        || has(UI_ROUTE_KEY)
        || has_model_progress
    {
        ctrl.sync_island(app);
    }
}
