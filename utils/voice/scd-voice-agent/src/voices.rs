use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ids::VoiceModelId;
use crate::types::VoiceLanguage;

pub const DEFAULT_VOICE: &str = "loli";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceId {
    Loli,
    Moriarty,
    AfHeart,
    AmMichael,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum VoiceGender {
    Female,
    Male,
}

pub struct VoiceMeta {
    pub id: &'static str,
    pub kind: VoiceId,
    pub gender: VoiceGender,
    pub server: bool,
    pub model: VoiceModelId,
    pub langs: &'static [VoiceLanguage],
    pub tags: &'static [&'static str],
    pub names: &'static [&'static str],
}

pub const VOICES: [VoiceMeta; 4] = [
    VoiceMeta {
        id: "loli",
        kind: VoiceId::Loli,
        gender: VoiceGender::Female,
        server: true,
        model: VoiceModelId::QwenLoli,
        langs: &[VoiceLanguage::Ru, VoiceLanguage::En],
        tags: &["cute", "bright"],
        names: &["Loli", "Лоля", "롤리"],
    },
    VoiceMeta {
        id: "moriarty",
        kind: VoiceId::Moriarty,
        gender: VoiceGender::Male,
        server: true,
        model: VoiceModelId::QwenMoriarty,
        langs: &[VoiceLanguage::Ru, VoiceLanguage::En],
        tags: &["deep"],
        names: &["Moriarty", "Мориарти", "모리아티"],
    },
    VoiceMeta {
        id: "af_heart",
        kind: VoiceId::AfHeart,
        gender: VoiceGender::Female,
        server: false,
        model: VoiceModelId::Kokoro,
        langs: &[VoiceLanguage::En],
        tags: &["warm"],
        names: &["Heart"],
    },
    VoiceMeta {
        id: "am_michael",
        kind: VoiceId::AmMichael,
        gender: VoiceGender::Male,
        server: false,
        model: VoiceModelId::Kokoro,
        langs: &[VoiceLanguage::En],
        tags: &["clear"],
        names: &["Michael"],
    },
];

fn declared(id: &str) -> &'static VoiceMeta {
    VOICES
        .iter()
        .find(|voice| voice.id == id)
        .unwrap_or(&VOICES[0])
}

pub fn known_voice(id: &str) -> &'static str {
    declared(id).id
}

pub fn voice_id_of(id: &str) -> VoiceId {
    declared(id).kind
}

pub fn voice_str(id: VoiceId) -> &'static str {
    VOICES
        .iter()
        .find(|voice| voice.kind == id)
        .unwrap_or(&VOICES[0])
        .id
}

pub fn voice_gender(id: &str) -> VoiceGender {
    declared(id).gender
}

pub fn has_server_voice(id: &str) -> bool {
    declared(id).server
}

pub fn voice_names(id: &str) -> Vec<String> {
    declared(id)
        .names
        .iter()
        .map(|name| (*name).to_owned())
        .collect()
}

pub fn voice_of_model(model: VoiceModelId) -> Option<VoiceId> {
    match model {
        VoiceModelId::QwenLoli => Some(VoiceId::Loli),
        VoiceModelId::QwenMoriarty => Some(VoiceId::Moriarty),
        _ => None,
    }
}
