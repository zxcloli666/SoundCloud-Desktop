use std::collections::BTreeSet;
use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat_app::{ChatStorage, STORAGE_KEY};
use sc_rpc::RpcError;
use uuid::Uuid;

use crate::ui_chat::build::read_slice;

use super::ChatMediaUiController;
use super::args::{ChatStoragePickArg, ChatStoragePickBatchArg};

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_storage_pick", storage_pick)
        .method("ui.chat_storage_pick_batch", storage_pick_batch)
        .method("ui.chat_storage_pick_all", storage_pick_all)
        .method("ui.chat_storage_pick_clear", storage_pick_clear);
}

async fn storage_pick(app: App, arg: ChatStoragePickArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>();
    let items: Vec<Uuid> = read_slice::<ChatStorage>(app.store(), STORAGE_KEY)
        .map(|s| s.items.into_iter().map(|i| i.id).collect())
        .unwrap_or_default();
    let mut added = Vec::new();
    let mut removed = Vec::new();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if arg.shift
            && let Some(anchor) = local.anchor
            && let (Some(a), Some(b)) = (
                items.iter().position(|id| *id == anchor),
                items.iter().position(|id| *id == arg.id),
            )
        {
            let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
            for id in &items[lo..=hi] {
                if local.picked.insert(*id) {
                    added.push(*id);
                }
            }
            local.anchor = Some(arg.id);
        } else if local.picked.remove(&arg.id) {
            removed.push(arg.id);
            local.anchor = Some(arg.id);
        } else {
            local.picked.insert(arg.id);
            added.push(arg.id);
            local.anchor = Some(arg.id);
        }
    }
    ctrl.apply_pick_diff(&added, &removed);
    if app.drawing() {
        ctrl.sync_storage_summary(&app);
    }
    Ok(())
}

async fn storage_pick_batch(app: App, arg: ChatStoragePickBatchArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>();
    let mut added = Vec::new();
    let mut removed = Vec::new();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if arg.replace {
            let next: BTreeSet<Uuid> = arg.ids.iter().copied().collect();
            for id in &local.picked {
                if !next.contains(id) {
                    removed.push(*id);
                }
            }
            for id in &next {
                if !local.picked.contains(id) {
                    added.push(*id);
                }
            }
            local.picked = next;
        } else {
            for id in arg.ids {
                if local.picked.insert(id) {
                    added.push(id);
                }
            }
        }
        local.anchor = added.last().copied().or(local.anchor);
    }
    ctrl.apply_pick_diff(&added, &removed);
    if app.drawing() {
        ctrl.sync_storage_summary(&app);
    }
    Ok(())
}

async fn storage_pick_all(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>();
    let items: Vec<Uuid> = read_slice::<ChatStorage>(app.store(), STORAGE_KEY)
        .map(|s| s.items.into_iter().map(|i| i.id).collect())
        .unwrap_or_default();
    let mut added = Vec::new();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        for id in items {
            if local.picked.insert(id) {
                added.push(id);
            }
        }
    }
    ctrl.apply_pick_diff(&added, &[]);
    if app.drawing() {
        ctrl.sync_storage_summary(&app);
    }
    Ok(())
}

async fn storage_pick_clear(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>();
    let cleared = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.anchor = None;
        std::mem::take(&mut local.picked)
    };
    ctrl.clear_pick_keys(&cleared);
    if app.drawing() {
        ctrl.sync_storage_summary(&app);
    }
    Ok(())
}
