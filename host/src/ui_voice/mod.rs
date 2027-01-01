mod build;
mod build_parts;
mod nav;
mod parse;
mod rpc;
mod settings_activation;
mod settings_build;
mod settings_build_cards;
mod settings_card_types;
mod settings_mode;
mod settings_mode_types;
mod settings_rpc;
mod settings_slices;
mod settings_types;
mod types;

use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Slice};
use scd_voice_agent::tools::pages::page_name;
use scd_voice_agent::{
    ACCESS_KEY, CHAT_KEY, CONFIG_KEY, HEARD_KEY, ISLAND_KEY, MODEL_FAMILY, MODELS_KEY, PREVIEW_KEY,
    REPLY_KEY, STATE_KEY, UNDO_KEY, VoiceHeard, VoiceIslandView,
};
use tokio::task::AbortHandle;

use crate::capabilities::Capabilities;
use crate::ui_collection::helpers::set_if_changed;
use crate::ui_gate::{Batch, run_projection};

use self::build::{ReplyTracker, build_heard, build_island, build_mic, build_reply};
use self::settings_slices::VoiceSettingsSlices;

pub use self::settings_card_types::{
    VoiceHeadsetEnabledArgs, VoiceHeadsetGestureArgs, VoiceHistoryReplyUi, VoiceHistoryRowUi,
    VoiceHistorySettingsUiView, VoiceMicItemUi, VoiceMicsSettingsUiView, VoiceOutputItemUi,
    VoiceRecordHotkeyArgs, VoiceRescanArgs, VoiceSpeakModeArgs, VoiceTileUi,
    VoiceToggleMicDeviceArgs, VoiceTogglePreviewArgs, VoiceVoicesSettingsUiView,
    VoiceYouSettingsUiView,
};
pub use self::settings_mode::{
    UI_VOICE_MODE_KEY, VoiceEndpointSaveArgs, VoiceLlmSourceArgs, VoiceModeArgs, VoiceModeOptionUi,
    VoiceModeSettingsUiView, VoiceQwenOptionUi, VoiceSelectQwenArgs,
};
pub use self::settings_types::{
    UI_VOICE_ACTIVATION_KEY, UI_VOICE_CREDITS_KEY, UI_VOICE_HERO_KEY, UI_VOICE_HISTORY_KEY,
    UI_VOICE_MEMORY_KEY, UI_VOICE_MICS_KEY, UI_VOICE_MODELS_SUMMARY_KEY, UI_VOICE_VOICES_KEY,
    UI_VOICE_YOU_KEY, VoiceActivationSettingsUiView, VoiceCreditGroupUi,
    VoiceCreditsSettingsUiView, VoiceHeadsetPhase, VoiceHeroState, VoiceHeroUiView,
    VoiceHotkeyProblemView, VoiceMemorySettingsUiView, VoiceModelsSummaryUiView, VoiceOrbMode,
    VoiceTimeoutOptionUi, VoiceWakeHourUi,
};
pub use self::types::{
    UI_ROUTE_KEY, UI_VOICE_HEARD_KEY, UI_VOICE_ISLAND_KEY, UI_VOICE_MIC_KEY, UI_VOICE_REPLY_KEY,
    UiRoute, UiRouteArgs, UiSettingsSectionArgs, VoiceDownloadSummary, VoiceErrorFix, VoiceFixArgs,
    VoiceFixOutcome, VoiceIslandUiView, VoiceMicUiView, VoiceReplyUiView, VoiceSearchArgs,
    VoiceToolMarkView, VoiceToolName,
};

#[derive(Clone)]
pub struct VoiceUiController {
    voice_enabled: bool,
    route_slice: Slice<UiRoute>,
    mic_slice: Slice<VoiceMicUiView>,
    island_slice: Slice<VoiceIslandUiView>,
    heard_slice: Slice<VoiceHeard>,
    reply_slice: Slice<VoiceReplyUiView>,
    settings: VoiceSettingsSlices,
    tracker: Arc<Mutex<ReplyTracker>>,
    route_lock: Arc<Mutex<()>>,
}

pub struct VoiceUiSlices {
    controller: VoiceUiController,
}

impl VoiceUiController {
    pub(crate) fn set_route(&self, app: &App, pathname: String) -> UiRoute {
        self.apply_route(app, pathname, None, false)
    }

    pub(crate) fn navigate_from_host(
        &self,
        app: &App,
        pathname: String,
        settings_section: Option<String>,
    ) -> UiRoute {
        self.apply_route(app, pathname, settings_section, true)
    }

    pub(crate) fn navigate_from_tray(&self, app: &App, route: &str) -> UiRoute {
        self.navigate_from_host(app, nav::tray_route_pathname(route), None)
    }

    fn apply_route(
        &self,
        app: &App,
        pathname: String,
        explicit_section: Option<String>,
        bump_nav: bool,
    ) -> UiRoute {
        let normalized = crate::ui_scroll::normalize_pathname(&pathname);
        let page = page_name(&normalized).to_owned();
        let (was_voice, next) = {
            let _guard = self
                .route_lock
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let current = self.route_slice.get();
            let was_voice = current.settings_section.as_deref() == Some("voice");
            let settings_section = if page == "settings" {
                explicit_section.or(current.settings_section)
            } else {
                None
            };
            let nav = if bump_nav {
                current.nav.saturating_add(1)
            } else {
                current.nav
            };
            let next = UiRoute {
                pathname: normalized,
                page,
                settings_section,
                nav,
            };
            if current.pathname != next.pathname {
                app.state::<crate::ui_scroll::ScrollController>()
                    .reset_for_route(&next.pathname);
            }
            set_if_changed(&self.route_slice, next.clone());
            (was_voice, next)
        };
        if self.voice_enabled && was_voice && next.settings_section.as_deref() != Some("voice") {
            self.settings.leave_section(app);
        }
        if self.voice_enabled && app.drawing() {
            self.sync_island(app);
        }
        next
    }

    pub(crate) fn set_settings_section(&self, app: &App, section: Option<String>) -> UiRoute {
        let (was_voice, next) = {
            let _guard = self
                .route_lock
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let current = self.route_slice.get();
            let was_voice = current.settings_section.as_deref() == Some("voice");
            let next = UiRoute {
                pathname: current.pathname,
                page: current.page,
                settings_section: section,
                nav: current.nav,
            };
            set_if_changed(&self.route_slice, next.clone());
            (was_voice, next)
        };
        if self.voice_enabled && was_voice && next.settings_section.as_deref() != Some("voice") {
            self.settings.leave_section(app);
        }
        if self.voice_enabled && app.drawing() {
            self.sync_island(app);
        }
        next
    }

    pub(crate) fn set_hotkey_problem(&self, app: &App, problem: Option<VoiceHotkeyProblemView>) {
        self.settings.set_hotkey_problem(app, problem);
    }

    pub(crate) fn set_headset_open(&self, app: &App, open: bool) {
        self.settings.set_headset_open(app, open);
    }

    pub(crate) fn set_rescanning(&self, app: &App, on: bool) -> bool {
        self.settings.set_rescanning(app, on)
    }

    pub(crate) fn close_island_if_open(&self, app: &App) -> bool {
        if !self.voice_enabled {
            return false;
        }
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
        self.settings.sync_all(app);
    }
}

pub fn register(app: &mut Builder) -> VoiceUiSlices {
    let caps = *app
        .state::<Capabilities>()
        .unwrap_or(&Capabilities::desktop());
    let controller = VoiceUiController {
        voice_enabled: caps.voice,
        route_slice: app.slice(UI_ROUTE_KEY, UiRoute::default()),
        mic_slice: app.slice(UI_VOICE_MIC_KEY, VoiceMicUiView::default()),
        island_slice: app.slice(UI_VOICE_ISLAND_KEY, VoiceIslandUiView::default()),
        heard_slice: app.slice(UI_VOICE_HEARD_KEY, VoiceHeard::default()),
        reply_slice: app.slice(UI_VOICE_REPLY_KEY, VoiceReplyUiView::default()),
        settings: VoiceSettingsSlices::register(app),
        tracker: Arc::default(),
        route_lock: Arc::default(),
    };
    app.provide(controller.clone());
    rpc::register_methods(app, caps.voice);
    VoiceUiSlices { controller }
}

pub fn bind(app: &App, slices: VoiceUiSlices) -> Vec<AbortHandle> {
    let caps = *app.state::<Capabilities>();
    let controller = slices.controller;
    if caps.tray {
        let tray_app = app.clone();
        let tray_ctrl = controller.clone();
        app.state::<scd_tray::TrayHandle>()
            .set_on_open_route(move |route| {
                tray_ctrl.navigate_from_tray(&tray_app, route);
            });
    }
    let news_nav = nav::spawn_news_listener(app.clone(), controller.clone());
    if !caps.voice {
        return vec![news_nav];
    }
    if *app.watch_drawing().borrow() {
        controller.sync_all(app);
    }
    let proj_app = app.clone();
    let store = app.store().clone();
    let drawing = app.watch_drawing();
    let proj = app
        .runtime()
        .spawn(async move {
            run_projection(store, drawing, move |batch| match batch {
                Batch::All => controller.sync_all(&proj_app),
                Batch::Keys(keys) => handle_keys(&controller, &proj_app, &keys),
            })
            .await;
        })
        .abort_handle();
    vec![proj, news_nav]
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
    ctrl.settings.handle_keys(app, keys);
}
