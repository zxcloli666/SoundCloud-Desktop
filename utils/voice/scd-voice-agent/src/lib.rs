mod handle;
mod held;
mod history;
mod hotkey;
mod legacy;
mod normalize;
mod notes;
mod patch;
mod register;
mod rpc;
mod types;
mod voices;
mod wake;

pub use handle::{Clock, VoiceHandle};
pub use history::{
    HISTORY_CAP, VoiceEntityKind, VoiceHistoryRow, VoiceIntent, VoiceRowReply, VoiceRowResult,
    VoiceSource, VoiceToolMark,
};
pub use hotkey::{DUPLICATE as HOTKEY_DUPLICATE, INVALID as HOTKEY_INVALID};
pub use legacy::{READINGS_CAP, Reading};
pub use notes::{NOTE_MAX, NOTES_CAP};
pub use patch::{
    VoiceActivationPatch, VoiceBoostsPatch, VoiceFollowPatch, VoiceListenPatch, VoiceListenerPatch,
    VoicePatch, VoiceRelationPatch, VoiceSpeakPatch, VoiceWakePatch,
};
pub use register::{
    CONFIG_KEY, HISTORY_KEY, NOTES_KEY, VoiceDeps, WAKE_KEY, register, system_clock,
};
pub use rpc::VoiceNoteArgs;
pub use types::*;
pub use voices::{DEFAULT_VOICE, VoiceGender, has_server_voice, known_voice, voice_gender};
pub use wake::{VoiceWake, VoiceWakeHour, WAKE_WINDOW_MS, WakeMark};
