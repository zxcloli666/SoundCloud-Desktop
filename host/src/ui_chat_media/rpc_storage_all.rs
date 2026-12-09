use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat_app::{CONFIG_KEY, Chat, ChatCaps, ChatStorage, STORAGE_KEY};
use sc_rpc::RpcError;
use serde_json::Value;

use crate::ui_chat::build::read_slice;
use crate::ui_chat::build_devices::now_ms;
use crate::ui_shell::{ToastTone, push_toast};

use super::ChatMediaUiController;
use super::rpc_storage_delete::RATE_LIMIT_COOLDOWN_MS;
use super::state::DeleteAllLocal;
use super::types_storage::{is_rate_limit, storage_error_code};

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_storage_delete_all_open", delete_all_open)
        .method("ui.chat_storage_delete_all_close", delete_all_close)
        .method("ui.chat_storage_delete_all_confirm", delete_all_confirm)
        .method("ui.chat_storage_undo_restore", undo_restore)
        .method("ui.chat_storage_undo_dismiss", undo_dismiss);
}

async fn delete_all_open(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>();
    let storage = read_slice::<ChatStorage>(app.store(), STORAGE_KEY).unwrap_or_default();
    let caps = read_slice::<Option<ChatCaps>>(app.store(), CONFIG_KEY).flatten();
    let restore_window_s = caps
        .map(|c| c.media.restore_window_s)
        .filter(|w| *w > 0)
        .unwrap_or(if storage.restore_window_s > 0 {
            storage.restore_window_s
        } else {
            15
        });
    let bytes = storage.used.saturating_sub(storage.reserved);
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.delete_all = Some(DeleteAllLocal {
            files: storage.files,
            bytes,
            restore_window_s,
            busy: false,
            error: None,
            cooldown_until: None,
        });
    }
    if app.drawing() {
        ctrl.sync_overlays(&app);
    }
    Ok(())
}

async fn delete_all_close(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.delete_all.as_ref().is_some_and(|d| d.busy) {
            return Ok(());
        }
        local.delete_all = None;
    }
    if app.drawing() {
        ctrl.sync_overlays(&app);
    }
    Ok(())
}

async fn delete_all_confirm(app: App, _: ()) -> Result<bool, RpcError> {
    let ctrl = app.state::<ChatMediaUiController>().clone();
    let now = now_ms();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(confirm) = local.delete_all.as_mut() else {
            return Ok(false);
        };
        if confirm.busy || confirm.cooldown_until.is_some_and(|u| u > now) {
            return Ok(false);
        }
        confirm.busy = true;
        confirm.error = None;
    }
    if app.drawing() {
        ctrl.sync_overlays(&app);
    }
    let chat = app.state::<Chat>().clone();
    match chat.delete_all_stored().await {
        Ok(()) => {
            let cleared = {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                local.delete_all = None;
                local.anchor = None;
                std::mem::take(&mut local.picked)
            };
            ctrl.clear_pick_keys(&cleared);
            if app.drawing() {
                ctrl.sync_overlays(&app);
                ctrl.sync_storage_meter(&app);
                ctrl.sync_storage_items(&app);
                ctrl.sync_storage_summary(&app);
            }
            ctrl.wake_clock();
            Ok(true)
        }
        Err(err) => {
            let code = storage_error_code(&err);
            let wake = is_rate_limit(Some(code));
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                if let Some(confirm) = local.delete_all.as_mut() {
                    confirm.busy = false;
                    confirm.error = Some(code);
                    if wake {
                        confirm.cooldown_until = Some(now_ms() + RATE_LIMIT_COOLDOWN_MS);
                    }
                }
            }
            if app.drawing() {
                ctrl.sync_overlays(&app);
            }
            if wake {
                ctrl.wake_clock();
            }
            Ok(false)
        }
    }
}

async fn undo_restore(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>().clone();
    if app
        .dispatch("chat.media_restore", Value::Null)
        .await
        .is_err()
    {
        push_toast(&app, ToastTone::Bad, "chat.error.generic", None);
    }
    if app.drawing() {
        ctrl.sync_storage_meter(&app);
        ctrl.sync_storage_items(&app);
        ctrl.sync_storage_summary(&app);
    }
    ctrl.wake_clock();
    Ok(())
}

async fn undo_dismiss(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>().clone();
    let _ = app
        .dispatch("chat.storage_dismiss_outcome", Value::Null)
        .await;
    if app.drawing() {
        ctrl.sync_storage_summary(&app);
    }
    Ok(())
}
