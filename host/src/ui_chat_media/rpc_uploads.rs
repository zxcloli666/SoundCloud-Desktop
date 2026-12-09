use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat::ConversationPatch;
use sc_chat_app::{
    Chat, ChatAttachError, ChatIdsArg, ChatMediaArg, ChatUpdateArg, ChatUpload, ChatUploadArg,
    UPLOAD_FAMILY,
};
use sc_rpc::RpcError;

use crate::ui_chat::build::read_slice;
use crate::ui_shell::{ToastTone, push_toast};

use super::ChatMediaUiController;
use super::args::{ChatGateOpenArg, ChatMediaConvArg, ChatUploadIdArg, ChatUploadIdsArg};
use super::types::ChatGateNoteView;

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_upload_retry", upload_retry)
        .method("ui.chat_upload_retry_many", upload_retry_many)
        .method("ui.chat_upload_cancel", upload_cancel)
        .method("ui.chat_tray_toggle", tray_toggle)
        .method("ui.chat_tray_close", tray_close)
        .method("ui.chat_gate_open", gate_open)
        .method("ui.chat_gate_close", gate_close)
        .method("ui.chat_avatar_pick", avatar_pick)
        .method("ui.chat_avatar_clear", avatar_clear);
}

async fn upload_retry(app: App, arg: ChatUploadIdArg) -> Result<(), RpcError> {
    if app
        .dispatch_args("chat.upload_retry", ChatUploadArg { id: arg.id })
        .await
        .is_err()
    {
        push_toast(&app, ToastTone::Bad, "chat.media.error.generic", None);
    }
    Ok(())
}

async fn upload_retry_many(app: App, arg: ChatUploadIdsArg) -> Result<(), RpcError> {
    if app
        .dispatch_args("chat.upload_retry_many", ChatIdsArg { ids: arg.ids })
        .await
        .is_err()
    {
        push_toast(&app, ToastTone::Bad, "chat.media.error.generic", None);
    }
    Ok(())
}

async fn upload_cancel(app: App, arg: ChatUploadIdArg) -> Result<(), RpcError> {
    let upload = read_slice::<ChatUpload>(app.store(), &format!("{UPLOAD_FAMILY}{}", arg.id));
    if let Some(u) = upload
        && u.staged
    {
        if app
            .dispatch_args(
                "chat.attach_remove",
                ChatMediaArg {
                    conv: u.conv,
                    id: arg.id,
                },
            )
            .await
            .is_err()
        {
            push_toast(&app, ToastTone::Bad, "chat.media.error.generic", None);
        }
        return Ok(());
    }
    if app
        .dispatch_args("chat.upload_cancel", ChatUploadArg { id: arg.id })
        .await
        .is_err()
    {
        push_toast(&app, ToastTone::Bad, "chat.media.error.generic", None);
    }
    Ok(())
}

async fn tray_toggle(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.tray_open = !local.tray_open;
    }
    if app.drawing() {
        ctrl.sync_uploads(&app);
    }
    Ok(())
}

async fn tray_close(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.tray_open = false;
    }
    if app.drawing() {
        ctrl.sync_uploads(&app);
    }
    Ok(())
}

async fn gate_open(app: App, arg: ChatGateOpenArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.gate_note = Some(ChatGateNoteView {
            conv_id: arg.conv.to_string(),
            gate: arg.gate,
            room_host: arg.room_host,
        });
    }
    if app.drawing() {
        ctrl.sync_overlays(&app);
    }
    Ok(())
}

async fn gate_close(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.gate_note = None;
    }
    if app.drawing() {
        ctrl.sync_overlays(&app);
    }
    Ok(())
}

async fn avatar_pick(app: App, arg: ChatMediaConvArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>().clone();
    let chat = app.state::<Chat>().clone();
    match chat.pick_avatar(arg.conv).await {
        Ok(_) => {}
        Err(ChatAttachError::Gate { gate, room_host }) => {
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                local.gate_note = Some(ChatGateNoteView {
                    conv_id: arg.conv.to_string(),
                    gate,
                    room_host,
                });
            }
            if app.drawing() {
                ctrl.sync_overlays(&app);
            }
        }
        Err(ChatAttachError::Error(_)) => {
            push_toast(&app, ToastTone::Bad, "chat.media.avatar_failed", None);
        }
    }
    Ok(())
}

async fn avatar_clear(app: App, arg: ChatMediaConvArg) -> Result<(), RpcError> {
    let patch = ConversationPatch {
        meta: None,
        me: None,
        avatar: Some(sc_chat::AvatarChange::Clear),
    };
    if app
        .dispatch_args(
            "chat.update",
            ChatUpdateArg {
                conv: arg.conv,
                patch,
            },
        )
        .await
        .is_err()
    {
        push_toast(&app, ToastTone::Bad, "chat.media.avatar_failed", None);
    }
    Ok(())
}
