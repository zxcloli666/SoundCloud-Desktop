use sc_app::App;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::host::Slices;

pub const NOTICE_EVENT: &str = "voice.notice";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceNoticeKind {
    ModelDownloadFailed,
    ModelDeleteFailed,
    ModelCancelFailed,
    MicAccessFailed,
    NotesAddFailed,
    NotesForgetFailed,
    HistoryClearFailed,
    UndoFailed,
    PreviewFailed,
    DevicesRescanFailed,
    HotkeyFailed,
    PatchFailed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceNotice {
    pub kind: VoiceNoticeKind,
}

pub fn emit_notice(app: &App, kind: VoiceNoticeKind) {
    app.state::<Slices>().notice.emit(&VoiceNotice { kind });
}
