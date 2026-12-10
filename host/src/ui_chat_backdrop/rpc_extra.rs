use std::sync::PoisonError;

use sc_app::App;
use sc_chat::{ConvId, MineOrder};
use sc_chat_app::{
    ChatBackdropArg, ChatBackdropReportArg, ChatBackdropStoredArg, ChatHideArg, ChatStorageArg,
};
use sc_rooms::{RoomBackdropReportArg, RoomBackdropStoredArg};
use sc_rpc::RpcError;
use serde_json::Value;
use uuid::Uuid;

use crate::ui_chat::build_devices::now_ms;
use crate::ui_shell::{ToastTone, push_toast};

use super::ChatBackdropUiController;
use super::args::{
    BackdropConvArgs, BackdropHideArgs, BackdropImgFailedArgs, BackdropReportSendArgs,
    BackdropStoredPickArgs,
};
use super::build::img_retry_delay;
use super::rpc::{active_scope_and_conv, record_rpc_error};
use super::state::{FailedImage, RetryAction};
use super::types::BackdropReportPhase;

pub(crate) async fn stored_open(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatBackdropUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.stored_open = true;
    }
    let _ = app
        .dispatch_args(
            "chat.storage_open",
            ChatStorageArg {
                order: MineOrder::New,
                conv: None,
            },
        )
        .await;
    ctrl.sync_dialog(&app);
    ctrl.sync_stored(&app);
    Ok(())
}

pub(crate) async fn stored_close(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatBackdropUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.stored_open = false;
    }
    let _ = app.dispatch("chat.storage_close", Value::Null).await;
    ctrl.sync_dialog(&app);
    ctrl.sync_stored(&app);
    Ok(())
}

pub(crate) async fn stored_more(app: App, _: ()) -> Result<(), RpcError> {
    let _ = app.dispatch("chat.storage_more", Value::Null).await;
    Ok(())
}

pub(crate) async fn stored_pick(app: App, args: BackdropStoredPickArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatBackdropUiController>().clone();
    let (scope, conv_id) = active_scope_and_conv(&app, &ctrl);
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.stored_open = false;
        local.problem = None;
        local.last_action = Some(RetryAction::Stored {
            source: args.source.clone(),
            media_id: args.media_id.clone(),
        });
    }
    let _ = app.dispatch("chat.storage_close", Value::Null).await;
    ctrl.sync_dialog(&app);
    ctrl.sync_stored(&app);

    let res = match (args.source.parse::<ConvId>(), args.media_id.parse::<Uuid>()) {
        (Ok(source), Ok(media_id)) => {
            if let Some(cid) = scope {
                match cid.parse::<ConvId>() {
                    Ok(conv) => {
                        app.dispatch_args(
                            "chat.backdrop_stored",
                            ChatBackdropStoredArg {
                                conv,
                                source,
                                media_id,
                            },
                        )
                        .await
                    }
                    Err(err) => Err(RpcError::new(RpcError::BAD_ARGS, err.to_string())),
                }
            } else {
                app.dispatch_args(
                    "rooms.backdrop_stored",
                    RoomBackdropStoredArg { source, media_id },
                )
                .await
            }
        }
        (Err(err), _) => Err(RpcError::new(RpcError::BAD_ARGS, err.to_string())),
        (_, Err(err)) => Err(RpcError::new(RpcError::BAD_ARGS, err.to_string())),
    };
    if let Err(err) = res {
        record_rpc_error(&ctrl, conv_id.as_deref(), &err, true);
    }
    ctrl.sync_dialog(&app);
    if let Some(conv) = conv_id {
        ctrl.sync_layer(&app, &conv);
    }
    ctrl.wake_clock();
    Ok(())
}

pub(crate) async fn toggle_hide(app: App, args: BackdropHideArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatBackdropUiController>().clone();
    if let Ok(conv) = args.conv.parse::<ConvId>() {
        let _ = app
            .dispatch_args(
                "chat.backdrop_hide",
                ChatHideArg {
                    conv,
                    hidden: args.hidden,
                },
            )
            .await;
    }
    ctrl.sync_layer(&app, &args.conv);
    ctrl.sync_dialog(&app);
    Ok(())
}

pub(crate) async fn clear_public(app: App, args: BackdropConvArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatBackdropUiController>().clone();
    let res = match args.conv.parse::<ConvId>() {
        Ok(conv) => {
            app.dispatch_args("chat.backdrop_set", ChatBackdropArg { conv, key: None })
                .await
        }
        Err(err) => Err(RpcError::new(RpcError::BAD_ARGS, err.to_string())),
    };
    if res.is_err() {
        push_toast(&app, ToastTone::Bad, "chat.backdrop.errors.generic", None);
    }
    ctrl.sync_layer(&app, &args.conv);
    ctrl.sync_dialog(&app);
    Ok(())
}

pub(crate) async fn report_send(app: App, args: BackdropReportSendArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatBackdropUiController>().clone();
    let (scope, media_id) = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(mid) = local.report_media_id.clone() else {
            return Ok(());
        };
        local.report_phase = BackdropReportPhase::Sending;
        local.report_error = None;
        (local.scope.clone(), mid)
    };
    ctrl.sync_dialog(&app);
    let comment = args
        .comment
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    let res = match media_id.parse::<Uuid>() {
        Ok(media_id) => {
            if let Some(cid) = scope {
                match cid.parse::<ConvId>() {
                    Ok(conv) => {
                        app.dispatch_args(
                            "chat.backdrop_report",
                            ChatBackdropReportArg {
                                conv,
                                media_id,
                                reason: args.reason,
                                comment,
                            },
                        )
                        .await
                    }
                    Err(err) => Err(RpcError::new(RpcError::BAD_ARGS, err.to_string())),
                }
            } else {
                app.dispatch_args(
                    "rooms.backdrop_report",
                    RoomBackdropReportArg {
                        media_id,
                        reason: args.reason,
                        comment,
                    },
                )
                .await
            }
        }
        Err(err) => Err(RpcError::new(RpcError::BAD_ARGS, err.to_string())),
    };
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        match res {
            Ok(_) => {
                local.report_phase = BackdropReportPhase::Sent;
                local.report_error = None;
            }
            Err(err) if err.code == "media_missing" => {
                local.report_phase = BackdropReportPhase::Changed;
                local.report_error = None;
            }
            Err(err) => {
                local.report_phase = BackdropReportPhase::Failed;
                local.report_error = Some(match err.code.as_str() {
                    "request_limit" => "request_limit".to_owned(),
                    "offline" => "offline".to_owned(),
                    _ => "failed".to_owned(),
                });
            }
        }
    }
    ctrl.sync_dialog(&app);
    Ok(())
}

pub(crate) async fn img_failed(app: App, args: BackdropImgFailedArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatBackdropUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        let attempts = local.img_attempts.entry(args.media_id.clone()).or_insert(0);
        let retry_at = now_ms() + img_retry_delay(*attempts);
        *attempts += 1;
        local.failed_imgs.insert(
            args.conv.clone(),
            FailedImage {
                media_id: args.media_id,
                retry_at,
            },
        );
    }
    ctrl.sync_layer(&app, &args.conv);
    ctrl.sync_dialog(&app);
    ctrl.wake_clock();
    Ok(())
}
