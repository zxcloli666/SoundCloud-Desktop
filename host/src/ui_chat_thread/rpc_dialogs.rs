use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat_app::MessageActions;
use sc_rpc::RpcError;
use serde_json::json;

use crate::ui_chat::time::classify_chat_error;
use crate::ui_shell::{ToastTone, push_toast};

use super::ChatThreadUiController;
use super::args::{ChatConvIdArg, ChatMsgDeleteConfirmArg, ChatMsgTargetArg, ChatQueryArg};
use super::state::ForwardLocal;
use super::types::ChatDeleteMsgView;

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_msg_delete_open", msg_delete_open)
        .method("ui.chat_msg_delete_close", msg_delete_close)
        .method("ui.chat_msg_delete_confirm", msg_delete_confirm)
        .method("ui.chat_msg_forward_open", msg_forward_open)
        .method("ui.chat_msg_forward_close", msg_forward_close)
        .method("ui.chat_msg_forward_query", msg_forward_query)
        .method("ui.chat_msg_forward_toggle", msg_forward_toggle)
        .method("ui.chat_msg_forward_send", msg_forward_send);
}

async fn msg_delete_open(app: App, arg: ChatMsgTargetArg) -> Result<(), RpcError> {
    let acts = app
        .dispatch(
            "chat.actions",
            json!({ "conv": arg.conv, "clientId": arg.client_id }),
        )
        .await
        .ok()
        .and_then(|v| serde_json::from_value::<MessageActions>(v).ok())
        .unwrap_or_default();
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.delete_msg = Some(ChatDeleteMsgView {
            conv_id: arg.conv.to_string(),
            client_id: arg.client_id.to_string(),
            can_delete_for_all: acts.delete_for_all,
            busy: false,
            error: None,
        });
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn msg_delete_close(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.delete_msg.as_ref().is_some_and(|d| d.busy) {
            return Ok(());
        }
        local.delete_msg = None;
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn msg_delete_confirm(app: App, arg: ChatMsgDeleteConfirmArg) -> Result<bool, RpcError> {
    let ctrl = app.state::<ChatThreadUiController>().clone();
    let (conv_id, client_id) = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(del) = local.delete_msg.as_mut() else {
            return Ok(false);
        };
        if del.busy {
            return Ok(false);
        }
        del.busy = true;
        del.error = None;
        (del.conv_id.clone(), del.client_id.clone())
    };
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    let res = app
        .dispatch(
            "chat.delete",
            json!({ "conv": conv_id, "clientIds": [client_id], "forAll": arg.for_all }),
        )
        .await;
    match res {
        Ok(_) => {
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                local.delete_msg = None;
            }
            if app.drawing() {
                ctrl.sync_modals(&app);
            }
            Ok(true)
        }
        Err(err) => {
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                if let Some(del) = local.delete_msg.as_mut() {
                    del.busy = false;
                    del.error = Some(classify_chat_error(&err.message));
                }
            }
            if app.drawing() {
                ctrl.sync_modals(&app);
            }
            Ok(false)
        }
    }
}

async fn msg_forward_open(app: App, arg: ChatMsgTargetArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.forward = Some(ForwardLocal {
            from_conv_id: arg.conv.to_string(),
            client_id: arg.client_id.to_string(),
            query: String::new(),
            selected: Vec::new(),
            busy: false,
            error: None,
        });
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn msg_forward_close(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.forward.as_ref().is_some_and(|f| f.busy) {
            return Ok(());
        }
        local.forward = None;
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn msg_forward_query(app: App, arg: ChatQueryArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(fwd) = local.forward.as_mut() {
            fwd.query = arg.query;
        }
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn msg_forward_toggle(app: App, arg: ChatConvIdArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(fwd) = local.forward.as_mut()
            && !fwd.busy
        {
            if let Some(pos) = fwd.selected.iter().position(|id| id == &arg.conv) {
                fwd.selected.remove(pos);
            } else {
                fwd.selected.push(arg.conv);
            }
            fwd.error = None;
        }
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn msg_forward_send(app: App, _: ()) -> Result<bool, RpcError> {
    let ctrl = app.state::<ChatThreadUiController>().clone();
    let (from_conv, client_id, targets) = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(fwd) = local.forward.as_mut() else {
            return Ok(false);
        };
        if fwd.busy || fwd.selected.is_empty() {
            return Ok(false);
        }
        fwd.busy = true;
        fwd.error = None;
        (
            fwd.from_conv_id.clone(),
            fwd.client_id.clone(),
            fwd.selected.clone(),
        )
    };
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    let mut sent = 0usize;
    let mut failed = Vec::new();
    for to in targets {
        let res = app
            .dispatch(
                "chat.forward",
                json!({ "from": from_conv, "clientIds": [client_id], "to": to }),
            )
            .await;
        if res.is_ok() {
            sent += 1;
        } else {
            failed.push(to);
        }
    }
    if sent > 0 {
        push_toast(
            &app,
            ToastTone::Ok,
            "chat.share.sent",
            Some(sent.to_string()),
        );
    }
    if !failed.is_empty() {
        push_toast(
            &app,
            ToastTone::Bad,
            "chat.share.failed",
            Some(failed.len().to_string()),
        );
    }
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if failed.is_empty() {
            local.forward = None;
        } else if let Some(fwd) = local.forward.as_mut() {
            fwd.busy = false;
            fwd.selected = failed;
        }
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(sent > 0)
}
