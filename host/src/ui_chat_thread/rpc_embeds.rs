use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat::embeds::validate;
use sc_chat::{Embed, EmbedKind, RoomInvite};
use sc_library::{Library, ListKey};
use sc_model::{Playlist, Track};
use sc_player::{Player, PlayerTracks};
use sc_rooms::{RoomPhase, Rooms};
use sc_rpc::RpcError;

use crate::ui_shell::{ToastTone, push_toast};

use super::ChatThreadUiController;
use super::args::{
    ChatEmbedCodeArg, ChatEmbedPlayPlaylistArg, ChatEmbedPlayTrackArg, ChatEmbedQueueTrackArg,
    ChatEmbedUrnArg, ChatEmbedWatchRoomArg,
};
use super::embed_snapshot::{resolve_track, stub_track};
use super::rpc_share::open_share_with;

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_embed_play_track", play_track)
        .method("ui.chat_embed_queue_track", queue_track)
        .method("ui.chat_embed_play_playlist", play_playlist)
        .method("ui.chat_embed_toggle_playlist_save", toggle_playlist_save)
        .method("ui.chat_embed_play_user_top", play_user_top)
        .method("ui.chat_embed_toggle_follow", toggle_follow)
        .method("ui.chat_embed_listen_together", listen_together)
        .method("ui.chat_embed_join_room", join_room)
        .method("ui.chat_embed_watch_room", watch_room);
}

async fn play_track(app: App, arg: ChatEmbedPlayTrackArg) -> Result<(), RpcError> {
    let track = resolve_track(&app, &arg.embed);
    if track.is_locked() {
        return Ok(());
    }
    let player = app.state::<Player>();
    let same = player
        .now()
        .track
        .as_deref()
        .is_some_and(|urn| urn == track.urn);
    if let Some(at_ms) = arg.at_ms {
        let secs = (at_ms as f64) / 1000.0;
        if same {
            player.seek(secs);
            if !player.now().playing {
                player.toggle();
            }
        } else {
            player.play(track.clone(), Some(vec![track]), None);
            player.seek(secs);
        }
        return Ok(());
    }
    if same {
        player.toggle();
    } else {
        player.play(track.clone(), Some(vec![track]), None);
    }
    Ok(())
}

async fn queue_track(app: App, arg: ChatEmbedQueueTrackArg) -> Result<(), RpcError> {
    let track = resolve_track(&app, &arg.embed);
    if track.is_locked() {
        return Ok(());
    }
    let title = track.title.clone();
    let player = app.state::<Player>();
    if player.now().track.is_none() {
        player.play(track.clone(), Some(vec![track]), None);
        return Ok(());
    }
    if arg.next {
        player.add_next(vec![track]);
        push_toast(&app, ToastTone::Info, "menu.play_next_done", Some(title));
    } else if app
        .dispatch_args(
            "player.queue_add_end",
            PlayerTracks {
                tracks: vec![track],
            },
        )
        .await
        .is_ok()
    {
        push_toast(&app, ToastTone::Info, "menu.play_last_done", Some(title));
    }
    Ok(())
}

async fn play_playlist(app: App, arg: ChatEmbedPlayPlaylistArg) -> Result<(), RpcError> {
    let key = ListKey::PlaylistTracks {
        urn: arg.embed.urn.clone(),
    };
    let library = app.state::<Library>();
    let played = library
        .play(&key, arg.track_urn.as_deref(), arg.shuffle)
        .await;
    if played {
        return Ok(());
    }
    let fallback: Vec<Track> = app
        .store()
        .get(&format!("playlist:{}", arg.embed.urn))
        .and_then(|s| serde_json::from_value::<Playlist>((*s.value).clone()).ok())
        .map(|p| p.tracks)
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| {
            arg.embed
                .tracks
                .iter()
                .map(|t| {
                    stub_track(
                        t.urn.clone(),
                        t.title.clone(),
                        t.artist.clone(),
                        t.duration_ms,
                        t.artwork_url.clone(),
                        None,
                        None,
                    )
                })
                .collect()
        });
    if fallback.is_empty() {
        return Ok(());
    }
    let start = arg
        .track_urn
        .as_deref()
        .and_then(|u| fallback.iter().position(|t| t.urn == u))
        .unwrap_or(0);
    app.state::<Player>()
        .play(fallback[start].clone(), Some(fallback), None);
    Ok(())
}

async fn toggle_playlist_save(app: App, arg: ChatEmbedUrnArg) -> Result<(), RpcError> {
    let library = app.state::<Library>();
    let next = !library.reaction(&arg.urn).liked;
    library.like_playlist(&arg.urn, next).await;
    Ok(())
}

async fn play_user_top(app: App, arg: ChatEmbedUrnArg) -> Result<(), RpcError> {
    let key = ListKey::UserTracks {
        urn: arg.urn.clone(),
    };
    let played = app.state::<Library>().play(&key, None, false).await;
    if !played {
        push_toast(&app, ToastTone::Info, "chat.embeds.no_tracks", None);
    }
    Ok(())
}

async fn toggle_follow(app: App, arg: ChatEmbedUrnArg) -> Result<(), RpcError> {
    let library = app.state::<Library>();
    let following = library.reaction(&arg.urn).followed;
    let ok = library.follow(&arg.urn, !following).await;
    if !ok {
        push_toast(&app, ToastTone::Bad, "people.follow_failed", None);
    }
    Ok(())
}

async fn listen_together(app: App, arg: ChatEmbedPlayTrackArg) -> Result<(), RpcError> {
    let rooms = app.state::<Rooms>().clone();
    let cur = rooms.state();
    let live_code = match cur.phase {
        RoomPhase::Live | RoomPhase::Reconnecting => cur.code.clone(),
        _ => None,
    };
    let code = match live_code {
        Some(c) => c,
        None => match rooms.create(Some(false), None).await {
            Ok(_) => rooms.state().code.unwrap_or_default(),
            Err(_) => {
                push_toast(&app, ToastTone::Bad, "chat.error.generic", None);
                return Ok(());
            }
        },
    };
    if code.is_empty() {
        return Ok(());
    }
    let track = resolve_track(&app, &arg.embed);
    if !track.is_locked() {
        app.state::<Player>()
            .play(track.clone(), Some(vec![track]), None);
    }
    let state = rooms.state();
    let host = state
        .host_id
        .as_deref()
        .and_then(|id| state.members.iter().find(|m| m.user_id == id))
        .map(|m| m.name.clone())
        .unwrap_or_default();
    let invite = Embed {
        kind: EmbedKind::RoomInvite,
        urn: format!("soundcloud:rooms:{code}"),
        permalink: String::new(),
        secret_token: None,
        title: state.title.clone().unwrap_or_default(),
        artist: (!host.is_empty()).then_some(host.clone()),
        artwork_url: None,
        duration_ms: None,
        access: None,
        at_ms: None,
        tracks: Vec::new(),
        room: Some(RoomInvite {
            code,
            title: state.title,
            host,
        }),
    };
    if let Ok(valid) = validate(&invite) {
        open_share_with(&app, valid);
    }
    Ok(())
}

async fn join_room(app: App, arg: ChatEmbedCodeArg) -> Result<bool, RpcError> {
    let ctrl = app.state::<ChatThreadUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(watch) = local.rooms.get_mut(&arg.code) {
            if watch.joining {
                return Ok(false);
            }
            watch.joining = true;
        }
    }
    if app.drawing() {
        ctrl.sync_room_preview(&app, &arg.code);
    }
    let res = app.state::<Rooms>().join(&arg.code).await;
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(watch) = local.rooms.get_mut(&arg.code) {
            watch.joining = false;
        }
    }
    if app.drawing() {
        ctrl.sync_room_preview(&app, &arg.code);
    }
    match res {
        Ok(_) => Ok(true),
        Err(_) => {
            push_toast(&app, ToastTone::Bad, "chat.error.generic", None);
            Ok(false)
        }
    }
}

async fn watch_room(app: App, arg: ChatEmbedWatchRoomArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>();
    let mut should_wake = false;
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if arg.active {
            let already_closed = local.closed_rooms.contains(&arg.code);
            let entry = local.rooms.entry(arg.code.clone()).or_default();
            entry.refs = entry.refs.saturating_add(1);
            if already_closed {
                entry.closed = true;
            } else if entry.preview.is_none() {
                entry.loading = true;
                should_wake = true;
            }
        } else if let Some(entry) = local.rooms.get_mut(&arg.code) {
            entry.refs = entry.refs.saturating_sub(1);
            if entry.refs == 0 {
                local.rooms.remove(&arg.code);
            }
        }
    }
    if app.drawing() {
        ctrl.sync_room_preview(&app, &arg.code);
    }
    if should_wake {
        ctrl.wake_rooms();
    }
    Ok(())
}
