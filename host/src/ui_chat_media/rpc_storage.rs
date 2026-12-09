use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat::Millis;
use sc_chat_app::{ChatStorage, ChatStorageArg, STORAGE_KEY};
use sc_rpc::RpcError;
use serde_json::Value;

use crate::ui_chat::build::read_slice;
use crate::ui_chat::build_devices::now_ms;
use crate::ui_shell::{ToastTone, push_toast};

use super::ChatMediaUiController;
use super::args::{ChatStorageOrderArg, ChatStorageOriginArg};
use super::types_storage::{is_rate_limit, storage_error_code};

const RATE_LIMIT_COOLDOWN_MS: Millis = 10_000;

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_storage_mount", storage_mount)
        .method("ui.chat_storage_unmount", storage_unmount)
        .method("ui.chat_storage_order", storage_order)
        .method("ui.chat_storage_origin", storage_origin)
        .method("ui.chat_storage_more", storage_more)
        .method("ui.chat_storage_reload", storage_reload)
        .method("ui.chat_storage_meter_refresh", meter_refresh)
        .method("ui.chat_storage_cache_clear", cache_clear)
        .method("ui.chat_storage_cache_refresh", cache_refresh)
        .method("ui.chat_storage_usage_toggle", usage_toggle);
}

fn note_storage_cooldowns(ctrl: &ChatMediaUiController, app: &App) {
    let Some(storage) = read_slice::<ChatStorage>(app.store(), STORAGE_KEY) else {
        return;
    };
    let now = now_ms();
    let usage_rl = is_rate_limit(storage.usage_error.as_ref().map(storage_error_code));
    let items_rl = is_rate_limit(storage.items_error.as_ref().map(storage_error_code));
    let mut wake = false;
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if usage_rl {
            local.usage_cooldown_until = Some(now + RATE_LIMIT_COOLDOWN_MS);
            wake = true;
        }
        if items_rl {
            local.items_cooldown_until = Some(now + RATE_LIMIT_COOLDOWN_MS);
            wake = true;
        }
    }
    if wake {
        ctrl.wake_clock();
    }
}

async fn storage_mount(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>().clone();
    let gate = ctrl.storage_gate.clone();
    let _turn = gate.lock().await;
    let (order, conv) = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.storage_mounted = true;
        (local.storage_order, local.storage_origin)
    };
    let _ = app.dispatch("chat.storage_usage", Value::Null).await;
    let _ = app
        .dispatch_args("chat.storage_open", ChatStorageArg { order, conv })
        .await;
    let _ = app.dispatch("chat.cache_size", Value::Null).await;
    note_storage_cooldowns(&ctrl, &app);
    if app.drawing() {
        ctrl.sync_storage_meter(&app);
        ctrl.sync_storage_items(&app);
        ctrl.sync_storage_summary(&app);
    }
    Ok(())
}

async fn storage_unmount(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>();
    let gate = ctrl.storage_gate.clone();
    let _turn = gate.lock().await;
    let cleared = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.storage_mounted = false;
        local.usage_expanded = false;
        local.anchor = None;
        local.delete_confirm = None;
        local.delete_all = None;
        std::mem::take(&mut local.picked)
    };
    ctrl.clear_pick_keys(&cleared);
    let _ = app.dispatch("chat.storage_close", Value::Null).await;
    if app.drawing() {
        ctrl.sync_overlays(&app);
        ctrl.sync_storage_summary(&app);
    }
    Ok(())
}

async fn storage_order(app: App, arg: ChatStorageOrderArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>().clone();
    let (conv, cleared) = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.storage_order = arg.order;
        local.anchor = None;
        (local.storage_origin, std::mem::take(&mut local.picked))
    };
    ctrl.clear_pick_keys(&cleared);
    let _ = app
        .dispatch_args(
            "chat.storage_open",
            ChatStorageArg {
                order: arg.order,
                conv,
            },
        )
        .await;
    note_storage_cooldowns(&ctrl, &app);
    if app.drawing() {
        ctrl.sync_storage_items(&app);
        ctrl.sync_storage_summary(&app);
    }
    Ok(())
}

async fn storage_origin(app: App, arg: ChatStorageOriginArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>().clone();
    let (order, cleared) = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.storage_origin = arg.conv;
        local.anchor = None;
        (local.storage_order, std::mem::take(&mut local.picked))
    };
    ctrl.clear_pick_keys(&cleared);
    let _ = app
        .dispatch_args(
            "chat.storage_open",
            ChatStorageArg {
                order,
                conv: arg.conv,
            },
        )
        .await;
    note_storage_cooldowns(&ctrl, &app);
    if app.drawing() {
        ctrl.sync_storage_items(&app);
        ctrl.sync_storage_summary(&app);
    }
    Ok(())
}

async fn storage_more(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>().clone();
    let blocked = {
        let local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local
            .items_cooldown_until
            .is_some_and(|until| until > now_ms())
    };
    if blocked {
        return Ok(());
    }
    let _ = app.dispatch("chat.storage_more", Value::Null).await;
    note_storage_cooldowns(&ctrl, &app);
    if app.drawing() {
        ctrl.sync_storage_items(&app);
        ctrl.sync_storage_summary(&app);
    }
    Ok(())
}

async fn storage_reload(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>().clone();
    let now = now_ms();
    let (run_usage, run_items, order, conv) = {
        let local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        (
            local.usage_cooldown_until.is_none_or(|until| until <= now),
            local.items_cooldown_until.is_none_or(|until| until <= now),
            local.storage_order,
            local.storage_origin,
        )
    };
    if run_usage {
        let _ = app.dispatch("chat.storage_usage", Value::Null).await;
    }
    if run_items {
        let _ = app
            .dispatch_args("chat.storage_open", ChatStorageArg { order, conv })
            .await;
    }
    note_storage_cooldowns(&ctrl, &app);
    if app.drawing() {
        ctrl.sync_storage_meter(&app);
        ctrl.sync_storage_items(&app);
        ctrl.sync_storage_summary(&app);
    }
    Ok(())
}

async fn meter_refresh(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>().clone();
    let _ = app.dispatch("chat.storage_usage", Value::Null).await;
    if app.drawing() {
        ctrl.sync_storage_meter(&app);
    }
    Ok(())
}

async fn cache_clear(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>().clone();
    if app.dispatch("chat.cache_clear", Value::Null).await.is_err() {
        push_toast(&app, ToastTone::Bad, "cache.clear_failed", None);
    }
    if app.drawing() {
        ctrl.sync_storage_summary(&app);
    }
    Ok(())
}

async fn cache_refresh(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>().clone();
    let _ = app.dispatch("chat.cache_size", Value::Null).await;
    if app.drawing() {
        ctrl.sync_storage_summary(&app);
    }
    Ok(())
}

async fn usage_toggle(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.usage_expanded = !local.usage_expanded;
    }
    if app.drawing() {
        ctrl.sync_storage_summary(&app);
    }
    Ok(())
}
