use sc_app::App;
use sc_cache::CollectionKind;
use sc_library::{Library, ListKey};
use sc_rpc::RpcError;
use scd_settings::{DesktopSettings, DesktopSettingsHandle, PinnedPlaylist};
use serde_json::Value;

use crate::ui_chat_thread::ChatShareOpenUrnArg;
use crate::ui_collection::save::start_bulk_cache;
use crate::ui_search::encode_uri;
use crate::ui_shell::{ToastTone, push_toast};

use super::build_playlist::resolve_playlist;
use super::track_meta::clean_permalink;
use super::types::{MenuCopyKind, MenuRunOutcome, OpenPlaylistMenuArgs};

pub(crate) async fn run_playlist_action(
    app: &App,
    args: &OpenPlaylistMenuArgs,
    id: &str,
) -> Result<MenuRunOutcome, RpcError> {
    let Some(info) = resolve_playlist(app.store(), &args.urn) else {
        return Ok(MenuRunOutcome::default());
    };
    let key = ListKey::PlaylistTracks {
        urn: info.urn.clone(),
    };
    match id {
        "pl_play" => {
            app.state::<Library>().play(&key, None, false).await;
        }
        "pl_queue_next" => {
            if app.state::<Library>().queue(&key).await {
                push_toast(
                    app,
                    ToastTone::Info,
                    "menu.play_next_done",
                    Some(info.title),
                );
            }
        }
        "pl_toggle_like" => {
            let library = app.state::<Library>();
            let next = !library.reaction(&info.urn).liked;
            library.like_playlist(&info.urn, next).await;
        }
        "pl_toggle_pin" => {
            let desktop = app
                .store()
                .get(scd_settings::SLICE_KEY)
                .and_then(|s| serde_json::from_value::<DesktopSettings>((*s.value).clone()).ok())
                .unwrap_or_default();
            let handle = app.state::<DesktopSettingsHandle>();
            if desktop.pinned_playlists.iter().any(|p| p.urn == info.urn) {
                handle.unpin_playlist(&info.urn);
                push_toast(app, ToastTone::Info, "people.unpinned", None);
            } else {
                handle.pin_playlist(PinnedPlaylist {
                    urn: info.urn,
                    title: info.title,
                    artwork_url: info.cover_raw,
                });
                push_toast(app, ToastTone::Ok, "people.pinned", None);
            }
        }
        "pl_save_offline" => {
            let library = app.state::<Library>();
            library.open(key.clone());
            let scope = format!("playlist:{}", info.urn);
            let urns = playlist_track_urns(app, &info.urn);
            library.close(&key);
            if !urns.is_empty() {
                let _ = start_bulk_cache(
                    app,
                    &scope,
                    CollectionKind::Playlist,
                    &info.title,
                    &info.author,
                    info.cover_raw,
                    &urns,
                );
            }
        }
        "pl_open" => {
            return Ok(MenuRunOutcome {
                navigate: Some(format!("/playlist/{}", encode_uri(&info.urn))),
                ..MenuRunOutcome::default()
            });
        }
        "pl_open_author" => {
            if let Some(urn) = info.author_urn {
                return Ok(MenuRunOutcome {
                    navigate: Some(format!("/user/{}", encode_uri(&urn))),
                    ..MenuRunOutcome::default()
                });
            }
        }
        "pl_copy_link" => {
            if let Some(url) = info.permalink_url {
                return Ok(MenuRunOutcome {
                    copy_text: Some(clean_permalink(&url)),
                    copy_kind: Some(MenuCopyKind::Link),
                    ..MenuRunOutcome::default()
                });
            }
        }
        "pl_copy_title" => {
            return Ok(MenuRunOutcome {
                copy_text: Some(info.title),
                copy_kind: Some(MenuCopyKind::Label),
                ..MenuRunOutcome::default()
            });
        }
        "pl_send_to_chat" => {
            let res = app
                .dispatch_args(
                    "ui.chat_share_open_playlist",
                    ChatShareOpenUrnArg { urn: info.urn },
                )
                .await;
            if res.is_err() {
                push_toast(app, ToastTone::Bad, "chat.error.generic", None);
            }
        }
        _ => {}
    }
    Ok(MenuRunOutcome::default())
}

fn playlist_track_urns(app: &App, urn: &str) -> Vec<String> {
    let Some(slice) = app.store().get(&format!("playlist:{urn}")) else {
        return Vec::new();
    };
    slice
        .value
        .get("tracks")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|t| t.get("urn").and_then(Value::as_str).map(ToOwned::to_owned))
                .collect()
        })
        .unwrap_or_default()
}
