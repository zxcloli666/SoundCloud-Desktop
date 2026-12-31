use scd_voice_agent::chat::Failure;
use scd_voice_agent::{
    VoiceEntityKind, VoiceErrorCode, VoiceGender, VoiceId, VoiceIntent, VoiceIslandView, VoicePhase,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_ROUTE_KEY: &str = "ui.route";
pub const UI_VOICE_MIC_KEY: &str = "ui.voice_mic";
pub const UI_VOICE_ISLAND_KEY: &str = "ui.voice_island";
pub const UI_VOICE_HEARD_KEY: &str = "ui.voice_heard";
pub const UI_VOICE_REPLY_KEY: &str = "ui.voice_reply";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct UiRoute {
    pub pathname: String,
    pub page: String,
    pub settings_section: Option<String>,
    #[ts(type = "number")]
    pub nav: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct UiRouteArgs {
    pub pathname: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct UiSettingsSectionArgs {
    pub section: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceMicUiView {
    pub visible: bool,
    pub listening: bool,
    pub busy: bool,
    pub phase: VoicePhase,
}

impl Default for VoiceMicUiView {
    fn default() -> Self {
        Self {
            visible: false,
            listening: false,
            busy: false,
            phase: VoicePhase::Idle,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceDownloadSummary {
    #[ts(type = "number")]
    pub done: u64,
    #[ts(type = "number")]
    pub total: u64,
    pub percent: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceErrorFix {
    Star,
    Privacy,
    Download,
    RetryEngine,
    RetryListen,
    PickMic,
    PickVoice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceToolName {
    Pause,
    Resume,
    Next,
    Previous,
    Seek,
    Volume,
    Like,
    Shuffle,
    Repeat,
    Speed,
    Undo,
    PlayLikes,
    PlayWave,
    PlaySimilar,
    Play,
    QueueAdd,
    Search,
    PlayFound,
    ListTracks,
    PlayList,
    OpenPage,
    GetSettings,
    SetSetting,
    AppIcon,
    Lyrics,
    LyricsAlign,
    QueueList,
    QueueClear,
    AddToPlaylist,
    Screen,
    Press,
    TypeText,
    Scroll,
    PlayScreen,
    OpenItem,
    SleepTimer,
    Effect,
    SoundWindow,
    PlayerButtons,
    PlayerButton,
    PlayStation,
    RefreshStation,
    Dislike,
    Superlike,
    Together,
    OpenRooms,
    GoPlusQuality,
    AskUser,
    TalkMode,
    Remember,
    Forget,
    OpenNews,
    LatestNews,
    MiniPlayer,
    MiniPlayerGameMode,
    MiniPlayerClickThrough,
    OpenDiscoverCharts,
    OpenTagShop,
    ActionHistory,
    RecognizeTrack,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceToolMarkView {
    pub tool: Option<VoiceToolName>,
    pub raw_tool: String,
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

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceIslandUiView {
    pub shown: bool,
    pub view: VoiceIslandView,
    pub download: Option<VoiceDownloadSummary>,
    pub voice_id: VoiceId,
    pub voice_gender: VoiceGender,
    pub speaking: bool,
    pub coming: bool,
    pub following: bool,
    pub talking: bool,
    pub input: Option<String>,
    pub undo_id: Option<String>,
    pub undo_ms: u32,
    pub held: bool,
    pub mac: bool,
    pub fix: Option<VoiceErrorFix>,
    pub chat_failure: Option<Failure>,
}

impl Default for VoiceIslandUiView {
    fn default() -> Self {
        Self {
            shown: false,
            view: VoiceIslandView::Hidden,
            download: None,
            voice_id: VoiceId::Loli,
            voice_gender: VoiceGender::Female,
            speaking: false,
            coming: false,
            following: false,
            talking: false,
            input: None,
            undo_id: None,
            undo_ms: scd_voice_agent::UNDO_WINDOW_MS as u32,
            held: false,
            mac: cfg!(target_os = "macos"),
            fix: None,
            chat_failure: None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceReplyUiView {
    pub id: String,
    pub chunks: Vec<String>,
    pub text: String,
    pub marks: Vec<VoiceToolMarkView>,
    pub done: bool,
    pub failure: Option<Failure>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceFixArgs {
    pub code: VoiceErrorCode,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceFixOutcome {
    pub navigate: Option<String>,
    pub settings_section: Option<String>,
    pub open_star: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceSearchArgs {
    pub query: String,
}
