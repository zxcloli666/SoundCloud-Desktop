use sc_app::{App, Builder};
use sc_rpc::RpcError;
use serde::Deserialize;
use ts_rs::TS;

use crate::handle::VoiceHandle;
use crate::patch::VoicePatch;
use crate::types::VoiceConfigView;
use crate::ui_port::{UiPort, VoiceUiAnswerArgs};

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceNoteArgs {
    pub index: u32,
}

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("voice.patch", patch)
        .method("voice.history_clear", history_clear)
        .method("voice.notes_forget", notes_forget)
        .method("voice.notes_arm", notes_arm)
        .method("voice.notes_clear", notes_clear)
        .method("voice.ui_answer", ui_answer);
}

async fn patch(app: App, args: VoicePatch) -> Result<VoiceConfigView, RpcError> {
    app.state::<VoiceHandle>().patch(args)
}

async fn history_clear(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<VoiceHandle>().clear_history();
    Ok(())
}

async fn notes_forget(app: App, args: VoiceNoteArgs) -> Result<(), RpcError> {
    app.state::<VoiceHandle>().forget_note(args.index as usize)
}

async fn notes_arm(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<VoiceHandle>().arm_notes();
    Ok(())
}

async fn notes_clear(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<VoiceHandle>().clear_notes();
    Ok(())
}

async fn ui_answer(app: App, args: VoiceUiAnswerArgs) -> Result<bool, RpcError> {
    Ok(app.state::<UiPort>().answer(&args.id, args.answer))
}
