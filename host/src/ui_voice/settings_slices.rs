use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Slice};
use scd_voice_agent::{
    ACCESS_KEY, ACTIVATION_KEY, CHAT_KEY, CONFIG_KEY, DEVICES_KEY, HISTORY_KEY, ISLAND_KEY,
    LLM_STATUS_KEY, MODEL_FAMILY, MODELS_KEY, NOTES_KEY, STATE_KEY, UNDO_KEY, WAKE_KEY,
};

use crate::ui_collection::helpers::set_if_changed;

use super::settings_activation::build_activation;
use super::settings_build::{build_hero, build_models_summary};
use super::settings_build_cards::{
    build_credits, build_history, build_memory, build_mics, build_voices, build_you,
};
use super::settings_card_types::{
    VoiceHistorySettingsUiView, VoiceMicsSettingsUiView, VoiceVoicesSettingsUiView,
    VoiceYouSettingsUiView,
};
use super::settings_mode::{UI_VOICE_MODE_KEY, VoiceModeSettingsUiView, build_mode};
use super::settings_types::{
    UI_VOICE_ACTIVATION_KEY, UI_VOICE_CREDITS_KEY, UI_VOICE_HERO_KEY, UI_VOICE_HISTORY_KEY,
    UI_VOICE_MEMORY_KEY, UI_VOICE_MICS_KEY, UI_VOICE_MODELS_SUMMARY_KEY, UI_VOICE_VOICES_KEY,
    UI_VOICE_YOU_KEY, VoiceActivationSettingsUiView, VoiceCreditsSettingsUiView, VoiceHeroUiView,
    VoiceHotkeyProblemView, VoiceMemorySettingsUiView, VoiceModelsSummaryUiView,
};

#[derive(Default)]
struct ActionState {
    hotkey_problem: Option<VoiceHotkeyProblemView>,
    headset_open: bool,
    rescanning: bool,
}

#[derive(Clone)]
pub(crate) struct VoiceSettingsSlices {
    hero: Slice<VoiceHeroUiView>,
    mode: Slice<VoiceModeSettingsUiView>,
    models_summary: Slice<VoiceModelsSummaryUiView>,
    activation: Slice<VoiceActivationSettingsUiView>,
    mics: Slice<VoiceMicsSettingsUiView>,
    voices: Slice<VoiceVoicesSettingsUiView>,
    you: Slice<VoiceYouSettingsUiView>,
    memory: Slice<VoiceMemorySettingsUiView>,
    history: Slice<VoiceHistorySettingsUiView>,
    credits: Slice<VoiceCreditsSettingsUiView>,
    actions: Arc<Mutex<ActionState>>,
}

impl VoiceSettingsSlices {
    pub(crate) fn register(app: &mut Builder) -> Self {
        Self {
            hero: app.slice(UI_VOICE_HERO_KEY, VoiceHeroUiView::default()),
            mode: app.slice(UI_VOICE_MODE_KEY, VoiceModeSettingsUiView::default()),
            models_summary: app.slice(
                UI_VOICE_MODELS_SUMMARY_KEY,
                VoiceModelsSummaryUiView::default(),
            ),
            activation: app.slice(
                UI_VOICE_ACTIVATION_KEY,
                VoiceActivationSettingsUiView::default(),
            ),
            mics: app.slice(UI_VOICE_MICS_KEY, VoiceMicsSettingsUiView::default()),
            voices: app.slice(UI_VOICE_VOICES_KEY, VoiceVoicesSettingsUiView::default()),
            you: app.slice(UI_VOICE_YOU_KEY, VoiceYouSettingsUiView::default()),
            memory: app.slice(UI_VOICE_MEMORY_KEY, VoiceMemorySettingsUiView::default()),
            history: app.slice(UI_VOICE_HISTORY_KEY, VoiceHistorySettingsUiView::default()),
            credits: app.slice(UI_VOICE_CREDITS_KEY, build_credits()),
            actions: Arc::default(),
        }
    }

    pub(crate) fn leave_section(&self, app: &App) {
        let _ = scd_voice_agent::set_headset_learn(app, false);
        let changed = {
            let mut state = self.actions.lock().unwrap_or_else(PoisonError::into_inner);
            let had = state.hotkey_problem.is_some() || state.headset_open;
            state.hotkey_problem = None;
            state.headset_open = false;
            had
        };
        if changed && app.drawing() {
            self.sync_activation(app);
        }
    }

    pub(crate) fn set_hotkey_problem(&self, app: &App, problem: Option<VoiceHotkeyProblemView>) {
        self.actions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .hotkey_problem = problem;
        if app.drawing() {
            self.sync_activation(app);
        }
    }

    pub(crate) fn set_headset_open(&self, app: &App, open: bool) {
        self.actions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .headset_open = open;
        if app.drawing() {
            self.sync_activation(app);
        }
    }

    pub(crate) fn set_rescanning(&self, app: &App, on: bool) -> bool {
        let changed = {
            let mut state = self.actions.lock().unwrap_or_else(PoisonError::into_inner);
            if state.rescanning == on {
                return false;
            }
            state.rescanning = on;
            true
        };
        if changed && app.drawing() {
            self.sync_mics(app);
        }
        true
    }

    fn sync_activation(&self, app: &App) {
        let (problem, headset_open) = {
            let state = self.actions.lock().unwrap_or_else(PoisonError::into_inner);
            (state.hotkey_problem.clone(), state.headset_open)
        };
        set_if_changed(
            &self.activation,
            build_activation(app.store(), problem, headset_open),
        );
    }

    fn sync_mics(&self, app: &App) {
        let rescanning = self
            .actions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .rescanning;
        set_if_changed(&self.mics, build_mics(app.store(), rescanning));
    }

    pub(crate) fn sync_all(&self, app: &App) {
        set_if_changed(&self.hero, build_hero(app.store()));
        set_if_changed(&self.mode, build_mode(app.store()));
        set_if_changed(&self.models_summary, build_models_summary(app.store()));
        self.sync_activation(app);
        self.sync_mics(app);
        set_if_changed(&self.voices, build_voices(app.store()));
        set_if_changed(&self.you, build_you(app.store()));
        set_if_changed(&self.memory, build_memory(app.store()));
        set_if_changed(&self.history, build_history(app.store()));
        set_if_changed(&self.credits, build_credits());
    }

    pub(crate) fn handle_keys(&self, app: &App, keys: &[String]) {
        let has = |target: &str| keys.iter().any(|k| k == target);
        let has_model_progress = keys.iter().any(|k| k.starts_with(MODEL_FAMILY));

        if has(ACCESS_KEY)
            || has(CONFIG_KEY)
            || has(STATE_KEY)
            || has(MODELS_KEY)
            || has(LLM_STATUS_KEY)
        {
            set_if_changed(&self.hero, build_hero(app.store()));
            set_if_changed(&self.you, build_you(app.store()));
        }
        if has(CONFIG_KEY) || has(MODELS_KEY) || has(LLM_STATUS_KEY) || has_model_progress {
            set_if_changed(&self.mode, build_mode(app.store()));
        }
        if has(MODELS_KEY) || has_model_progress {
            set_if_changed(&self.models_summary, build_models_summary(app.store()));
        }
        if has(CONFIG_KEY) || has(ACTIVATION_KEY) || has(WAKE_KEY) {
            self.sync_activation(app);
        }
        if has(DEVICES_KEY)
            || has(CONFIG_KEY)
            || has(ACCESS_KEY)
            || has(STATE_KEY)
            || has(ISLAND_KEY)
        {
            self.sync_mics(app);
        }
        if has(CONFIG_KEY) || has(DEVICES_KEY) {
            set_if_changed(&self.voices, build_voices(app.store()));
        }
        if has(NOTES_KEY) || has(CHAT_KEY) {
            set_if_changed(&self.memory, build_memory(app.store()));
        }
        if has(HISTORY_KEY) || has(UNDO_KEY) || has(CONFIG_KEY) || has(STATE_KEY) || has(MODELS_KEY)
        {
            set_if_changed(&self.history, build_history(app.store()));
        }
    }
}
