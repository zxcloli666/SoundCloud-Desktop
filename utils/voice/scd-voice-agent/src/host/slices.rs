use sc_app::{Builder, Event, Family, Slice};

use crate::island::VoiceIsland;
use crate::live::*;
use crate::notice::{NOTICE_EVENT, VoiceNotice};
use crate::shown::Shown;

#[derive(Clone)]
pub struct Slices {
    pub state: Shown<VoiceState>,
    pub heard: Shown<VoiceHeard>,
    pub access: Shown<VoiceAccess>,
    pub devices: Shown<VoiceDevices>,
    pub models: Shown<VoiceModels>,
    pub activation: Shown<VoiceActivation>,
    pub preview: Shown<VoicePreview>,
    pub island: Slice<VoiceIsland>,
    pub undo: Shown<Option<VoiceUndo>>,
    pub reply: Shown<VoiceReply>,
    pub chat: Shown<VoiceChat>,
    pub llm_status: Shown<VoiceLlmStatus>,
    pub progress: Family<VoiceModelProgress>,
    pub level: Event<VoiceLevel>,
    pub open_news: Event<()>,
    pub notice: Event<VoiceNotice>,
}

impl Slices {
    pub fn register(app: &mut Builder) -> Self {
        Self {
            state: Shown::new(app.slice(STATE_KEY, VoiceState::default())),
            heard: Shown::new(app.slice(HEARD_KEY, VoiceHeard::default())),
            access: Shown::new(app.slice(
                ACCESS_KEY,
                VoiceAccess {
                    star: false,
                    mic: VoiceMic::Unknown,
                    models_ready: false,
                    needed: Vec::new(),
                },
            )),
            devices: Shown::new(app.slice(DEVICES_KEY, VoiceDevices::default())),
            models: Shown::new(app.slice(MODELS_KEY, VoiceModels::default())),
            activation: Shown::new(app.slice(ACTIVATION_KEY, VoiceActivation::default())),
            preview: Shown::new(app.slice(PREVIEW_KEY, VoicePreview::default())),
            island: app.slice(ISLAND_KEY, VoiceIsland::default()),
            undo: Shown::new(app.slice(UNDO_KEY, None)),
            reply: Shown::new(app.slice(REPLY_KEY, VoiceReply::default())),
            chat: Shown::new(app.slice(CHAT_KEY, VoiceChat::default())),
            llm_status: Shown::new(app.slice(LLM_STATUS_KEY, VoiceLlmStatus::default())),
            progress: app.family(MODEL_FAMILY),
            level: app.event(LEVEL_EVENT),
            open_news: app.event(OPEN_NEWS_EVENT),
            notice: app.event(NOTICE_EVENT),
        }
    }
}
