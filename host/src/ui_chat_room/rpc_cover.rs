use std::collections::HashSet;
use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_auth::Auth;
use sc_chat::Millis;
use sc_library::{Library, ListKey, SearchMode};
use sc_rooms::{RoomCoverArgs, RoomQueueArgs, RoomSuggestArgs};
use sc_rpc::RpcError;

use crate::ui_chat::build_devices::now_ms;
use crate::ui_shell::{ToastTone, push_toast};

use super::ChatRoomUiController;
use super::args::{RoomCoverApplyArgs, RoomSuggestQueryArgs, RoomSuggestUrnArgs};
use super::types::RoomCoverSaving;

const COVER_LIMIT_WAIT_MS: Millis = 5_000;
const SUGGEST_COOLDOWN_MS: Millis = 10_000;
const SUGGEST_MIN_QUERY: usize = 2;

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_room_cover_open", cover_open);
    app.method("ui.chat_room_cover_close", cover_close);
    app.method("ui.chat_room_cover_retry", cover_retry);
    app.method("ui.chat_room_cover_apply", cover_apply);
    app.method("ui.chat_room_suggest_open", suggest_open);
    app.method("ui.chat_room_suggest_close", suggest_close);
    app.method("ui.chat_room_suggest_query", suggest_query);
    app.method("ui.chat_room_suggest_pick", suggest_pick);
    app.method("ui.chat_room_suggest_queue", suggest_queue);
}

async fn cover_open(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatRoomUiController>().clone();
    let mut keys = HashSet::new();
    keys.insert(ListKey::MyPlaylists);
    if let Some(user) = app.state::<Auth>().session().user {
        keys.insert(ListKey::UserTracks { urn: user.user.urn });
    }
    let to_open: Vec<ListKey> = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.cover_open = true;
        local.cover_error = None;
        let open: Vec<ListKey> = keys.difference(&local.cover_keys).cloned().collect();
        local.cover_keys.extend(open.iter().cloned());
        open
    };
    let library = app.state::<Library>();
    for key in to_open {
        library.open(key);
    }
    ctrl.sync_cover(&app);
    Ok(())
}

async fn cover_close(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatRoomUiController>().clone();
    let to_close: Vec<ListKey> = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.cover_open = false;
        local.cover_error = None;
        local.cover_wait_until = None;
        local.cover_keys.drain().collect()
    };
    let library = app.state::<Library>();
    for key in to_close {
        library.close(&key);
    }
    ctrl.sync_cover(&app);
    Ok(())
}

async fn cover_retry(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatRoomUiController>().clone();
    let keys: Vec<ListKey> = ctrl
        .local
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .cover_keys
        .iter()
        .cloned()
        .collect();
    let library = app.state::<Library>();
    for key in keys {
        library.refresh(&key);
    }
    ctrl.sync_cover(&app);
    Ok(())
}

async fn cover_apply(app: App, args: RoomCoverApplyArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatRoomUiController>().clone();
    let kind = if args.cover.is_some() {
        RoomCoverSaving::Set
    } else {
        RoomCoverSaving::Reset
    };
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.cover_saving = Some(kind);
        local.cover_error = None;
    }
    ctrl.sync_cover(&app);
    let res = app
        .dispatch_args("rooms.set_cover", RoomCoverArgs { cover: args.cover })
        .await;
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.cover_saving = None;
        match res {
            Ok(_) => {
                local.cover_error = None;
                local.cover_wait_until = None;
                local.cover_open = false;
            }
            Err(err) => {
                local.cover_error_attempt = local.cover_error_attempt.saturating_add(1);
                if err.code == "request_limit" {
                    local.cover_wait_until = Some(now_ms() + COVER_LIMIT_WAIT_MS);
                }
                local.cover_error = Some(err.code);
            }
        }
    }
    ctrl.sync_cover(&app);
    ctrl.sync_sleeve(&app);
    ctrl.wake_clock();
    Ok(())
}

async fn suggest_open(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatRoomUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.suggest_open = true;
    }
    ctrl.sync_suggest(&app);
    Ok(())
}

async fn suggest_close(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatRoomUiController>().clone();
    let old = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.suggest_open = false;
        local.suggest_query.clear();
        local.suggest_list.take()
    };
    if let Some(key) = old {
        app.state::<Library>().close(&key);
    }
    ctrl.sync_suggest(&app);
    Ok(())
}

async fn suggest_query(app: App, args: RoomSuggestQueryArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatRoomUiController>().clone();
    let trimmed = args.query.trim().to_owned();
    let next_key =
        (trimmed.chars().count() >= SUGGEST_MIN_QUERY).then_some(ListKey::SearchTracks {
            mode: SearchMode::Catalog,
            q: trimmed,
            user: None,
        });
    let (to_close, to_open) = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.suggest_query = args.query;
        if local.suggest_list == next_key {
            (None, None)
        } else {
            let old = local.suggest_list.take();
            local.suggest_list = next_key.clone();
            (old, next_key)
        }
    };
    let library = app.state::<Library>();
    if let Some(old) = to_close {
        library.close(&old);
    }
    if let Some(open) = to_open {
        library.open(open);
    }
    ctrl.sync_suggest(&app);
    Ok(())
}

async fn suggest_pick(app: App, args: RoomSuggestUrnArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatRoomUiController>().clone();
    let (track, old_key) = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.suggest_open = false;
        local.suggest_query.clear();
        (
            local.suggest_cache.get(&args.urn).cloned(),
            local.suggest_list.take(),
        )
    };
    if let Some(key) = old_key {
        app.state::<Library>().close(&key);
    }
    let Some(track) = track else {
        ctrl.sync_suggest(&app);
        return Ok(());
    };
    let res = app
        .dispatch_args("rooms.suggest", RoomSuggestArgs { track })
        .await;
    match res {
        Ok(_) => {
            let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
            local.suggest_wait_until = Some(now_ms() + SUGGEST_COOLDOWN_MS);
        }
        Err(_) => {
            push_toast(&app, ToastTone::Bad, "chat.room.errors.generic", None);
        }
    }
    ctrl.sync_suggest(&app);
    ctrl.wake_clock();
    Ok(())
}

async fn suggest_queue(app: App, args: RoomSuggestUrnArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatRoomUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.queuing_urns.insert(args.urn.clone());
    }
    ctrl.sync_suggest(&app);
    let res = app
        .dispatch_args(
            "rooms.queue_suggestion",
            RoomQueueArgs {
                urn: args.urn.clone(),
            },
        )
        .await;
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.queuing_urns.remove(&args.urn);
    }
    if res.is_err() {
        push_toast(&app, ToastTone::Bad, "chat.room.errors.generic", None);
    }
    ctrl.sync_suggest(&app);
    Ok(())
}
