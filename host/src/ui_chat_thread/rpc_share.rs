use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_cache::Cache;
use sc_chat::embeds::validate;
use sc_chat::{ConvId, Embed};
use sc_chat_app::{ChatAttachEmbedArg, ChatConvArg, ChatShareEmbedArg, ChatShareResult};
use sc_player::Player;
use sc_rpc::RpcError;

use crate::ui_chat::time::classify_chat_error;
use crate::ui_selection::read_track_entity;
use crate::ui_shell::{ToastTone, push_toast};

use super::ChatThreadUiController;
use super::args::{
    ChatConvIdArg, ChatQueryArg, ChatShareOpenEmbedArg, ChatShareOpenUrnArg, ChatShareSendArg,
};
use super::embed_snapshot::{playlist_to_embed, track_to_embed, user_to_embed};
use super::rpc::push_chat_err;

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_share_open_embed", share_open_embed)
        .method("ui.chat_share_open_track", share_open_track)
        .method("ui.chat_share_open_playlist", share_open_playlist)
        .method("ui.chat_share_open_user", share_open_user)
        .method("ui.chat_share_close", share_close)
        .method("ui.chat_share_query", share_query)
        .method("ui.chat_share_toggle", share_toggle)
        .method("ui.chat_share_send", share_send)
        .method("ui.chat_compose_now_playing", compose_now_playing);
}

pub(crate) fn open_share_with(app: &App, embed: Embed) {
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.share.open = true;
        local.share.session = local.share.session.wrapping_add(1);
        local.share.embed = Some(embed);
        local.share.query.clear();
        local.share.selected.clear();
        local.share.busy = false;
        local.share.error = None;
    }
    if app.drawing() {
        ctrl.sync_share(app);
    }
}

async fn share_open_embed(app: App, arg: ChatShareOpenEmbedArg) -> Result<bool, RpcError> {
    let Ok(valid) = validate(&arg.embed) else {
        return Ok(false);
    };
    open_share_with(&app, valid);
    Ok(true)
}

async fn share_open_track(app: App, arg: ChatShareOpenUrnArg) -> Result<bool, RpcError> {
    let Some(track) = read_track_entity(app.store(), app.state::<Cache>(), &arg.urn) else {
        return Ok(false);
    };
    let Some(embed) = track_to_embed(&track, None) else {
        return Ok(false);
    };
    open_share_with(&app, embed);
    Ok(true)
}

async fn share_open_playlist(app: App, arg: ChatShareOpenUrnArg) -> Result<bool, RpcError> {
    let Some(embed) = playlist_to_embed(&app, &arg.urn) else {
        return Ok(false);
    };
    open_share_with(&app, embed);
    Ok(true)
}

async fn share_open_user(app: App, arg: ChatShareOpenUrnArg) -> Result<bool, RpcError> {
    let Some(embed) = user_to_embed(&app, &arg.urn) else {
        return Ok(false);
    };
    open_share_with(&app, embed);
    Ok(true)
}

async fn share_close(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.share.busy {
            return Ok(());
        }
        local.share.open = false;
        local.share.embed = None;
        local.share.selected.clear();
        local.share.error = None;
    }
    if app.drawing() {
        ctrl.sync_share(&app);
    }
    Ok(())
}

async fn share_query(app: App, arg: ChatQueryArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.share.query = arg.query;
    }
    if app.drawing() {
        ctrl.sync_share(&app);
    }
    Ok(())
}

async fn share_toggle(app: App, arg: ChatConvIdArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.share.busy {
            return Ok(());
        }
        if let Some(pos) = local.share.selected.iter().position(|id| id == &arg.conv) {
            local.share.selected.remove(pos);
        } else {
            local.share.selected.push(arg.conv);
        }
        local.share.error = None;
    }
    if app.drawing() {
        ctrl.sync_share(&app);
    }
    Ok(())
}

async fn share_send(app: App, arg: ChatShareSendArg) -> Result<bool, RpcError> {
    let ctrl = app.state::<ChatThreadUiController>().clone();
    let (embed, convs) = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(embed) = local.share.embed.clone() else {
            return Ok(false);
        };
        if local.share.busy || local.share.selected.is_empty() {
            return Ok(false);
        }
        let convs: Vec<ConvId> = local
            .share
            .selected
            .iter()
            .filter_map(|s| s.parse().ok())
            .collect();
        if convs.is_empty() {
            return Ok(false);
        }
        local.share.busy = true;
        local.share.error = None;
        (embed, convs)
    };
    if app.drawing() {
        ctrl.sync_share(&app);
    }
    let comment = arg
        .comment
        .map(|c| c.trim().to_owned())
        .filter(|c| !c.is_empty());
    let res = app
        .dispatch_args(
            "chat.share_embed",
            ChatShareEmbedArg {
                convs,
                embed,
                comment,
            },
        )
        .await;
    match res {
        Ok(val) => {
            let outcome = serde_json::from_value::<ChatShareResult>(val).unwrap_or_default();
            if !outcome.sent.is_empty() {
                push_toast(
                    &app,
                    ToastTone::Ok,
                    "chat.share.sent",
                    Some(outcome.sent.len().to_string()),
                );
            }
            if !outcome.failed.is_empty() {
                push_toast(
                    &app,
                    ToastTone::Bad,
                    "chat.share.failed",
                    Some(outcome.failed.len().to_string()),
                );
            }
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                local.share.busy = false;
                if outcome.failed.is_empty() {
                    local.share.open = false;
                    local.share.embed = None;
                    local.share.selected.clear();
                } else {
                    local.share.selected = outcome
                        .failed
                        .into_iter()
                        .map(|id| id.to_string())
                        .collect();
                }
            }
            if app.drawing() {
                ctrl.sync_share(&app);
            }
            Ok(!outcome.sent.is_empty())
        }
        Err(err) => {
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                local.share.busy = false;
                local.share.error = Some(classify_chat_error(&err.message));
            }
            if app.drawing() {
                ctrl.sync_share(&app);
            }
            Ok(false)
        }
    }
}

async fn compose_now_playing(app: App, arg: ChatConvArg) -> Result<bool, RpcError> {
    let player = app.state::<Player>();
    let Some(track) = player.current() else {
        return Ok(false);
    };
    let pos_ms = (player.clock().pos.max(0.0).floor() as u64).saturating_mul(1000);
    let Some(embed) = track_to_embed(&track, (pos_ms > 0).then_some(pos_ms)) else {
        return Ok(false);
    };
    if let Err(err) = app
        .dispatch_args(
            "chat.compose_attach_embed",
            ChatAttachEmbedArg {
                conv: arg.conv,
                embed,
            },
        )
        .await
    {
        push_chat_err(&app, &err.message);
        return Ok(false);
    }
    Ok(true)
}
