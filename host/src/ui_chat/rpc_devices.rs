use std::sync::PoisonError;
use std::time::Duration;

use sc_app::{App, Builder};
use sc_chat::DeviceId;
use sc_chat_app::{ChatAlertArg, ChatDeviceArg, ChatDevices, DEVICES_KEY};
use sc_rpc::RpcError;
use serde_json::Value;

use super::ChatUiController;
use super::args::{ChatAlertActArg, ChatDeviceActArg, ChatMountArg};
use super::build::read_slice;
use super::time::classify_device_error;
use super::types::{
    ChatAlertActionKind, ChatAlertOutcome, ChatDeviceActionKind, ChatDeviceErrorCode,
};

const ALERT_AUTO_CLOSE_MS: u64 = 1600;

pub(crate) fn register_device_methods(app: &mut Builder) {
    app.method("ui.chat_devices_mount", devices_mount)
        .method("ui.chat_devices_refresh", devices_refresh)
        .method("ui.chat_device_act", device_act)
        .method("ui.chat_alert_act", alert_act);
}

async fn devices_mount(app: App, arg: ChatMountArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.devices_mounted = arg.active;
    }
    ctrl.wake_clock();
    if arg.active && app.drawing() {
        ctrl.sync_devices(&app);
    }
    Ok(())
}

async fn devices_refresh(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.devices_load_failed = false;
    }
    if app.drawing() {
        ctrl.sync_devices(&app);
    }
    let failed = app
        .dispatch("chat.devices_refresh", Value::Null)
        .await
        .is_err();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.devices_load_failed = failed;
    }
    if app.drawing() {
        ctrl.sync_devices(&app);
    }
    Ok(())
}

async fn device_act(app: App, arg: ChatDeviceActArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.devices_busy_id.is_some() {
            return Ok(());
        }
        local.devices_busy_id = Some(arg.id.clone());
        local.devices_busy_kind = Some(arg.kind);
        local.devices_error = None;
    }
    if app.drawing() {
        ctrl.sync_devices(&app);
    }
    let res = if arg.is_current && arg.kind == ChatDeviceActionKind::Remove {
        app.dispatch("chat.logout", Value::Null).await
    } else {
        let method = match arg.kind {
            ChatDeviceActionKind::Confirm => "chat.device_confirm",
            ChatDeviceActionKind::NotMe => "chat.device_not_me",
            ChatDeviceActionKind::Remove => "chat.device_remove",
        };
        match arg.id.parse::<DeviceId>() {
            Ok(id) => app.dispatch_args(method, ChatDeviceArg { id }).await,
            Err(err) => Err(RpcError::new(RpcError::BAD_ARGS, err.to_string())),
        }
    };
    if res.is_ok()
        && let Ok(id) = arg.id.parse::<DeviceId>()
    {
        let _ = app
            .dispatch_args("chat.device_alerts_seen", ChatAlertArg { id, later: false })
            .await;
    }
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.devices_busy_id = None;
        local.devices_busy_kind = None;
        local.devices_error = res.err().map(|e| classify_device_error(&e.message));
    }
    if app.drawing() {
        ctrl.sync_devices(&app);
    }
    Ok(())
}

fn schedule_alert_close(app: &App, ctrl: &ChatUiController, id: String) {
    let close_app = app.clone();
    let close_ctrl = ctrl.clone();
    let id_for_task = id.clone();
    let handle = app.runtime().spawn(async move {
        tokio::time::sleep(Duration::from_millis(ALERT_AUTO_CLOSE_MS)).await;
        let still_same = {
            let mut local = close_ctrl
                .local
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let same = local.alert.device_id.as_deref() == Some(id_for_task.as_str());
            if same {
                local.alert.auto_close = None;
                local.alert.clear();
            }
            same
        };
        if still_same {
            if let Ok(id) = id_for_task.parse::<DeviceId>() {
                let _ = close_app
                    .dispatch_args("chat.device_alerts_seen", ChatAlertArg { id, later: false })
                    .await;
            }
            if close_app.drawing() {
                close_ctrl.sync_devices(&close_app);
            }
        }
    });
    let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(prev) = local.alert.auto_close.replace(handle.abort_handle()) {
        prev.abort();
    }
}

async fn alert_act(app: App, arg: ChatAlertActArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>().clone();
    let snap = read_slice::<ChatDevices>(app.store(), DEVICES_KEY)
        .and_then(|d| d.list.into_iter().find(|dev| dev.id.to_string() == arg.id));
    match arg.kind {
        ChatAlertActionKind::DismissLater | ChatAlertActionKind::DismissDone => {
            let later = arg.kind == ChatAlertActionKind::DismissLater;
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                local.alert.clear();
            }
            if let Ok(id) = arg.id.parse::<DeviceId>() {
                let _ = app
                    .dispatch_args("chat.device_alerts_seen", ChatAlertArg { id, later })
                    .await;
            }
            if app.drawing() {
                ctrl.sync_devices(&app);
            }
            return Ok(());
        }
        ChatAlertActionKind::Confirm => {
            if !snap.as_ref().is_some_and(|dev| dev.actions.confirm) {
                {
                    let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                    local.alert.device_id = Some(arg.id.clone());
                    local.alert.device = snap;
                    local.alert.busy = None;
                    local.alert.outcome = Some(ChatAlertOutcome::Acknowledged);
                    local.alert.error = None;
                }
                schedule_alert_close(&app, &ctrl, arg.id);
                if app.drawing() {
                    ctrl.sync_devices(&app);
                }
                return Ok(());
            }
        }
        ChatAlertActionKind::NotMe => {}
    }

    let action = if arg.kind == ChatAlertActionKind::Confirm {
        ChatDeviceActionKind::Confirm
    } else {
        ChatDeviceActionKind::NotMe
    };
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.alert.busy.is_some() {
            return Ok(());
        }
        local.alert.device_id = Some(arg.id.clone());
        local.alert.device = snap;
        local.alert.busy = Some(action);
        local.alert.error = None;
    }
    if app.drawing() {
        ctrl.sync_devices(&app);
    }
    let method = if action == ChatDeviceActionKind::Confirm {
        "chat.device_confirm"
    } else {
        "chat.device_not_me"
    };
    let res = match arg.id.parse::<DeviceId>() {
        Ok(id) => app.dispatch_args(method, ChatDeviceArg { id }).await,
        Err(err) => Err(RpcError::new(RpcError::BAD_ARGS, err.to_string())),
    };
    match res {
        Ok(_) => {
            let outcome = if action == ChatDeviceActionKind::Confirm {
                ChatAlertOutcome::Confirmed
            } else {
                ChatAlertOutcome::Revoked
            };
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                local.alert.busy = None;
                local.alert.outcome = Some(outcome);
                local.alert.error = None;
            }
            if outcome == ChatAlertOutcome::Confirmed {
                schedule_alert_close(&app, &ctrl, arg.id);
            }
        }
        Err(err) => {
            let code = classify_device_error(&err.message);
            if code == ChatDeviceErrorCode::NotFound {
                {
                    let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                    local.alert.clear();
                }
                if let Ok(id) = arg.id.parse::<DeviceId>() {
                    let _ = app
                        .dispatch_args("chat.device_alerts_seen", ChatAlertArg { id, later: false })
                        .await;
                }
            } else {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                local.alert.busy = None;
                local.alert.error = Some(code);
            }
        }
    }
    if app.drawing() {
        ctrl.sync_devices(&app);
    }
    Ok(())
}
