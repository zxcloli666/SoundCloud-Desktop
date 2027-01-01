use sc_app::{App, PickText};
use sc_cache::Cache;
use sc_library::{Library, LibraryPlaylistTrack, LibrarySearchFrom, OrderTarget};
use sc_model::display::track_display;
use sc_player::{Player, PlayerIndex, PlayerTracks};
use sc_rpc::RpcError;
use serde_json::Value;

use crate::tray::OpenPlaylistPickerArgs;
use crate::ui_chat_thread::ChatShareOpenUrnArg;
use crate::ui_library::{LibraryOrderSection, LibraryReorderArgs};
use crate::ui_search::encode_uri;
use crate::ui_selection::{SelectionController, read_track_entity};
use crate::ui_shell::{ToastTone, push_toast};

use super::track_meta::{
    album_route, artist_route, clean_permalink, run_block_toggle, track_copy_label,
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
        "similar_wave" => {
            app.state::<Library>().play_similar_wave(urn).await;
        }
        "play_next" => {
            let player = app.state::<Player>();
            if player.now().track.is_none() {
                player.play(track.clone(), Some(vec![track]), None);
            } else {
                player.add_next(vec![track]);
                push_toast(app, ToastTone::Info, "menu.play_next_done", Some(title));
            }
        }
        "play_last" => {
            let player = app.state::<Player>();
            if player.now().track.is_none() {
                player.play(track.clone(), Some(vec![track]), None);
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
                push_toast(app, ToastTone::Info, "menu.play_last_done", Some(title));
            }
        }
        "remove_from_queue" => {
            if let Some(index) = args.queue_index {
                let _ = app
                    .dispatch_args("player.queue_remove", PlayerIndex { index })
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
            crate::track_download::like_track(app, urn, !liked).await;
        }
        "toggle_superlike" => {
            let library = app.state::<Library>();
            let r = library.reaction(urn);
            let on = !(r.superliked && r.liked);
            crate::track_download::superlike_track(app, urn, on).await;
        }
        "add_to_playlist" => {
            let _ = app
                .dispatch_args(
                    "ui.open_playlist_picker",
                    OpenPlaylistPickerArgs { urn: urn.clone() },
                )
                .await;
        }
        "send_to_chat" => {
            if app
                .dispatch_args(
                    "ui.chat_share_open_track",
                    ChatShareOpenUrnArg { urn: urn.clone() },
                )
                .await
                .is_err()
            {
                push_toast(app, ToastTone::Bad, "chat.error.generic", None);
            }
        }
        "save_offline" => {
            let downloader = crate::track_download::TrackDownloader::from_app(app);
            if downloader.is_saved(urn) {
                let _ = downloader.remove(urn).await;
            } else {
                let urn = urn.clone();
                app.runtime().spawn(async move {
                    let _ = downloader.save(&urn).await;
                });
            }
        }
        "download_track" => {
            #[cfg(target_os = "android")]
            {
                let downloader = crate::track_download::TrackDownloader::from_app(app);
                let download_urn = urn.clone();
                app.runtime().spawn(async move {
                    let _ = downloader.save(&download_urn).await;
                });
            }
            #[cfg(not(target_os = "android"))]
            {
                let text = PickText {
                    title: Some("Save track".to_owned()),
                    label: Some("Audio".to_owned()),
                };
                if let Ok(Some(_)) = app
                    .state::<Library>()
                    .save_track_pick(urn, None, text)
                    .await
                {
                    push_toast(app, ToastTone::Ok, "menu.downloaded", None);
                }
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
                let target = if id == "move_top" {
                    OrderTarget::Top
                } else {
                    OrderTarget::Bottom
                };
                let ok = app
                    .dispatch_args(
                        "ui.library_reorder",
                        LibraryReorderArgs {
                            section,
                            urn: urn.clone(),
                            target,
                        },
                    )
                    .await
                    .is_ok_and(|v| v.as_bool() != Some(false));
                if !ok {
                    let key = match section {
                        LibraryOrderSection::Superlikes => "superlike.move_failed",
                        LibraryOrderSection::Likes => "library.move_failed",
                    };
                    push_toast(app, ToastTone::Bad, key, None);
                }
            }
        }
        "remove_from_playlist" => {
            if let Some(pl_urn) = args.playlist_urn.as_deref()
                && app
                    .dispatch_args(
                        "library.playlist_remove",
                        LibraryPlaylistTrack {
                            playlist: pl_urn.to_owned(),
                            track: urn.clone(),
                            place: None,
                        },
                    )
                    .await
                    .is_err()
            {
                push_toast(app, ToastTone::Bad, "playlist.remove_failed", None);
            }
        }
        "moments_from_here" => {
            let _ = app
                .dispatch_args(
                    "library.search_from",
                    LibrarySearchFrom {
                        urn: urn.clone(),
                        moments: Some(true),
                    },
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
            crate::actions::toggle_dislike(library, urn).await;
        }
        other if other.starts_with("toggle_block:") => {
            run_block_toggle(app, &track, other).await;
        }
        _ => {}
    }

    Ok(MenuRunOutcome::default())
}
