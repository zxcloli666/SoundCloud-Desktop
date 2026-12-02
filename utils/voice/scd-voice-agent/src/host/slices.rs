use sc_app::{Builder, Event, Family};

use crate::live::*;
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
    pub progress: Family<VoiceModelProgress>,
    pub level: Event<VoiceLevel>,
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
            progress: app.family(MODEL_FAMILY),
            level: app.event(LEVEL_EVENT),
        }
    }
}
