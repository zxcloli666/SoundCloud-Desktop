use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

pub const HISTORY_CAP: usize = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceSource {
    Hotkey,
    Headset,
    Wake,
    Button,
    Hud,
    Typed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceIntent {
    Play,
    Pause,
    Resume,
    Stop,
    Next,
    Previous,
    SeekForward,
    SeekBackward,
    SeekTo,
    VolumeUp,
    VolumeDown,
    VolumeSet,
    Mute,
    Unmute,
    Like,
    Unlike,
    ShuffleOn,
    ShuffleOff,
    RepeatOne,
    RepeatAll,
    RepeatOff,
    QueueAdd,
    NowPlaying,
    Recognize,
    PlayLikes,
    PlayWave,
    PlaySimilar,
    Undo,
    Help,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceEntityKind {
    Track,
    Artist,
    Album,
    Playlist,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceRowResult {
    Done,
    Asked,
    NotFound,
    Failed,
    Ignored,
    Replied,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct VoiceToolMark {
    pub tool: String,
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub intent: Option<VoiceIntent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub kind: Option<VoiceEntityKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct VoiceRowReply {
    pub voice: String,
    pub text: String,
    pub marks: Vec<VoiceToolMark>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub failed: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct VoiceHistoryRow {
    pub id: String,
    #[ts(type = "number")]
    pub at: i64,
    pub source: VoiceSource,
    pub heard: String,
    pub intents: Vec<VoiceIntent>,
    pub label: String,
    pub result: VoiceRowResult,
    pub undoable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reply: Option<VoiceRowReply>,
}

pub fn rows_from_legacy(raw: &Value) -> Vec<VoiceHistoryRow> {
    let mut rows: Vec<VoiceHistoryRow> = Vec::new();
    for item in raw.as_array().into_iter().flatten() {
        let Ok(row) = serde_json::from_value::<VoiceHistoryRow>(item.clone()) else {
            continue;
        };
        if rows.iter().all(|seen| seen.id != row.id) {
            rows.push(row);
        }
    }
    rows.truncate(HISTORY_CAP);
    rows
}
