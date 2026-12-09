use std::sync::PoisonError;
use std::time::Duration;

use sc_app::{App, Builder};
use sc_chat_app::{COMPOSE_FAMILY, Chat, ChatAttachError, ChatCompose, ChatConvArg};
use sc_rpc::RpcError;

use crate::ui_chat::build::read_slice;
use crate::ui_chat::build_devices::now_ms;
use crate::ui_shell::{ToastTone, push_toast};

use super::ChatMediaUiController;
use super::args::ChatMediaConvArg;
use super::state::AlbumUndoLocal;
use super::types::ChatGateNoteView;

const ALBUM_UNDO_MS: i64 = 5_000;

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_attach_pick", attach_pick)
        .method("ui.chat_attach_skipped_clear", skipped_clear)
        .method("ui.chat_album_cancel_start", album_cancel_start)
        .method("ui.chat_album_cancel_undo", album_cancel_undo);
}

async fn attach_pick(app: App, arg: ChatMediaConvArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>().clone();
    let chat = app.state::<Chat>().clone();
    match chat.pick_attachments(arg.conv).await {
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
            push_toast(&app, ToastTone::Bad, "chat.media.pick_failed", None);
        }
    }
    Ok(())
}

async fn skipped_clear(app: App, arg: ChatMediaConvArg) -> Result<(), RpcError> {
    let _ = app
        .dispatch_args("chat.attach_skipped_clear", ChatConvArg { conv: arg.conv })
        .await;
    Ok(())
}

async fn album_cancel_start(app: App, arg: ChatMediaConvArg) -> Result<(), RpcError> {
    let Some(compose) =
        read_slice::<ChatCompose>(app.store(), &format!("{COMPOSE_FAMILY}{}", arg.conv))
    else {
        return Ok(());
    };
    let Some(album_id) = compose.album else {
        return Ok(());
    };
    let ctrl = app.state::<ChatMediaUiController>().clone();
    let prev = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.album_undo.take()
    };
    if let Some(mut old) = prev {
        if let Some(handle) = old.timer.take() {
            handle.abort();
        }
        if app
            .dispatch_args("chat.album_cancel", ChatConvArg { conv: old.conv_id })
            .await
            .is_err()
        {
            push_toast(&app, ToastTone::Bad, "chat.media.error.generic", None);
        }
    }
    let turn = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.album_undo_turn += 1;
        local.album_undo_turn
    };
    let task_app = app.clone();
    let task_ctrl = ctrl.clone();
    let conv = arg.conv;
    let handle = app
        .runtime()
        .spawn(async move {
            tokio::time::sleep(Duration::from_millis(ALBUM_UNDO_MS as u64)).await;
            let commit = {
                let mut local = task_ctrl
                    .local
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner);
                if local.album_undo.as_ref().is_some_and(|u| u.turn == turn) {
                    local.album_undo = None;
                    true
                } else {
                    false
                }
            };
            if commit {
                if task_app
                    .dispatch_args("chat.album_cancel", ChatConvArg { conv })
                    .await
                    .is_err()
                {
                    push_toast(&task_app, ToastTone::Bad, "chat.media.error.generic", None);
                }
                if task_app.drawing() {
                    task_ctrl.sync_uploads(&task_app);
                    task_ctrl.sync_overlays(&task_app);
                }
            }
        })
        .abort_handle();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.album_undo = Some(AlbumUndoLocal {
            conv_id: arg.conv,
            album_id,
            until_ms: now_ms() + ALBUM_UNDO_MS,
            turn,
            timer: Some(handle),
        });
    }
    if app.drawing() {
        ctrl.sync_uploads(&app);
        ctrl.sync_overlays(&app);
    }
    ctrl.wake_clock();
    Ok(())
}

async fn album_cancel_undo(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(mut undo) = local.album_undo.take()
            && let Some(handle) = undo.timer.take()
        {
            handle.abort();
        }
    }
    if app.drawing() {
        ctrl.sync_uploads(&app);
        ctrl.sync_overlays(&app);
    }
    Ok(())
}
