use serde::{Deserialize, Serialize};
use ts_rs::TS;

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

struct Voice {
    id: &'static str,
    kind: VoiceId,
    gender: VoiceGender,
    server: bool,
}

const VOICES: [Voice; 4] = [
    Voice {
        id: "loli",
        kind: VoiceId::Loli,
        gender: VoiceGender::Female,
        server: true,
    },
    Voice {
        id: "moriarty",
        kind: VoiceId::Moriarty,
        gender: VoiceGender::Male,
        server: true,
    },
    Voice {
        id: "af_heart",
        kind: VoiceId::AfHeart,
        gender: VoiceGender::Female,
        server: false,
    },
    Voice {
        id: "am_michael",
        kind: VoiceId::AmMichael,
        gender: VoiceGender::Male,
        server: false,
    },
];

fn declared(id: &str) -> &'static Voice {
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

pub fn voice_gender(id: &str) -> VoiceGender {
    declared(id).gender
}

pub fn has_server_voice(id: &str) -> bool {
    declared(id).server
}
