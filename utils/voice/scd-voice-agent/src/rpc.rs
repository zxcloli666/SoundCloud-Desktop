use sc_app::{App, Builder};
use sc_rpc::RpcError;
use serde::Deserialize;
use ts_rs::TS;

use crate::handle::VoiceHandle;
use crate::notes::Kept;
use crate::notice::{VoiceNoticeKind, emit_notice};
use crate::patch::VoicePatch;
use crate::types::VoiceConfigView;
use crate::ui_port::{UiPort, VoiceUiAnswerArgs};

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceNoteArgs {
    pub index: u32,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceNoteAddArgs {
    pub text: String,
}

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("voice.patch", patch)
        .method("voice.history_clear", history_clear)
        .method("voice.notes_add", notes_add)
        .method("voice.notes_forget", notes_forget)
        .method("voice.notes_arm", notes_arm)
        .method("voice.notes_clear", notes_clear)
        .method("voice.ui_answer", ui_answer);
}

async fn patch(app: App, args: VoicePatch) -> Result<VoiceConfigView, RpcError> {
    let res = app.state::<VoiceHandle>().patch(args);
    if res.is_err() {
        emit_notice(&app, VoiceNoticeKind::PatchFailed);
    }
    res
}

async fn history_clear(app: App, _: ()) -> Result<(), RpcError> {
    let res = app.state::<VoiceHandle>().clear_history_checked().await;
    if res.is_err() {
        emit_notice(&app, VoiceNoticeKind::HistoryClearFailed);
    }
    res
}

async fn notes_add(app: App, args: VoiceNoteAddArgs) -> Result<bool, RpcError> {
    let handle = app.state::<VoiceHandle>();
    match handle.remember_note(&args.text) {
        Kept::Ok => {
            if let Err(err) = handle.flush_notes().await {
                emit_notice(&app, VoiceNoticeKind::NotesAddFailed);
                return Err(err);
            }
            Ok(true)
        }
        Kept::Full => {
            emit_notice(&app, VoiceNoticeKind::NotesAddFailed);
            Err(RpcError::new(RpcError::BAD_ARGS, "memory is full"))
        }
        Kept::Empty => Ok(false),
    }
}

async fn notes_forget(app: App, args: VoiceNoteArgs) -> Result<(), RpcError> {
    let res = app.state::<VoiceHandle>().forget_note(args.index as usize);
    if res.is_err() {
        emit_notice(&app, VoiceNoticeKind::NotesForgetFailed);
    }
    res
}

async fn notes_arm(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<VoiceHandle>().arm_notes();
    Ok(())
}

async fn notes_clear(app: App, _: ()) -> Result<(), RpcError> {
    let handle = app.state::<VoiceHandle>();
    handle.clear_notes();
    if let Err(err) = handle.flush_notes().await {
        emit_notice(&app, VoiceNoticeKind::NotesForgetFailed);
        return Err(err);
    }
    Ok(())
}

async fn ui_answer(app: App, args: VoiceUiAnswerArgs) -> Result<bool, RpcError> {
    Ok(app.state::<UiPort>().answer(&args.id, args.answer))
}
