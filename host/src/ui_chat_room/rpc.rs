use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat::Millis;
use sc_rooms::rules::clean_title;
use sc_rooms::{
    RoomBoolArgs, RoomImagesArgs, RoomMemberArgs, RoomModeratorArgs, RoomMuteArgs,
    RoomSlowModeArgs, RoomTitleArgs, RoomVisibilityArgs,
};
use sc_rpc::RpcError;

use crate::ui_chat::build_devices::now_ms;
use crate::ui_shell::{ToastTone, push_toast};

use super::ChatRoomUiController;
use super::args::{
    RoomImagesPolicyArgs, RoomMemberIdArgs, RoomMemberModArgs, RoomMemberMuteArgs, RoomPublicArgs,
    RoomRenameArgs, RoomRuleBoolArgs, RoomSlowArgs,
};
use super::state::PendingValue;

const PENDING_MS: Millis = 5_000;

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_room_rename", rename);
    app.method("ui.chat_room_set_public", set_public);
    app.method("ui.chat_room_set_chat", set_chat);
    app.method("ui.chat_room_set_links", set_links);
    app.method("ui.chat_room_set_slow", set_slow);
    app.method("ui.chat_room_set_images", set_images);
    app.method("ui.chat_room_member_mute", member_mute);
    app.method("ui.chat_room_member_mod", member_mod);
    app.method("ui.chat_room_member_kick", member_kick);
    app.method("ui.chat_room_member_ban", member_ban);
    super::rpc_cover::register_methods(app);
}

fn toast_room_err(app: &App, err: &RpcError) {
    let key = match err.code.as_str() {
        "banned" => "chat.room.errors.banned",
        "muted" => "chat.room.errors.muted",
        "slow_mode" => "chat.room.errors.slow_mode",
        "unavailable" => "chat.room.errors.unavailable",
        "not_member" => "chat.room.errors.not_member",
        "not_found" => "chat.room.errors.not_found",
        "busy" => "chat.room.errors.busy",
        "offline" => "chat.room.errors.offline",
        "disabled" => "chat.room.errors.disabled",
        "invalid" => "chat.room.errors.invalid",
        "room_star_required" | "star_required" => "chat.room.errors.room_star_required",
        "request_limit" => "chat.room.errors.request_limit",
        _ => "chat.room.errors.generic",
    };
    push_toast(app, ToastTone::Bad, key, None);
}

async fn rename(app: App, args: RoomRenameArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatRoomUiController>().clone();
    let cleaned = clean_title(&args.title);
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.pending_title = Some(PendingValue {
            value: cleaned.clone(),
            until: now_ms() + PENDING_MS,
        });
    }
    ctrl.sync_header(&app);
    ctrl.wake_clock();
    if let Err(err) = app
        .dispatch_args("rooms.rename", RoomTitleArgs { title: cleaned })
        .await
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.pending_title = None;
        drop(local);
        toast_room_err(&app, &err);
        ctrl.sync_header(&app);
    }
    Ok(())
}

async fn set_public(app: App, args: RoomPublicArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatRoomUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.public_busy = true;
    }
    ctrl.sync_header(&app);
    let res = app
        .dispatch_args(
            "rooms.set_public",
            RoomVisibilityArgs {
                public: args.public,
            },
        )
        .await;
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.public_busy = false;
    }
    if let Err(err) = res {
        toast_room_err(&app, &err);
    }
    ctrl.sync_header(&app);
    ctrl.sync_rules(&app);
    Ok(())
}

async fn set_chat(app: App, args: RoomRuleBoolArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatRoomUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.pending_chat = Some(PendingValue {
            value: args.on,
            until: now_ms() + PENDING_MS,
        });
    }
    ctrl.sync_rules(&app);
    ctrl.wake_clock();
    if let Err(err) = app
        .dispatch_args("rooms.set_chat_enabled", RoomBoolArgs { on: args.on })
        .await
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.pending_chat = None;
        drop(local);
        toast_room_err(&app, &err);
        ctrl.sync_rules(&app);
    }
    Ok(())
}

async fn set_links(app: App, args: RoomRuleBoolArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatRoomUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.pending_links = Some(PendingValue {
            value: args.on,
            until: now_ms() + PENDING_MS,
        });
    }
    ctrl.sync_rules(&app);
    ctrl.wake_clock();
    if let Err(err) = app
        .dispatch_args("rooms.set_links", RoomBoolArgs { on: args.on })
        .await
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.pending_links = None;
        drop(local);
        toast_room_err(&app, &err);
        ctrl.sync_rules(&app);
    }
    Ok(())
}

async fn set_slow(app: App, args: RoomSlowArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatRoomUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.pending_slow = Some(PendingValue {
            value: args.seconds,
            until: now_ms() + PENDING_MS,
        });
    }
    ctrl.sync_rules(&app);
    ctrl.wake_clock();
    if let Err(err) = app
        .dispatch_args(
            "rooms.set_slow_mode",
            RoomSlowModeArgs {
                seconds: args.seconds,
            },
        )
        .await
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.pending_slow = None;
        drop(local);
        toast_room_err(&app, &err);
        ctrl.sync_rules(&app);
    }
    Ok(())
}

async fn set_images(app: App, args: RoomImagesPolicyArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatRoomUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.pending_images = Some(PendingValue {
            value: args.policy,
            until: now_ms() + PENDING_MS,
        });
        local.images_busy = true;
    }
    ctrl.sync_rules(&app);
    ctrl.wake_clock();
    let res = app
        .dispatch_args(
            "rooms.set_images",
            RoomImagesArgs {
                policy: args.policy,
            },
        )
        .await;
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.images_busy = false;
        if res.is_err() {
            local.pending_images = None;
        }
    }
    if let Err(err) = res {
        toast_room_err(&app, &err);
    }
    ctrl.sync_rules(&app);
    Ok(())
}

async fn member_mute(app: App, args: RoomMemberMuteArgs) -> Result<(), RpcError> {
    if let Err(err) = app
        .dispatch_args(
            "rooms.mute",
            RoomMuteArgs {
                user_id: args.user_id,
                seconds: args.seconds,
            },
        )
        .await
    {
        toast_room_err(&app, &err);
    }
    Ok(())
}

async fn member_mod(app: App, args: RoomMemberModArgs) -> Result<(), RpcError> {
    if let Err(err) = app
        .dispatch_args(
            "rooms.set_moderator",
            RoomModeratorArgs {
                user_id: args.user_id,
                on: args.on,
            },
        )
        .await
    {
        toast_room_err(&app, &err);
    }
    Ok(())
}

async fn member_kick(app: App, args: RoomMemberIdArgs) -> Result<(), RpcError> {
    if let Err(err) = app
        .dispatch_args(
            "rooms.kick",
            RoomMemberArgs {
                user_id: args.user_id,
            },
        )
        .await
    {
        toast_room_err(&app, &err);
    }
    Ok(())
}

async fn member_ban(app: App, args: RoomMemberIdArgs) -> Result<(), RpcError> {
    if let Err(err) = app
        .dispatch_args(
            "rooms.ban",
            RoomMemberArgs {
                user_id: args.user_id,
            },
        )
        .await
    {
        toast_room_err(&app, &err);
    }
    Ok(())
}
