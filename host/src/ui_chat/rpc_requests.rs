use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat::ConversationKind;
use sc_chat_app::{CONV_FAMILY, ChatConv, ChatConvArg, ChatUserArg};
use sc_news::NewsActArgs;
use sc_rpc::RpcError;

use crate::ui_shell::{ToastTone, push_toast};

use super::ChatUiController;
use super::args::{ChatNewsActArg, ChatRequestActArg};
use super::build::read_slice;
use super::time::classify_chat_error;
use super::types::{ChatErrorCode, ChatReportPhase, ChatReportTargetView, ChatRequestAction};

pub(crate) fn register_request_methods(app: &mut Builder) {
    app.method("ui.chat_news_act", news_act)
        .method("ui.chat_request_act", request_act);
}

fn chat_error_toast_key(code: ChatErrorCode) -> &'static str {
    match code {
        ChatErrorCode::Unavailable => "chat.error.unavailable",
        ChatErrorCode::RequestLimit => "chat.error.request_limit",
        ChatErrorCode::TooYoung => "chat.error.too_young",
        ChatErrorCode::SendLimited => "chat.error.send_limited",
        ChatErrorCode::SlowMode => "chat.error.slow_mode",
        ChatErrorCode::Busy => "chat.error.busy",
        ChatErrorCode::Offline => "chat.error.offline",
        ChatErrorCode::Disabled => "chat.error.disabled",
        ChatErrorCode::SendPaused => "chat.error.send_paused",
        ChatErrorCode::Muted => "chat.error.muted",
        ChatErrorCode::NotMember => "chat.error.not_member",
        ChatErrorCode::Generic => "chat.error.generic",
    }
}

fn push_chat_error(app: &App, raw: &str) {
    let key = chat_error_toast_key(classify_chat_error(raw));
    push_toast(app, ToastTone::Bad, key, None);
}

async fn news_act(app: App, arg: ChatNewsActArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.news_busy_action.is_some() {
            return Ok(());
        }
        local.news_busy_item = Some(arg.item_id.clone());
        local.news_busy_action = Some(arg.action_id.clone());
    }
    if app.drawing() {
        ctrl.sync_shell(&app);
    }
    let res = app
        .dispatch_args(
            "news.act",
            NewsActArgs {
                item_id: arg.item_id,
                action_id: arg.action_id,
            },
        )
        .await;
    let failed = match res {
        Ok(val) => val["ok"].as_bool() != Some(true),
        Err(_) => true,
    };
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.news_busy_item = None;
        local.news_busy_action = None;
    }
    if app.drawing() {
        ctrl.sync_shell(&app);
    }
    if failed {
        push_toast(&app, ToastTone::Bad, "chat.news_act_failed", None);
    }
    Ok(())
}

async fn request_act(app: App, arg: ChatRequestActArg) -> Result<bool, RpcError> {
    let ctrl = app.state::<ChatUiController>().clone();
    let key = arg.conv.to_string();
    let conv = read_slice::<ChatConv>(app.store(), &format!("{CONV_FAMILY}{key}"));

    if arg.action == ChatRequestAction::Report {
        if let Some(conv) = conv
            && conv.kind == ConversationKind::Direct
            && let Some(peer) = conv.peer
        {
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                if let Some(handle) = local.report_close.take() {
                    handle.abort();
                }
                local.report_target = Some(ChatReportTargetView {
                    conv_id: key,
                    name: conv.title.unwrap_or_default(),
                    user_id: Some(peer),
                    seq_from: 1,
                    seq_to: i64::from(conv.unread.max(1)),
                    phase: ChatReportPhase::Idle,
                    error: None,
                });
            }
            if app.drawing() {
                ctrl.sync_modals(&app);
            }
        }
        return Ok(false);
    }

    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if !local.busy_requests.insert(key.clone()) {
            return Ok(false);
        }
    }
    if app.drawing() {
        ctrl.sync_list(&app);
    }

    let closed = match arg.action {
        ChatRequestAction::Accept => {
            if let Err(err) = app
                .dispatch_args("chat.accept", ChatConvArg { conv: arg.conv })
                .await
            {
                push_chat_error(&app, &err.message);
            }
            false
        }
        ChatRequestAction::Decline => match app
            .dispatch_args("chat.decline", ChatConvArg { conv: arg.conv })
            .await
        {
            Ok(_) => {
                let _ = app
                    .dispatch_args("chat.dock_close_tab", ChatConvArg { conv: arg.conv })
                    .await;
                true
            }
            Err(err) => {
                push_chat_error(&app, &err.message);
                false
            }
        },
        ChatRequestAction::Block => {
            let Some(peer) = conv.and_then(|c| c.peer) else {
                push_toast(&app, ToastTone::Bad, "chat.error.generic", None);
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                local.busy_requests.remove(&key);
                drop(local);
                if app.drawing() {
                    ctrl.sync_list(&app);
                }
                return Ok(false);
            };
            match app
                .dispatch_args("chat.block", ChatUserArg { user_id: peer })
                .await
            {
                Ok(_) => match app
                    .dispatch_args("chat.decline", ChatConvArg { conv: arg.conv })
                    .await
                {
                    Ok(_) => {
                        let _ = app
                            .dispatch_args("chat.dock_close_tab", ChatConvArg { conv: arg.conv })
                            .await;
                        true
                    }
                    Err(err) => {
                        push_chat_error(&app, &err.message);
                        false
                    }
                },
                Err(err) => {
                    push_chat_error(&app, &err.message);
                    false
                }
            }
        }
        ChatRequestAction::Report => false,
    };

    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.busy_requests.remove(&key);
    }
    if app.drawing() {
        ctrl.sync_list(&app);
    }
    Ok(closed)
}
