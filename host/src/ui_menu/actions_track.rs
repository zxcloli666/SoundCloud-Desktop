use sc_app::{App, PickText};
use sc_cache::{Ask, Cache, PlaybackQuality, Priority};
use sc_library::{BLOCKED_KEY, BlockKind, BlockedArtist, Library};
use sc_model::display::track_display;
use sc_player::Player;
use sc_rpc::RpcError;
use serde_json::{Value, json};

use crate::ui_search::encode_uri;
use crate::ui_selection::{SelectionController, read_track_entity};
use crate::ui_shell::{ToastTone, push_toast};

use super::track_meta::{
    album_route, artist_route, clean_permalink, track_block_targets, track_copy_label,
};
use super::types::{MenuCopyKind, MenuRunOutcome, OpenTrackMenuArgs, TrackMenuSurface};

pub(crate) async fn run_track_action(
    app: &App,
    args: &OpenTrackMenuArgs,
    id: &str,
) -> Result<MenuRunOutcome, RpcError> {
    let urn = &args.urn;
    let Some(track) = read_track_entity(app.store(), app.state::<Cache>(), urn) else {
        return Ok(MenuRunOutcome::default());
    };
    let disp = track_display(&track);
    let title = if disp.title.is_empty() {
        track.title.clone()
    } else {
        disp.title
    };

    match id {
        "play_next" => {
            if !track.is_locked() {
                let player = app.state::<Player>();
                if player.now().track.is_none() {
                    player.play(track.clone(), Some(vec![track]), None);
                } else {
                    player.add_next(vec![track]);
                    push_toast(app, ToastTone::Info, "menu.play_next_done", Some(title));
                }
            }
        }
        "play_last" => {
            if !track.is_locked() {
                let player = app.state::<Player>();
                if player.now().track.is_none() {
                    player.play(track.clone(), Some(vec![track]), None);
                } else {
                    let _ = app
                        .dispatch("player.queue_add_end", json!({ "tracks": [track] }))
                        .await;
                    push_toast(app, ToastTone::Info, "menu.play_last_done", Some(title));
                }
            }
        }
        "remove_from_queue" => {
            if let Some(index) = args.queue_index {
                let _ = app
                    .dispatch("player.queue_remove", json!({ "index": index }))
                    .await;
            }
        }
        "toggle_select" => {
            app.state::<SelectionController>().toggle_urn(
                app.store(),
                args.selection_key.as_deref(),
                urn,
            );
        }
        "toggle_like" => {
            let library = app.state::<Library>();
            let liked = library.reaction(urn).liked;
            library.like(urn, !liked).await;
        }
        "toggle_superlike" => {
            let library = app.state::<Library>();
            let r = library.reaction(urn);
            let on = !(r.superliked && r.liked);
            library.superlike(urn, on).await;
        }
        "add_to_playlist" => {
            let _ = app
                .dispatch("ui.open_playlist_picker", json!({ "urn": urn }))
                .await;
        }
        "send_to_chat" => {
            let _ = app
                .dispatch("ui.chat_share_open_track", json!({ "urn": urn }))
                .await;
        }
        "save_offline" => {
            let cache = app.state::<Cache>().clone();
            if cache.is_pinned(urn) {
                cache.remove_cached(urn);
            } else if !track.is_locked() {
                let storage_quality = track
                    .scd_meta
                    .as_ref()
                    .and_then(|m| m.storage_quality)
                    .and_then(|q| serde_json::to_value(q).ok())
                    .and_then(|v| v.as_str().and_then(PlaybackQuality::parse));
                let ask = Ask {
                    duration_ms: Some(u64::from(track.full_duration.unwrap_or(track.duration))),
                    storage_quality,
                    quality: None,
                };
                let req = cache.request_for(urn, &ask, Priority::Playback, true);
                cache.offline_remember_tracks(vec![track]);
                let _ = cache.save_offline(req, false).await;
            }
        }
        "download_track" => {
            let text = PickText {
                title: Some("Save track".to_owned()),
                label: Some("Audio".to_owned()),
            };
            if let Ok(Some(_)) = app.state::<Library>().save_track_pick(urn, text).await {
                push_toast(app, ToastTone::Ok, "menu.downloaded", None);
            }
        }
        "download_cover" => {
            if args.surface == TrackMenuSurface::Track {
                if let Ok(v) = app.dispatch("ui.track_download_cover", Value::Null).await
                    && v.as_bool() == Some(true)
                {
                    push_toast(app, ToastTone::Ok, "menu.downloaded", None);
                }
            } else {
                let text = PickText {
                    title: Some("Save cover".to_owned()),
                    label: Some("Image".to_owned()),
                };
                if let Ok(Some(_)) = app.state::<Library>().save_cover_pick(urn, text).await {
                    push_toast(app, ToastTone::Ok, "menu.downloaded", None);
                }
            }
        }
        "move_top" | "move_bottom" => {
            if let Some(section) = args.order_section {
                let to = if id == "move_top" { "top" } else { "bottom" };
                let _ = app
                    .dispatch(
                        "ui.library_reorder",
                        json!({ "section": section, "urn": urn, "target": { "to": to } }),
                    )
                    .await;
            }
        }
        "remove_from_playlist" => {
            if let Some(pl_urn) = args.playlist_urn.as_deref() {
                let _ = app
                    .dispatch(
                        "library.playlist_remove",
                        json!({ "playlistUrn": pl_urn, "trackUrn": urn }),
                    )
                    .await;
            }
        }
        "moments_from_here" => {
            let _ = app
                .dispatch(
                    "library.search_from",
                    json!({ "urn": urn, "moments": true }),
                )
                .await;
        }
        "open_track" => {
            return Ok(MenuRunOutcome {
                navigate: Some(format!("/track/{}", encode_uri(urn))),
                ..MenuRunOutcome::default()
            });
        }
        "open_album" => {
            return Ok(MenuRunOutcome {
                navigate: album_route(&track),
                ..MenuRunOutcome::default()
            });
        }
        "open_artist" => {
            return Ok(MenuRunOutcome {
                navigate: artist_route(&track),
                ..MenuRunOutcome::default()
            });
        }
        "copy_link" => {
            if let Some(url) = track
                .permalink_url
                .as_deref()
                .filter(|s| !s.trim().is_empty())
            {
                return Ok(MenuRunOutcome {
                    copy_text: Some(clean_permalink(url)),
                    copy_kind: Some(MenuCopyKind::Link),
                    ..MenuRunOutcome::default()
                });
            }
        }
        "copy_label" => {
            return Ok(MenuRunOutcome {
                copy_text: Some(track_copy_label(&track)),
                copy_kind: Some(MenuCopyKind::Label),
                ..MenuRunOutcome::default()
            });
        }
        "toggle_dislike" => {
            let library = app.state::<Library>();
            if library.reaction(urn).disliked {
                library.set_disliked(urn, false).await;
            } else {
                library.dislike(urn).await;
            }
        }
        other if other.starts_with("toggle_block:") => {
            run_block_toggle(app, &track, other).await;
        }
        _ => {}
    }

    Ok(MenuRunOutcome::default())
}

async fn run_block_toggle(app: &App, track: &sc_model::Track, action_id: &str) {
    let mut parts = action_id.splitn(3, ':');
    let _ = parts.next();
    let Some(kind_str) = parts.next() else {
        return;
    };
    let Some(target_id) = parts.next() else {
        return;
    };
    let kind = match kind_str {
        "artist" => BlockKind::Artist,
        "user" => BlockKind::User,
        _ => return,
    };
    let targets = track_block_targets(track);
    let Some(target) = targets
        .into_iter()
        .find(|t| t.kind == kind && t.id == target_id)
    else {
        return;
    };
    let blocked: Vec<BlockedArtist> = app
        .store()
        .get(BLOCKED_KEY)
        .and_then(|s| serde_json::from_value((*s.value).clone()).ok())
        .unwrap_or_default();
    let is_blocked = blocked
        .iter()
        .any(|b| b.kind == target.kind && b.id == target.id);
    let library = app.state::<Library>();
    if is_blocked {
        let ok = library.unblock(target.kind, &target.id).await;
        if ok {
            push_toast(app, ToastTone::Ok, "people.unblocked", Some(target.name));
        } else {
            push_toast(app, ToastTone::Bad, "people.block_failed", None);
        }
    } else {
        let ok = library
            .block(BlockedArtist {
                kind: target.kind,
                id: target.id,
                name: target.name.clone(),
                avatar_url: target.avatar_url,
                sc_user_ids: target.sc_user_ids,
                created_at: None,
            })
            .await;
        if ok {
            push_toast(app, ToastTone::Ok, "people.blocked", Some(target.name));
        } else {
            push_toast(app, ToastTone::Bad, "people.block_failed", None);
        }
    }
}
