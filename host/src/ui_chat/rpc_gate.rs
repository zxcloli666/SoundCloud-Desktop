use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat::{RichText, SendInput};
use sc_chat_app::{Chat, ChatConvArg, ChatHoldArg, ChatResetArg, ChatState, STATUS_KEY};
use sc_chat_runtime::ResetPlan;
use sc_rpc::RpcError;
use serde_json::Value;

use super::ChatUiController;
use super::args::ChatQuickReplyArg;
use super::build::read_slice;
use super::time::classify_chat_error;

pub(crate) fn register_gate_methods(app: &mut Builder) {
    app.method("ui.chat_keychain_retry", keychain_retry)
        .method("ui.chat_reset_open", reset_open)
        .method("ui.chat_reset_close", reset_close)
        .method("ui.chat_reset_confirm", reset_confirm)
        .method("ui.chat_toast_reply_open", toast_reply_open)
        .method("ui.chat_toast_reply_cancel", toast_reply_cancel)
        .method("ui.chat_quick_reply", quick_reply);
}

async fn keychain_retry(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.keychain.pending {
            return Ok(());
        }
        local.keychain.retries = local.keychain.retries.saturating_add(1);
        local.keychain.pending = true;
        local.keychain.failed = false;
    }
    if app.drawing() {
        ctrl.sync_relogin(&app);
    }
    let failed = app
        .dispatch("chat.retry_keychain", Value::Null)
        .await
        .is_err();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.keychain.pending = false;
        local.keychain.failed = failed;
    }
    if app.drawing() {
        ctrl.sync_relogin(&app);
    }
    Ok(())
}

async fn reset_open(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.keychain.reset_open = true;
        local.keychain.reset_failed = false;
    }
    if app.drawing() {
        ctrl.sync_relogin(&app);
    }
    Ok(())
}

async fn reset_close(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.keychain.reset_busy {
            return Ok(());
        }
        local.keychain.reset_open = false;
        local.keychain.reset_failed = false;
    }
    if app.drawing() {
        ctrl.sync_relogin(&app);
    }
    Ok(())
}

async fn reset_confirm(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.keychain.reset_busy {
            return Ok(());
        }
        local.keychain.reset_busy = true;
        local.keychain.reset_failed = false;
    }
    if app.drawing() {
        ctrl.sync_relogin(&app);
    }
    let plan = read_slice::<ChatState>(app.store(), STATUS_KEY)
        .map(|s| s.reset_plan)
        .unwrap_or(ResetPlan::InPlace);
    let res = app
        .dispatch_args("chat.reset_keys", ChatResetArg { plan })
        .await;
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.keychain.reset_busy = false;
        if res.is_ok() {
            local.keychain.reset_open = false;
            local.keychain.reset_failed = false;
            local.keychain.retries = 0;
            local.keychain.failed = false;
        } else {
            local.keychain.reset_failed = true;
        }
    }
    if app.drawing() {
        ctrl.sync_relogin(&app);
    }
    Ok(())
}

async fn toast_reply_open(app: App, arg: ChatConvArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.toast_reply_conv = Some(arg.conv.to_string());
        local.toast_reply_busy = false;
        local.toast_reply_error = None;
    }
    let _ = app
        .dispatch_args(
            "chat.toast_hold",
            ChatHoldArg {
                conv: arg.conv,
                held: true,
            },
        )
        .await;
    if app.drawing() {
        ctrl.sync_toasts(&app);
    }
    Ok(())
}

async fn toast_reply_cancel(app: App, arg: ChatConvArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.toast_reply_conv.as_deref() == Some(arg.conv.to_string().as_str()) {
            local.toast_reply_conv = None;
            local.toast_reply_busy = false;
            local.toast_reply_error = None;
        }
    }
    let _ = app
        .dispatch_args(
            "chat.toast_hold",
            ChatHoldArg {
                conv: arg.conv,
                held: false,
            },
        )
        .await;
    if app.drawing() {
        ctrl.sync_toasts(&app);
    }
    Ok(())
}

async fn quick_reply(app: App, arg: ChatQuickReplyArg) -> Result<(), RpcError> {
    let body = arg.text.trim();
    if body.is_empty() {
        return Ok(());
    }
    let ctrl = app.state::<ChatUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.toast_reply_busy {
            return Ok(());
        }
        local.toast_reply_conv = Some(arg.conv.to_string());
        local.toast_reply_busy = true;
        local.toast_reply_error = None;
    }
    if app.drawing() {
        ctrl.sync_toasts(&app);
    }
    let res = app
        .state::<Chat>()
        .runtime()
        .send(SendInput {
            conversation_id: arg.conv,
            client_id: None,
            text: RichText {
                text: body.to_owned(),
                spans: Vec::new(),
            },
            reply_to: None,
            embeds: Vec::new(),
            forward: None,
        })
        .await;
    match res {
        Ok(_) => {
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                local.toast_reply_conv = None;
                local.toast_reply_busy = false;
                local.toast_reply_error = None;
            }
            let _ = app
                .dispatch_args("chat.toast_dismiss", ChatConvArg { conv: arg.conv })
                .await;
        }
        Err(err) => {
            let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
            local.toast_reply_busy = false;
            local.toast_reply_error = Some(classify_chat_error(&err.to_string()));
        }
    }
    if app.drawing() {
        ctrl.sync_toasts(&app);
    }
    Ok(())
}
