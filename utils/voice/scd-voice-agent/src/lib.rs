pub mod chat;
mod exec;
mod handle;
mod held;
mod history;
mod host;
mod hotkey;
mod ids;
mod island;
mod legacy;
mod library;
mod live;
mod normalize;
mod notes;
mod patch;
mod readings;
mod register;
mod rpc;
mod screen;
mod shown;
mod texts;
pub mod tools;
mod types;
mod ui_port;
mod voices;
mod wake;

pub use exec::{
    AppBridge, CatalogLink, ChatRunner, Context, Deps, LatestNews, Listed, Playing, Port, Repeat,
    RoomView, Runner, Sink, SleepView, Stack, StepKind, StepResult, TARGETS, View, execute, invoke,
};
pub use handle::{Clock, VoiceHandle};
pub use history::{
    HISTORY_CAP, VoiceEntityKind, VoiceHistoryRow, VoiceIntent, VoiceRowReply, VoiceRowResult,
    VoiceSource, VoiceToolMark,
};
pub use host::{
    ApiCatalog, ApiServer, CaptureFactory, Commands, HeadsetPort, Link, MainThread, OWNED_SETTLE,
    OutputFactory, Permission, Running, Slices, SystemPermission, Voice, VoiceAnswerArgs,
    VoiceHoldArgs, VoiceHost, VoiceMeterArgs, VoiceModelArgs, VoicePreviewArgs, VoiceSetup,
    VoiceSourceArgs, VoiceTextArgs, VoiceUndoArgs, bind, bind_with, close_island, download_model,
    open_mic_access, start_listening, stop_listening,
};
pub use hotkey::{DUPLICATE as HOTKEY_DUPLICATE, INVALID as HOTKEY_INVALID};
pub use ids::VoiceModelId;
pub use island::{
    AFTER_SPEECH_MS, ASKING_MS, Cancel, FAILED_MS, Island, NOT_FOUND_MS, READ_BASE_MS, READ_MAX_MS,
    READ_PER_CHAR_MS, UNDO_WINDOW_MS, VoiceChatPhase, VoiceIsland, VoiceIslandEntity,
    VoiceIslandItem, VoiceIslandView,
};
pub use legacy::{READINGS_CAP, Reading};
pub use library::{Answer, Later, Lists, Said, Source};
pub use live::*;
pub use notes::{Forgot, Kept, NOTE_MAX, NOTES_CAP, add_note, drop_note};
pub use patch::{
    VoiceActivationPatch, VoiceBoostsPatch, VoiceFollowPatch, VoiceListenPatch, VoiceListenerPatch,
    VoicePatch, VoiceRelationPatch, VoiceSpeakPatch, VoiceWakePatch,
};
pub use readings::{learned, marked, spoken};
pub use register::{
    CONFIG_KEY, HISTORY_KEY, NOTES_KEY, VoiceDeps, WAKE_KEY, register, system_clock,
};
pub use rpc::VoiceNoteArgs;
pub use screen::{
    ARTIST_MAX, CONTROLS_SHOWN, LABEL_MAX, SAME_LABEL_SHOWN, SCREEN_BYTES, TITLE_MAX, TRACKS_SHOWN,
    VALUE_MAX, VoiceControlRole, VoiceDomScreen, VoiceItemKind, VoiceScreen, VoiceScreenControl,
    VoiceScreenRow, VoiceScroll, clamp_screen, clipped, trim_controls, trim_tracks,
};
pub use shown::Shown;
pub use texts::{Reply, ReplyKey, Vars, address_of, reply};
pub use tools::{
    ARG_TEXT_MAX, EXTRA_TOOL_TARGETS, NotesPort, Ran, Registry, TOOL_TARGETS, Tool, ToolEnv,
    ToolRun, TurnCache, VOICE_TOOL_TARGETS, all_tool_targets,
};
pub use types::*;
pub use ui_port::{
    UI_EVENT, UI_TIMEOUT, UiPort, UiPortError, VoiceSoundView, VoiceUiAnswer, VoiceUiAnswerArgs,
    VoiceUiAsk, VoiceUiPanel, VoiceUiRequest,
};
pub use voice_engine::{CommandEvent, Source as EngineSource};
pub use voices::{
    DEFAULT_VOICE, VoiceGender, VoiceId, has_server_voice, known_voice, voice_gender, voice_id_of,
};
pub use wake::{VoiceWake, VoiceWakeHour, WAKE_WINDOW_MS, WakeMark};
