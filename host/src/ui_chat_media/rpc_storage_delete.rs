use std::collections::BTreeSet;
use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat::{ConvId, Millis};
use sc_chat_app::{Chat, ChatStorage, ChatStoredState, STORAGE_KEY};
use sc_rpc::RpcError;
use uuid::Uuid;

use crate::ui_chat::build::read_slice;
use crate::ui_chat::build_devices::now_ms;

use super::ChatMediaUiController;
use super::args::ChatUploadIdsArg;
use super::state::DeleteConfirmLocal;
use super::types::ChatStorageThumbView;
use super::types_storage::{is_rate_limit, storage_error_code};

pub(crate) const RATE_LIMIT_COOLDOWN_MS: Millis = 10_000;

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_storage_delete_open", delete_open)
        .method("ui.chat_storage_delete_close", delete_close)
        .method("ui.chat_storage_delete_confirm", delete_confirm);
}

async fn delete_open(app: App, arg: ChatUploadIdsArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>();
    let storage = read_slice::<ChatStorage>(app.store(), STORAGE_KEY).unwrap_or_default();
    let wanted: BTreeSet<Uuid> = if arg.ids.is_empty() {
        ctrl.local
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .picked
            .clone()
    } else {
        arg.ids.into_iter().collect()
    };
    if wanted.is_empty() {
        return Ok(());
    }
    let matched: Vec<_> = storage
        .items
        .iter()
        .filter(|it| wanted.contains(&it.id))
        .collect();
    if matched.is_empty() {
        return Ok(());
    }
    let ids: Vec<Uuid> = matched.iter().map(|it| it.id).collect();
    let thumbs: Vec<ChatStorageThumbView> = matched
        .iter()
        .take(4)
        .map(|it| ChatStorageThumbView {
            id: it.id.to_string(),
            thumb: it.thumb.clone(),
            placeholder: it.placeholder.clone(),
            lost: it.state == ChatStoredState::Lost,
        })
        .collect();
    let bytes: u64 = matched.iter().map(|it| it.bytes).sum();
    let (chat_reach, chat_reach_plus) = if matched.len() == 1 {
        (matched[0].chats, false)
    } else {
        let mut distinct: BTreeSet<ConvId> = BTreeSet::new();
        let mut max_single = 0u32;
        let mut sum_chats = 0u32;
        for it in &matched {
            if it.chats > 0 {
                distinct.insert(it.conv);
            }
            max_single = max_single.max(it.chats);
            sum_chats = sum_chats.saturating_add(it.chats);
        }
        let reach = (distinct.len() as u32).max(max_single);
        let plus = matched.iter().any(|it| it.chats > 1) && reach < sum_chats;
        (reach, plus)
    };
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.delete_confirm = Some(DeleteConfirmLocal {
            ids,
            thumbs,
            bytes,
            chat_reach,
            chat_reach_plus,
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

async fn delete_close(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.delete_confirm.as_ref().is_some_and(|d| d.busy) {
            return Ok(());
        }
        local.delete_confirm = None;
    }
    if app.drawing() {
        ctrl.sync_overlays(&app);
    }
    Ok(())
}

async fn delete_confirm(app: App, _: ()) -> Result<bool, RpcError> {
    let ctrl = app.state::<ChatMediaUiController>().clone();
    let now = now_ms();
    let ids = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(confirm) = local.delete_confirm.as_mut() else {
            return Ok(false);
        };
        if confirm.busy || confirm.cooldown_until.is_some_and(|u| u > now) {
            return Ok(false);
        }
        confirm.busy = true;
        confirm.error = None;
        confirm.ids.clone()
    };
    if app.drawing() {
        ctrl.sync_overlays(&app);
    }
    let chat = app.state::<Chat>().clone();
    match chat.delete_stored(ids.clone()).await {
        Ok(()) => {
            let mut removed = Vec::new();
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                local.delete_confirm = None;
                for id in &ids {
                    if local.picked.remove(id) {
                        removed.push(*id);
                    }
                }
                if local.anchor.is_some_and(|a| ids.contains(&a)) {
                    local.anchor = None;
                }
            }
            ctrl.apply_pick_diff(&[], &removed);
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
                if let Some(confirm) = local.delete_confirm.as_mut() {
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
