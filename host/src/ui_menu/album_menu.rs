use sc_app::{App, Store};
use sc_library::{Library, ListKey};
use sc_rpc::RpcError;
use serde_json::Value;

use crate::ui_search::encode_uri;
use crate::ui_shell::{ToastTone, push_toast};

use super::track_meta::{is_online, item, push_group};
use super::types::{
    ContextMenuGroup, ContextMenuHeader, ContextMenuView, MenuCopyKind, MenuIcon, MenuRunOutcome,
    OpenAlbumMenuArgs,
};

pub(crate) fn build_album_menu(
    store: &Store,
    library: &Library,
    id: u64,
    args: &OpenAlbumMenuArgs,
) -> Option<ContextMenuView> {
    let album_id = args.id.trim();
    if album_id.is_empty() {
        return None;
    }
    let online = is_online(store);
    let title = args
        .title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| album_id.to_owned());
    let artist = args
        .artist
        .as_deref()
        .map(str::trim)
        .unwrap_or("")
        .to_owned();
    let liked = if let Some(pl_urn) = args.sc_playlist_urn.as_deref().filter(|s| !s.is_empty()) {
        store
            .get(&format!("reaction:{pl_urn}"))
            .and_then(|s| s.value.get("liked").and_then(Value::as_bool))
            .unwrap_or(false)
    } else {
        library.is_catalog_album_liked(album_id)
    };

    let mut groups: Vec<ContextMenuGroup> = Vec::new();
    push_group(
        &mut groups,
        "play",
        vec![
            item("alb_play", MenuIcon::Play, "play"),
            item("alb_queue_next", MenuIcon::ListStart, "menuPlayNext"),
        ],
    );

    let mut lib_items = Vec::new();
    if online || args.sc_playlist_urn.is_none() {
        let mut lk = item(
            "alb_toggle_like",
            MenuIcon::Heart,
            if liked { "menuUnlike" } else { "menuLike" },
        );
        lk.active = liked;
        lib_items.push(lk);
    }
    push_group(&mut groups, "library", lib_items);
    push_group(
        &mut groups,
        "navigate",
        vec![item("alb_open", MenuIcon::Disc, "menuGoToAlbum")],
    );
    push_group(
        &mut groups,
        "copy",
        vec![item("alb_copy_title", MenuIcon::Copy, "menuCopyTitle")],
    );

    Some(ContextMenuView {
        id,
        x: args.x,
        y: args.y,
        above: args.above.unwrap_or(false),
        header: ContextMenuHeader {
            title,
            subtitle: artist,
            cover_raw: args.cover_raw.clone(),
        },
        groups,
    })
}

pub(crate) async fn run_album_action(
    app: &App,
    args: &OpenAlbumMenuArgs,
    id: &str,
) -> Result<MenuRunOutcome, RpcError> {
    let album_id = args.id.trim();
    if album_id.is_empty() {
        return Ok(MenuRunOutcome::default());
    }
    let key = ListKey::Album {
        id: album_id.to_owned(),
    };
    let title = args
        .title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(album_id)
        .to_owned();
    match id {
        "alb_play" => {
            app.state::<Library>().play(&key, None, false).await;
        }
        "alb_queue_next" => {
            if app.state::<Library>().queue(&key).await {
                push_toast(app, ToastTone::Info, "menu.play_next_done", Some(title));
            }
        }
        "alb_toggle_like" => {
            let library = app.state::<Library>();
            if let Some(pl_urn) = args.sc_playlist_urn.as_deref().filter(|s| !s.is_empty()) {
                let next = !library.reaction(pl_urn).liked;
                library.like_playlist(pl_urn, next).await;
            } else {
                let next = !library.is_catalog_album_liked(album_id);
                library.like_catalog_album(album_id, next);
            }
        }
        "alb_open" => {
            return Ok(MenuRunOutcome {
                navigate: Some(format!("/album/{}", encode_uri(album_id))),
                ..MenuRunOutcome::default()
            });
        }
        "alb_copy_title" => {
            return Ok(MenuRunOutcome {
                copy_text: Some(title),
                copy_kind: Some(MenuCopyKind::Label),
                ..MenuRunOutcome::default()
            });
        }
        _ => {}
    }
    Ok(MenuRunOutcome::default())
}
