use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat::ConvId;
use sc_chat_app::{ChatBackdrop, ChatBackdropArg, ChatConvArg};
use sc_rooms::RoomBackdropArgs;
use sc_rpc::RpcError;
use serde_json::Value;

use crate::ui_chat::build::read_slice;
use crate::ui_chat::build_devices::now_ms;
use crate::ui_shell::{ToastTone, push_toast};

use super::ChatBackdropUiController;
use super::args::{BackdropOpenArgs, BackdropSetArgs, BackdropStoredPickArgs};
use super::build::{PENDING_MS, backdrop_of, room_conv_id};
use super::errors::LIMIT_PAUSE_MS;
use super::rpc_extra::{
    clear_public, img_failed, report_send, stored_close, stored_more, stored_open, stored_pick,
    toggle_hide,
};
use super::state::{PendingChoice, RawProblem, RetryAction};
use super::types::{BackdropDialogKind, BackdropReportPhase};

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_backdrop_open", open);
    app.method("ui.chat_backdrop_close", close);
    app.method("ui.chat_backdrop_set", set_preset);
    app.method("ui.chat_backdrop_pick", pick_photo);
    app.method("ui.chat_backdrop_stored_open", stored_open);
    app.method("ui.chat_backdrop_stored_close", stored_close);
    app.method("ui.chat_backdrop_stored_more", stored_more);
    app.method("ui.chat_backdrop_stored_pick", stored_pick);
    app.method("ui.chat_backdrop_stop", stop_upload);
    app.method("ui.chat_backdrop_retry", retry_last);
    app.method("ui.chat_backdrop_hide", toggle_hide);
    app.method("ui.chat_backdrop_clear", clear_public);
    app.method("ui.chat_backdrop_report_send", report_send);
    app.method("ui.chat_backdrop_img_failed", img_failed);
}

pub(crate) fn active_scope_and_conv(
    app: &App,
    ctrl: &ChatBackdropUiController,
) -> (Option<String>, Option<String>) {
    let scope = ctrl
        .local
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .scope
        .clone();
    let conv = scope.clone().or_else(|| room_conv_id(app.store()));
    (scope, conv)
}

pub(crate) fn record_rpc_error(
    ctrl: &ChatBackdropUiController,
    conv_id: Option<&str>,
    err: &RpcError,
    from_stored: bool,
) {
    let now = now_ms();
    let code = err.code.clone();
    let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
    if code == "request_limit" || code == "busy" {
        if let Some(conv) = conv_id {
            local.limited.insert(conv.to_owned(), now + LIMIT_PAUSE_MS);
        }
        local.problem = None;
        return;
    }
    local.problem = Some(RawProblem {
        code,
        from_stored,
        until: None,
    });
}

async fn open(app: App, args: BackdropOpenArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatBackdropUiController>().clone();
    let conv = args.scope.clone().or_else(|| room_conv_id(app.store()));
    let media_id = conv
        .as_deref()
        .and_then(|id| backdrop_of(app.store(), id))
        .and_then(|b| b.media_id.map(|m| m.to_string()));
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.dialog = Some(args.kind);
        local.scope = args.scope.clone();
        local.stored_open = false;
        local.problem = None;
        local.report_media_id = if args.kind == BackdropDialogKind::Report {
            media_id
        } else {
            None
        };
        local.report_phase = BackdropReportPhase::Edit;
        local.report_error = None;
    }
    if let Some(conv_id) = conv {
        ctrl.ensure_tracked(&app, &conv_id);
    }
    ctrl.sync_all(&app);
    ctrl.wake_clock();
    Ok(())
}

async fn close(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatBackdropUiController>().clone();
    let close_storage = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        let was_stored = local.stored_open;
        local.dialog = None;
        local.scope = None;
        local.stored_open = false;
        local.problem = None;
        local.report_media_id = None;
        local.report_phase = BackdropReportPhase::Edit;
        local.report_error = None;
        was_stored
    };
    if close_storage {
        let _ = app.dispatch("chat.storage_close", Value::Null).await;
    }
    ctrl.sync_all(&app);
    Ok(())
}

async fn set_preset(app: App, args: BackdropSetArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatBackdropUiController>().clone();
    let (scope, conv_id) = active_scope_and_conv(&app, &ctrl);
    let Some(conv) = conv_id else {
        return Ok(());
    };
    let prev_key = read_slice::<ChatBackdrop>(
        app.store(),
        &format!("{}{conv}", sc_chat_app::BACKDROP_FAMILY),
    )
    .map(|b| {
        if b.media_id.is_some() {
            "photo".to_owned()
        } else {
            b.preset.unwrap_or_else(|| "none".to_owned())
        }
    })
    .unwrap_or_else(|| "none".to_owned());
    let next_key = args.preset.clone().unwrap_or_else(|| "none".to_owned());
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.problem = None;
        local.last_action = Some(RetryAction::Preset(args.preset.clone()));
        local.pending.insert(
            conv.clone(),
            PendingChoice {
                key: next_key,
                prev_key,
                until: now_ms() + PENDING_MS,
            },
        );
    }
    ctrl.sync_dialog(&app);
    ctrl.wake_clock();

    let res = if let Some(cid) = scope {
        match cid.parse::<ConvId>() {
            Ok(conv) => {
                app.dispatch_args(
                    "chat.backdrop_set",
                    ChatBackdropArg {
                        conv,
                        key: args.preset,
                    },
                )
                .await
            }
            Err(err) => Err(RpcError::new(RpcError::BAD_ARGS, err.to_string())),
        }
    } else {
        app.dispatch_args(
            "rooms.set_backdrop",
            RoomBackdropArgs {
                preset: args.preset,
            },
        )
        .await
    };
    if let Err(err) = res {
        {
            let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
            local.pending.remove(&conv);
        }
        record_rpc_error(&ctrl, Some(&conv), &err, false);
    }
    ctrl.sync_dialog(&app);
    ctrl.sync_layer(&app, &conv);
    ctrl.wake_clock();
    Ok(())
}

async fn pick_photo(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatBackdropUiController>().clone();
    let (scope, conv_id) = active_scope_and_conv(&app, &ctrl);
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.problem = None;
        local.last_action = Some(RetryAction::Pick);
    }
    ctrl.sync_dialog(&app);
    let res = if let Some(cid) = scope {
        match cid.parse::<ConvId>() {
            Ok(conv) => {
                app.dispatch_args("chat.backdrop_pick", ChatConvArg { conv })
                    .await
            }
            Err(err) => Err(RpcError::new(RpcError::BAD_ARGS, err.to_string())),
        }
    } else {
        app.dispatch("rooms.backdrop_pick", Value::Null).await
    };
    if let Err(err) = res {
        record_rpc_error(&ctrl, conv_id.as_deref(), &err, false);
    }
    ctrl.sync_dialog(&app);
    if let Some(conv) = conv_id {
        ctrl.sync_layer(&app, &conv);
    }
    ctrl.wake_clock();
    Ok(())
}

async fn stop_upload(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatBackdropUiController>().clone();
    let (scope, conv_id) = active_scope_and_conv(&app, &ctrl);
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.problem = None;
    }
    let is_chat = scope.is_some();
    let res = if let Some(cid) = scope {
        match cid.parse::<ConvId>() {
            Ok(conv) => {
                app.dispatch_args("chat.backdrop_stop", ChatConvArg { conv })
                    .await
            }
            Err(err) => Err(RpcError::new(RpcError::BAD_ARGS, err.to_string())),
        }
    } else {
        app.dispatch("rooms.backdrop_stop", Value::Null).await
    };
    if res.is_err() {
        let key = if is_chat {
            "chat.backdrop.errors.generic"
        } else {
            "chat.room.errors.generic"
        };
        push_toast(&app, ToastTone::Bad, key, None);
    }
    ctrl.sync_dialog(&app);
    if let Some(conv) = conv_id {
        ctrl.sync_layer(&app, &conv);
    }
    Ok(())
}

async fn retry_last(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatBackdropUiController>().clone();
    let action = ctrl
        .local
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .last_action
        .clone();
    match action {
        Some(RetryAction::Preset(preset)) => set_preset(app, BackdropSetArgs { preset }).await,
        Some(RetryAction::Stored { source, media_id }) => {
            stored_pick(app, BackdropStoredPickArgs { source, media_id }).await
        }
        Some(RetryAction::Pick) | None => pick_photo(app, ()).await,
    }
}
