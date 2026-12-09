use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat_app::{ChatLogArg, ChatModerateArg, PublicAction};
use sc_chat_runtime::PublicLog;
use sc_rpc::RpcError;

use crate::ui_shell::{ToastTone, push_toast};

use super::ChatThreadUiController;
use super::args::ChatPublicLogLiftArg;
use super::rpc::push_chat_err;

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_public_log_open", log_open)
        .method("ui.chat_public_log_more", log_more)
        .method("ui.chat_public_log_lift", log_lift);
}

async fn log_open(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.public_log.open = true;
        local.public_log.entries.clear();
        local.public_log.next = None;
        local.public_log.loading = true;
        local.public_log.failed = false;
    }
    if app.drawing() {
        ctrl.sync_public_log(&app);
    }
    fetch_log_page(&app, &ctrl, None, true).await;
    Ok(())
}

async fn log_more(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>().clone();
    let next = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.public_log.loading || local.public_log.next.is_none() {
            return Ok(());
        }
        local.public_log.loading = true;
        local.public_log.failed = false;
        local.public_log.next
    };
    if app.drawing() {
        ctrl.sync_public_log(&app);
    }
    fetch_log_page(&app, &ctrl, next, false).await;
    Ok(())
}

async fn fetch_log_page(
    app: &App,
    ctrl: &ChatThreadUiController,
    before: Option<uuid::Uuid>,
    reset: bool,
) {
    let res = app
        .dispatch_args("chat.public_log", ChatLogArg { before })
        .await
        .ok()
        .and_then(|v| serde_json::from_value::<PublicLog>(v).ok());
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.public_log.loading = false;
        match res {
            Some(page) => {
                if reset {
                    local.public_log.entries = page.entries;
                } else {
                    local.public_log.entries.extend(page.entries);
                }
                local.public_log.next = page.next;
                local.public_log.failed = false;
            }
            None => {
                local.public_log.failed = true;
            }
        }
    }
    if app.drawing() {
        ctrl.sync_public_log(app);
    }
}

async fn log_lift(app: App, arg: ChatPublicLogLiftArg) -> Result<bool, RpcError> {
    let ctrl = app.state::<ChatThreadUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if !local.public_log.busy.insert(arg.entry_id) {
            return Ok(false);
        }
    }
    if app.drawing() {
        ctrl.sync_public_log(&app);
    }
    let action = if arg.action == "ban" {
        PublicAction::Unban
    } else {
        PublicAction::Unmute
    };
    let res = app
        .dispatch_args(
            "chat.public_moderate",
            ChatModerateArg {
                user_id: arg.user_id,
                action,
            },
        )
        .await;
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.public_log.busy.remove(&arg.entry_id);
    }
    match res {
        Ok(_) => {
            let key = if arg.action == "ban" {
                "chat.public.unbanned"
            } else {
                "chat.public.unmuted"
            };
            push_toast(&app, ToastTone::Ok, key, Some(arg.name));
            fetch_log_page(&app, &ctrl, None, true).await;
            Ok(true)
        }
        Err(err) => {
            push_chat_err(&app, &err.message);
            if app.drawing() {
                ctrl.sync_public_log(&app);
            }
            Ok(false)
        }
    }
}
