use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat_app::{ChatModerateArg, PublicAction};
use sc_rpc::RpcError;

use crate::ui_chat::build_devices::now_ms;
use crate::ui_chat::time::classify_chat_error;
use crate::ui_shell::{ToastTone, push_toast};

use super::ChatThreadUiController;
use super::args::{ChatPublicQuickModArg, ChatSanctionOpenArg, ChatSanctionSubmitArg};
use super::rpc::push_chat_err;
use super::types::{ChatSanctionKind, ChatSanctionView};

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_public_sanction_open", sanction_open)
        .method("ui.chat_public_sanction_close", sanction_close)
        .method("ui.chat_public_sanction_submit", sanction_submit)
        .method("ui.chat_public_quick_moderate", quick_moderate);
}

async fn sanction_open(app: App, arg: ChatSanctionOpenArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.sanction = Some(ChatSanctionView {
            conv_id: arg.conv.to_string(),
            user_id: arg.user_id,
            name: arg.name,
            avatar: arg.avatar,
            kind: arg.kind,
            seconds: arg.seconds,
            busy: false,
            error: None,
        });
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn sanction_close(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.sanction.as_ref().is_some_and(|s| s.busy) {
            return Ok(());
        }
        local.sanction = None;
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn sanction_submit(app: App, arg: ChatSanctionSubmitArg) -> Result<bool, RpcError> {
    let ctrl = app.state::<ChatThreadUiController>().clone();
    let target = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(s) = local.sanction.as_mut() else {
            return Ok(false);
        };
        if s.busy {
            return Ok(false);
        }
        s.busy = true;
        s.error = None;
        s.clone()
    };
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    let reason = arg
        .reason
        .map(|r| r.trim().to_owned())
        .filter(|r| !r.is_empty());
    let action = match target.kind {
        ChatSanctionKind::Mute => PublicAction::Mute {
            seconds: target.seconds.unwrap_or(600),
            reason,
        },
        ChatSanctionKind::Ban => PublicAction::Ban { reason },
    };
    let res = app
        .dispatch_args(
            "chat.public_moderate",
            ChatModerateArg {
                user_id: target.user_id.clone(),
                action,
            },
        )
        .await;
    match res {
        Ok(_) => {
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                local.sanction = None;
            }
            let (key, text) = match target.kind {
                ChatSanctionKind::Mute => {
                    let until = app
                        .store()
                        .get(sc_chat_app::PUBLIC_KEY)
                        .and_then(|s| {
                            s.value
                                .get("sanctions")
                                .and_then(|m| m.get(&target.user_id))
                                .and_then(|v| v.get("muted_until"))
                                .and_then(|u| u.as_i64())
                        })
                        .unwrap_or_else(|| {
                            now_ms().saturating_add(i64::from(target.seconds.unwrap_or(600)) * 1000)
                        });
                    ("chat.public.muted", format!("{}\t{until}", target.name))
                }
                ChatSanctionKind::Ban => ("chat.public.banned", target.name),
            };
            push_toast(&app, ToastTone::Ok, key, Some(text));
            if app.drawing() {
                ctrl.sync_modals(&app);
            }
            Ok(true)
        }
        Err(err) => {
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                if let Some(s) = local.sanction.as_mut() {
                    s.busy = false;
                    s.error = Some(classify_chat_error(&err.message));
                }
            }
            if app.drawing() {
                ctrl.sync_modals(&app);
            }
            Ok(false)
        }
    }
}

async fn quick_moderate(app: App, arg: ChatPublicQuickModArg) -> Result<bool, RpcError> {
    let res = app
        .dispatch_args(
            "chat.public_moderate",
            ChatModerateArg {
                user_id: arg.user_id,
                action: arg.action.clone(),
            },
        )
        .await;
    match res {
        Ok(_) => {
            match arg.action {
                PublicAction::Unmute => {
                    push_toast(&app, ToastTone::Ok, "chat.public.unmuted", Some(arg.name));
                }
                PublicAction::Unban => {
                    push_toast(&app, ToastTone::Ok, "chat.public.unbanned", Some(arg.name));
                }
                PublicAction::Moderator { on: true } => {
                    push_toast(
                        &app,
                        ToastTone::Ok,
                        "chat.public.moderator_on",
                        Some(arg.name),
                    );
                }
                PublicAction::Moderator { on: false } => {
                    push_toast(
                        &app,
                        ToastTone::Ok,
                        "chat.public.moderator_off",
                        Some(arg.name),
                    );
                }
                PublicAction::SlowMode { seconds: 0 } => {
                    push_toast(&app, ToastTone::Ok, "chat.public.slow_off", None);
                }
                PublicAction::SlowMode { seconds } => {
                    push_toast(
                        &app,
                        ToastTone::Ok,
                        "chat.public.slow_on",
                        Some(seconds.to_string()),
                    );
                }
                _ => {}
            }
            Ok(true)
        }
        Err(err) => {
            push_chat_err(&app, &err.message);
            Ok(false)
        }
    }
}
