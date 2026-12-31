use std::collections::HashSet;
use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_auth::Auth;
use sc_chat::Millis;
use sc_library::{Library, ListKey};
use sc_rooms::RoomCoverArgs;
use sc_rpc::RpcError;

use crate::ui_chat::build_devices::now_ms;

use super::ChatRoomUiController;
use super::args::RoomCoverApplyArgs;
use super::rpc_suggest;
use super::types::RoomCoverSaving;

const COVER_LIMIT_WAIT_MS: Millis = 5_000;

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_room_cover_open", cover_open);
    app.method("ui.chat_room_cover_close", cover_close);
    app.method("ui.chat_room_cover_retry", cover_retry);
    app.method("ui.chat_room_cover_apply", cover_apply);
    rpc_suggest::register_methods(app);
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
