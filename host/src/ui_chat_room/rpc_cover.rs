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
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.cover_open = true;
        local.cover_error = None;
        let library = app.state::<Library>();
        let open: Vec<ListKey> = keys.difference(&local.cover_keys).cloned().collect();
        for key in &open {
            library.open(key.clone());
        }
        local.cover_keys.extend(open);
    }
    ctrl.sync_cover(&app);
    Ok(())
}

async fn cover_close(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatRoomUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.close_cover(app.state::<Library>());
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
    let epoch = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if !local.cover_open
            || local.cover_saving.is_some()
            || local.cover_wait_until.is_some_and(|until| until > now_ms())
        {
            return Ok(());
        }
        local.cover_saving = Some(kind);
        local.cover_error = None;
        local.cover_epoch
    };
    ctrl.sync_cover(&app);
    let res = app
        .dispatch_args("rooms.set_cover", RoomCoverArgs { cover: args.cover })
        .await;
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.cover_epoch != epoch {
            return Ok(());
        }
        local.cover_saving = None;
        match res {
            Ok(_) => {
                local.cover_wait_until = None;
                local.close_cover(app.state::<Library>());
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
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.suggest_open = false;
        local.suggest_query.clear();
        if let Some(key) = local.suggest_list.take() {
            app.state::<Library>().close(&key);
        }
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
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if !local.suggest_open {
            return Ok(());
        }
        local.suggest_query = args.query;
        if local.suggest_list != next_key {
            let library = app.state::<Library>();
            if let Some(old) = local.suggest_list.take() {
                library.close(&old);
            }
            local.suggest_list = next_key.clone();
            if let Some(open) = next_key {
                library.open(open);
            }
        }
    }
    ctrl.sync_suggest(&app);
    Ok(())
}

async fn suggest_pick(app: App, args: RoomSuggestUrnArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatRoomUiController>().clone();
    let (track, room_code) = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if !local.suggest_open {
            return Ok(());
        }
        let Some(track) = local.suggest_cache.remove(&args.urn) else {
            return Ok(());
        };
        local.suggest_open = false;
        local.suggest_query.clear();
        if let Some(key) = local.suggest_list.take() {
            app.state::<Library>().close(&key);
        }
        (track, local.last_room_code.clone())
    };
    ctrl.sync_suggest(&app);
    let res = app
        .dispatch_args("rooms.suggest", RoomSuggestArgs { track })
        .await;
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.last_room_code != room_code {
            return Ok(());
        }
        if res.is_ok() {
            local.suggest_wait_until = Some(now_ms() + SUGGEST_COOLDOWN_MS);
        }
    }
    if res.is_err() {
        push_toast(&app, ToastTone::Bad, "chat.room.errors.generic", None);
    }
    ctrl.sync_suggest(&app);
    ctrl.wake_clock();
    Ok(())
}

async fn suggest_queue(app: App, args: RoomSuggestUrnArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatRoomUiController>().clone();
    let room_code = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if !local.queuing_urns.insert(args.urn.clone()) {
            return Ok(());
        }
        local.last_room_code.clone()
    };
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
        if local.last_room_code != room_code {
            return Ok(());
        }
        local.queuing_urns.remove(&args.urn);
    }
    if res.is_err() {
        push_toast(&app, ToastTone::Bad, "chat.room.errors.generic", None);
    }
    ctrl.sync_suggest(&app);
    Ok(())
}
