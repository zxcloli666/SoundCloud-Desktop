use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const MODEL_KEY: &str = "lyrics_align.model";
pub const JOBS_KEY: &str = "lyrics_align.jobs";
pub const NOTICE_EVENT: &str = "lyrics_align.notice";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LyricsAlignModelState {
    #[default]
    Missing,
    Downloading,
    Partial,
    Ready,
    Corrupt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LyricsAlignModelError {
    Network,
    Corrupt,
    Io,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LyricsAlignModelView {
    pub id: String,
    pub state: LyricsAlignModelState,
    #[ts(type = "number")]
    pub size_bytes: u64,
    #[ts(type = "number")]
    pub done_bytes: u64,
    pub percent: u8,
    pub error: Option<LyricsAlignModelError>,
    pub pending_urn: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LyricsAlignPhase {
    LoadingAudio,
    Aligning,
    Saving,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LyricsAlignAutoPausedReason {
    HighLoad,
    ModelMissing,
    NotCached,
    SignedOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LyricsAlignErrorKind {
    ModelMissing,
    SignInRequired,
    AudioUnavailable,
    UnsupportedAudio,
    TrackTooLong,
    NoPlainLyrics,
    LowConfidence,
    SaveFailed,
    Failed,
}

impl LyricsAlignErrorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ModelMissing => "model_missing",
            Self::SignInRequired => "sign_in_required",
            Self::AudioUnavailable => "audio_unavailable",
            Self::UnsupportedAudio => "unsupported_audio",
            Self::TrackTooLong => "track_too_long",
            Self::NoPlainLyrics => "no_plain_lyrics",
            Self::LowConfidence => "low_confidence",
            Self::SaveFailed => "save_failed",
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LyricsAlignActiveJob {
    pub urn: String,
    pub title: Option<String>,
    pub phase: LyricsAlignPhase,
    pub percent: u8,
    pub auto: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LyricsAlignLoad {
    pub cpu_percent: u8,
    pub gpu_percent: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LyricsAlignError {
    pub urn: String,
    pub kind: LyricsAlignErrorKind,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LyricsAlignJobsView {
    pub active: Option<LyricsAlignActiveJob>,
    pub queued: Vec<String>,
    pub auto_paused_reason: Option<LyricsAlignAutoPausedReason>,
    pub auto_paused_urn: Option<String>,
    pub load: Option<LyricsAlignLoad>,
    pub last_error: Option<LyricsAlignError>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LyricsAlignModelDownloadArgs {
    #[serde(default)]
    #[ts(optional)]
    pub auto_start_urn: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LyricsAlignUrnArgs {
    pub urn: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LyricsAlignCancelArgs {
    #[serde(default)]
    #[ts(optional)]
    pub urn: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LyricsAlignObserveArgs {
    #[serde(default)]
    #[ts(optional)]
    pub urn: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "snake_case"
)]
pub enum LyricsAlignNotice {
    ModelDownloadFailed {
        error: LyricsAlignModelError,
    },
    ModelDeleteFailed,
    Completed {
        urn: String,
        title: Option<String>,
        auto: bool,
    },
    Failed {
        urn: String,
        error: LyricsAlignErrorKind,
        auto: bool,
    },
}
