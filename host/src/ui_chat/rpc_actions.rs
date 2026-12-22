use std::sync::PoisonError;
use std::time::Duration;

use sc_app::{App, Builder};
use sc_chat::{ReportInput, is_star_chat};
use sc_chat_app::{Chat, ChatConvArg, ChatRemoveArg};
use sc_rpc::RpcError;

use super::ChatUiController;
use super::args::{ChatDeleteConfirmArg, ChatReportSubmitArg};
use super::rpc_devices::register_device_methods;
use super::rpc_gate::register_gate_methods;
use super::rpc_requests::register_request_methods;
use super::time::classify_chat_error;
use super::types::ChatReportPhase;

const REPORT_AUTO_CLOSE_MS: u64 = 1400;

pub(crate) fn register_action_methods(app: &mut Builder) {
    app.method("ui.chat_delete_confirm", delete_confirm)
        .method("ui.chat_report_submit", report_submit);
    register_gate_methods(app);
    register_device_methods(app);
    register_request_methods(app);
}

async fn delete_confirm(app: App, arg: ChatDeleteConfirmArg) -> Result<bool, RpcError> {
    if is_star_chat(arg.conv) {
        return Ok(false);
    }
    let ctrl = app.state::<ChatUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.delete_busy {
            return Ok(false);
        }
        local.delete_busy = true;
        local.delete_error = None;
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    let res = app
        .dispatch_args(
            "chat.remove",
            ChatRemoveArg {
                conv: arg.conv,
                scope: arg.scope,
            },
        )
        .await;
    match res {
        Ok(_) => {
            let _ = app
                .dispatch_args("chat.dock_close_tab", ChatConvArg { conv: arg.conv })
                .await;
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                local.delete_conv = None;
                local.delete_busy = false;
                local.delete_error = None;
            }
            if app.drawing() {
                ctrl.sync_modals(&app);
            }
            Ok(true)
        }
        Err(err) => {
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                local.delete_busy = false;
                local.delete_error = Some(classify_chat_error(&err.message));
            }
            if app.drawing() {
                ctrl.sync_modals(&app);
            }
            Ok(false)
        }
    }
}

async fn report_submit(app: App, arg: ChatReportSubmitArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(target) = local.report_target.as_mut() else {
            return Ok(());
        };
        if target.phase == ChatReportPhase::Sending {
            return Ok(());
        }
        target.phase = ChatReportPhase::Sending;
        target.error = None;
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    let chat = app.state::<Chat>();
    let mut outcome = chat
        .runtime()
        .report(ReportInput {
            conversation_id: arg.conv,
            seq_from: arg.seq_from.max(1),
            seq_to: arg.seq_to.max(arg.seq_from.max(1)),
            reason: arg.reason,
            comment: arg
                .comment
                .map(|c| c.trim().to_owned())
                .filter(|c| !c.is_empty()),
        })
        .await;
    if outcome.is_ok()
        && arg.also_block
        && let Some(user_id) = arg.user_id.as_deref()
    {
        outcome = chat.runtime().block(user_id).await;
    }
    match outcome {
        Ok(()) => {
            let close_app = app.clone();
            let close_ctrl = ctrl.clone();
            let handle = app.runtime().spawn(async move {
                tokio::time::sleep(Duration::from_millis(REPORT_AUTO_CLOSE_MS)).await;
                {
                    let mut local = close_ctrl
                        .local
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner);
                    local.report_target = None;
                    local.report_close = None;
                }
                if close_app.drawing() {
                    close_ctrl.sync_modals(&close_app);
                }
            });
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                if let Some(prev) = local.report_close.replace(handle.abort_handle()) {
                    prev.abort();
                }
                if let Some(target) = local.report_target.as_mut() {
                    target.phase = ChatReportPhase::Sent;
                    target.error = None;
                }
            }
            if app.drawing() {
                ctrl.sync_modals(&app);
            }
        }
        Err(err) => {
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                if let Some(target) = local.report_target.as_mut() {
                    target.phase = ChatReportPhase::Idle;
                    target.error = Some(classify_chat_error(&err.to_string()));
                }
            }
            if app.drawing() {
                ctrl.sync_modals(&app);
            }
        }
    }
    Ok(())
}
