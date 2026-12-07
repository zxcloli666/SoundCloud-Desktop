use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat::{ConversationPatch, Mute, MyPatch};
use sc_chat_app::{CONV_FAMILY, Chat, ChatConv, ChatConvArg};
use sc_rpc::RpcError;
use serde_json::json;

use crate::ui_chat::ChatUiController;
use crate::ui_chat::build::read_slice;
use crate::ui_chat::time::classify_chat_error;
use crate::ui_shell::{ToastTone, push_toast};

use super::ChatThreadUiController;
use super::args::{
    ChatInviteCopyDoneArg, ChatInviteJoinLinkArg, ChatInviteRevokeUiArg, ChatLinkOpenArg,
    ChatMemberRemoveUiArg, ChatMemberRoleUiArg, ChatMsgPinUiArg, ChatMsgReactUiArg,
    ChatMsgTargetArg, ChatThreadTtlArg,
};
use super::types::ChatLinkConfirmView;

pub(crate) fn push_chat_err(app: &App, raw: &str) {
    let code = classify_chat_error(raw);
    let key = match code {
        crate::ui_chat::ChatErrorCode::Unavailable => "chat.error.unavailable",
        crate::ui_chat::ChatErrorCode::RequestLimit => "chat.error.request_limit",
        crate::ui_chat::ChatErrorCode::TooYoung => "chat.error.too_young",
        crate::ui_chat::ChatErrorCode::SendLimited => "chat.error.send_limited",
        crate::ui_chat::ChatErrorCode::SlowMode => "chat.error.slow_mode",
        crate::ui_chat::ChatErrorCode::Busy => "chat.error.busy",
        crate::ui_chat::ChatErrorCode::Offline => "chat.error.offline",
        crate::ui_chat::ChatErrorCode::Disabled => "chat.error.disabled",
        crate::ui_chat::ChatErrorCode::SendPaused => "chat.error.send_paused",
        crate::ui_chat::ChatErrorCode::Muted => "chat.error.muted",
        crate::ui_chat::ChatErrorCode::NotMember => "chat.error.not_member",
        crate::ui_chat::ChatErrorCode::Generic => "chat.error.generic",
    };
    push_toast(app, ToastTone::Bad, key, None);
}

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_invite_create", invite_create)
        .method("ui.chat_invite_revoke", invite_revoke)
        .method("ui.chat_invite_join_link", invite_join_link)
        .method("ui.chat_invite_copy_done", invite_copy_done)
        .method("ui.chat_thread_set_ttl", thread_set_ttl)
        .method("ui.chat_thread_toggle_mute", thread_toggle_mute)
        .method("ui.chat_member_role", member_role)
        .method("ui.chat_member_remove", member_remove)
        .method("ui.chat_msg_react", msg_react)
        .method("ui.chat_msg_pin", msg_pin)
        .method("ui.chat_msg_retry", msg_retry)
        .method("ui.chat_msg_discard", msg_discard)
        .method("ui.chat_link_open", link_open)
        .method("ui.chat_link_close", link_close)
        .method("ui.chat_link_confirm", link_confirm);
}

async fn invite_create(app: App, arg: ChatConvArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(info) = local.info.as_mut() {
            if info.invite_busy {
                return Ok(());
            }
            info.invite_busy = true;
            info.invite_error = None;
        }
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    let res = app
        .dispatch(
            "chat.invite_create",
            json!({ "conv": arg.conv, "options": { "expiresInS": null, "uses": null } }),
        )
        .await;
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(info) = local.info.as_mut() {
            info.invite_busy = false;
            if let Err(err) = &res {
                info.invite_error = Some(classify_chat_error(&err.message));
            }
        }
    }
    if let Err(err) = res {
        push_chat_err(&app, &err.message);
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn invite_revoke(app: App, arg: ChatInviteRevokeUiArg) -> Result<(), RpcError> {
    let res = app
        .dispatch(
            "chat.invite_revoke",
            json!({ "conv": arg.conv, "token": arg.token }),
        )
        .await;
    if let Err(err) = res {
        push_chat_err(&app, &err.message);
    }
    Ok(())
}

async fn invite_join_link(
    app: App,
    arg: ChatInviteJoinLinkArg,
) -> Result<Option<String>, RpcError> {
    let res = app
        .dispatch("chat.invite_join", json!({ "token": arg.token }))
        .await;
    match res {
        Ok(val) => {
            if let Some(conv) = val.as_str().and_then(|s| s.parse().ok()) {
                app.state::<ChatUiController>().emit_open(Some(conv));
                return Ok(Some(conv.to_string()));
            }
            Ok(None)
        }
        Err(err) => {
            push_chat_err(&app, &err.message);
            Ok(None)
        }
    }
}

async fn invite_copy_done(app: App, arg: ChatInviteCopyDoneArg) -> Result<(), RpcError> {
    if arg.ok {
        push_toast(&app, ToastTone::Ok, "chat.invite.copied", None);
    } else {
        push_toast(&app, ToastTone::Bad, "chat.invite.copy_failed", None);
    }
    Ok(())
}

async fn thread_set_ttl(app: App, arg: ChatThreadTtlArg) -> Result<(), RpcError> {
    if let Err(err) = app
        .dispatch("chat.set_ttl", json!({ "conv": arg.conv, "ttl": arg.ttl }))
        .await
    {
        push_chat_err(&app, &err.message);
    }
    Ok(())
}

async fn thread_toggle_mute(app: App, arg: ChatConvArg) -> Result<(), RpcError> {
    let muted = read_slice::<ChatConv>(app.store(), &format!("{CONV_FAMILY}{}", arg.conv))
        .is_some_and(|c| c.muted);
    let mute = if muted { Mute::Off } else { Mute::Forever };
    let patch = ConversationPatch {
        me: Some(MyPatch {
            mute: Some(mute),
            notify: None,
            pinned: None,
            archived: None,
        }),
        ..ConversationPatch::default()
    };
    if let Err(err) = app.state::<Chat>().runtime().update(arg.conv, patch).await {
        push_chat_err(&app, &err.to_string());
    } else {
        app.state::<Chat>().runtime().kick();
    }
    Ok(())
}

async fn member_role(app: App, arg: ChatMemberRoleUiArg) -> Result<(), RpcError> {
    if let Err(err) = app
        .dispatch(
            "chat.member_role",
            json!({ "conv": arg.conv, "userId": arg.user_id, "role": arg.role }),
        )
        .await
    {
        push_chat_err(&app, &err.message);
    }
    Ok(())
}

async fn member_remove(app: App, arg: ChatMemberRemoveUiArg) -> Result<(), RpcError> {
    if let Err(err) = app
        .dispatch(
            "chat.member_remove",
            json!({ "conv": arg.conv, "userId": arg.user_id }),
        )
        .await
    {
        push_chat_err(&app, &err.message);
    }
    Ok(())
}

async fn msg_react(app: App, arg: ChatMsgReactUiArg) -> Result<(), RpcError> {
    if let Err(err) = app
        .dispatch(
            "chat.react",
            json!({ "conv": arg.conv, "clientId": arg.client_id, "emoji": arg.emoji }),
        )
        .await
    {
        push_chat_err(&app, &err.message);
    }
    Ok(())
}

async fn msg_pin(app: App, arg: ChatMsgPinUiArg) -> Result<(), RpcError> {
    if let Err(err) = app
        .dispatch(
            "chat.pin",
            json!({ "conv": arg.conv, "clientId": arg.client_id, "pinned": arg.pinned }),
        )
        .await
    {
        push_chat_err(&app, &err.message);
    }
    Ok(())
}

async fn msg_retry(app: App, arg: ChatMsgTargetArg) -> Result<(), RpcError> {
    if let Err(err) = app
        .dispatch(
            "chat.retry",
            json!({ "conv": arg.conv, "clientId": arg.client_id }),
        )
        .await
    {
        push_chat_err(&app, &err.message);
    }
    Ok(())
}

async fn msg_discard(app: App, arg: ChatMsgTargetArg) -> Result<(), RpcError> {
    if let Err(err) = app
        .dispatch(
            "chat.delete",
            json!({ "conv": arg.conv, "clientIds": [arg.client_id], "forAll": false }),
        )
        .await
    {
        push_chat_err(&app, &err.message);
    }
    Ok(())
}

async fn link_open(app: App, arg: ChatLinkOpenArg) -> Result<(), RpcError> {
    let host = arg
        .url
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or(&arg.url)
        .split(['/', '?', '#'])
        .next()
        .unwrap_or(&arg.url)
        .to_owned();
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.link_confirm = Some(ChatLinkConfirmView { url: arg.url, host });
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn link_close(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.link_confirm = None;
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn link_confirm(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>();
    let url = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.link_confirm.take().map(|c| c.url)
    };
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    if let Some(url) = url {
        let _ = app.dispatch("opener.open_url", json!({ "url": url })).await;
    }
    Ok(())
}
