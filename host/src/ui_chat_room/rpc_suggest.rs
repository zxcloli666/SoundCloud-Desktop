use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat::Millis;
use sc_library::{Library, ListKey, SearchMode};
use sc_rooms::{RoomQueueArgs, RoomSuggestArgs};
use sc_rpc::RpcError;

use crate::ui_chat::build_devices::now_ms;
use crate::ui_shell::{ToastTone, push_toast};

use super::ChatRoomUiController;
use super::args::{RoomSuggestQueryArgs, RoomSuggestUrnArgs};

const SUGGEST_COOLDOWN_MS: Millis = 10_000;
const SUGGEST_MIN_QUERY: usize = 2;

pub(super) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_room_suggest_open", suggest_open);
    app.method("ui.chat_room_suggest_close", suggest_close);
    app.method("ui.chat_room_suggest_query", suggest_query);
    app.method("ui.chat_room_suggest_pick", suggest_pick);
    app.method("ui.chat_room_suggest_queue", suggest_queue);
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
