use sc_app::Store;
use sc_cache::Cache;
use sc_library::BlockKind;
use sc_model::display::track_display;

use crate::ui_library::LibraryOrderSection;
use crate::ui_selection::{SelectionController, read_track_entity};

use super::track_meta::{
    album_route, artist_route, can_remove_from_queue, is_online, is_owned_playlist, item,
    push_group, read_blocked, read_reaction, track_block_targets,
};
use super::types::{
    ContextMenuGroup, ContextMenuHeader, ContextMenuItem, ContextMenuView, MenuIcon,
    OpenTrackMenuArgs, TrackMenuSurface,
};

pub(crate) fn build_track_menu(
    store: &Store,
    cache: &Cache,
    selection: &SelectionController,
    id: u64,
    args: &OpenTrackMenuArgs,
) -> Option<ContextMenuView> {
    let track = read_track_entity(store, cache, &args.urn)?;
    let remote = !sc_local::is_local_urn(&args.urn);
    let online = is_online(store);
    let chat_shown = store
        .get(sc_chat_app::STATUS_KEY)
        .and_then(|s| s.value.get("shown").and_then(|v| v.as_bool()))
        .unwrap_or(false);
    let disp = track_display(&track);
    let title = if disp.title.is_empty() {
        track.title.clone()
    } else {
        disp.title
    };
    let subtitle = if disp.artist_line.is_empty() {
        track.user.username.clone()
    } else {
        disp.artist_line
    };
    let cover_raw = track
        .artwork_url
        .clone()
        .filter(|s| !s.is_empty())
        .or_else(|| track.user.avatar_url.clone().filter(|s| !s.is_empty()));

    let (liked, raw_super, disliked) = read_reaction(store, &args.urn);
    let superliked = raw_super && liked;
    let offline_saved = remote && cache.is_pinned(&args.urn);
    let picked = selection.is_picked(&args.urn);
    let blocked = read_blocked(store);

    let mut groups: Vec<ContextMenuGroup> = Vec::new();

    let queue_items = queue_items(&args.urn, online, can_remove_from_queue(store, args));
    push_group(&mut groups, "queue", queue_items);

    let mut sel = item(
        "toggle_select",
        MenuIcon::ListChecks,
        if picked { "selDeselect" } else { "selSelect" },
    );
    sel.active = picked;
    push_group(&mut groups, "select", vec![sel]);

    let mut lib_items = Vec::new();
    if online && remote {
        let mut lk = item(
            "toggle_like",
            MenuIcon::Heart,
            if liked { "menuUnlike" } else { "menuLike" },
        );
        lk.active = liked;
        lib_items.push(lk);

        let mut sl = item(
            "toggle_superlike",
            MenuIcon::Star,
            if superliked {
                "menuRemoveSuperlike"
            } else {
                "menuSuperlike"
            },
        );
        sl.active = superliked;
        lib_items.push(sl);

        lib_items.push(item(
            "add_to_playlist",
            MenuIcon::PlaylistAdd,
            "menuAddToPlaylist",
        ));
    }
    if online && remote && chat_shown {
        lib_items.push(item("send_to_chat", MenuIcon::Send, "chShareAction"));
    }
    if remote {
        let mut off = item(
            "save_offline",
            MenuIcon::HardDrive,
            if offline_saved {
                "menuRemoveOffline"
            } else {
                "menuSaveOffline"
            },
        );
        off.active = offline_saved;
        lib_items.push(off);

        lib_items.push(item("download_track", MenuIcon::Download, "menuDownload"));
    }
    if remote && track.artwork_url.as_deref().is_some_and(|s| !s.is_empty()) {
        lib_items.push(item("download_cover", MenuIcon::Image, "menuDownloadCover"));
    }
    push_group(&mut groups, "library", lib_items);

    let can_order = remote
        && online
        && args.surface == TrackMenuSurface::Library
        && matches!(
            (args.order_section, liked, superliked),
            (Some(LibraryOrderSection::Likes), true, _)
                | (Some(LibraryOrderSection::Superlikes), _, true)
        );
    if can_order {
        push_group(
            &mut groups,
            "order",
            vec![
                item("move_top", MenuIcon::ArrowUp, "libMoveTop"),
                item("move_bottom", MenuIcon::ArrowDown, "libMoveBottom"),
            ],
        );
    }

    if let Some(pl_urn) = args.playlist_urn.as_deref()
        && remote
        && online
        && args.surface == TrackMenuSurface::Collection
        && is_owned_playlist(store, pl_urn)
    {
        let mut rm = item("remove_from_playlist", MenuIcon::Trash, "plRemoveTrack");
        rm.danger = true;
        push_group(&mut groups, "playlist", vec![rm]);
    }

    let mut nav_items = Vec::new();
    if remote && args.surface == TrackMenuSurface::Search {
        nav_items.push(item(
            "moments_from_here",
            MenuIcon::Moments,
            "searchViewFromHere",
        ));
    }
    if online && remote {
        nav_items.push(item("open_track", MenuIcon::Disc, "menuGoToTrack"));
    }
    if online && remote && album_route(&track).is_some() {
        nav_items.push(item("open_album", MenuIcon::Disc, "menuGoToAlbum"));
    }
    if online && remote && artist_route(&track).is_some() {
        nav_items.push(item("open_artist", MenuIcon::User, "menuGoToArtist"));
    }
    push_group(&mut groups, "navigate", nav_items);

    let mut copy_items = Vec::new();
    if remote
        && track
            .permalink_url
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
    {
        copy_items.push(item("copy_link", MenuIcon::Link, "menuCopyLink"));
    }
    copy_items.push(item("copy_label", MenuIcon::Copy, "menuCopyLabel"));
    push_group(&mut groups, "copy", copy_items);

    if online && remote {
        let mut taste_items = Vec::new();
        let mut dl = item(
            "toggle_dislike",
            MenuIcon::Dislike,
            if disliked {
                "removeDislike"
            } else {
                "menuDislike"
            },
        );
        dl.danger = true;
        dl.active = disliked;
        taste_items.push(dl);

        for target in track_block_targets(&track) {
            let is_blocked = blocked
                .iter()
                .any(|b| b.kind == target.kind && b.id == target.id);
            let kind_str = match target.kind {
                BlockKind::Artist => "artist",
                BlockKind::User => "user",
            };
            let mut blk = item(
                &format!("toggle_block:{kind_str}:{}", target.id),
                MenuIcon::Ban,
                if is_blocked {
                    "menuUnblock"
                } else {
                    "menuBlock"
                },
            );
            blk.label_arg = Some(target.name);
            blk.danger = true;
            blk.active = is_blocked;
            taste_items.push(blk);
        }
        push_group(&mut groups, "taste", taste_items);
    }

    Some(ContextMenuView {
        id,
        x: args.x,
        y: args.y,
        above: args.above.unwrap_or(false),
        header: ContextMenuHeader {
            title,
            subtitle,
            cover_raw,
        },
        groups,
    })
}

fn queue_items(urn: &str, online: bool, removable: bool) -> Vec<ContextMenuItem> {
    let mut queue_items = vec![
        item("play_next", MenuIcon::ListStart, "menuPlayNext"),
        item("play_last", MenuIcon::ListEnd, "menuPlayLast"),
    ];
    if online && !sc_local::is_local_urn(urn) {
        queue_items.push(item("similar_wave", MenuIcon::Play, "trSimilarTitle"));
    }
    if removable {
        let mut rm = item("remove_from_queue", MenuIcon::ListX, "menuRemoveFromQueue");
        rm.danger = true;
        queue_items.push(rm);
    }
    queue_items
}

#[cfg(test)]
mod tests {
    use super::queue_items;

    #[test]
    fn similar_wave_requires_an_online_remote_track() {
        let local = sc_local::local_urn("1");
        let items = queue_items(&local, true, true);
        let ids: Vec<_> = items.iter().map(|item| item.id.as_str()).collect();
        assert_eq!(ids, ["play_next", "play_last", "remove_from_queue"]);
        let remote = "soundcloud:tracks:1";
        assert!(
            queue_items(remote, true, false)
                .iter()
                .any(|item| item.id == "similar_wave")
        );
        assert!(
            !queue_items(remote, false, false)
                .iter()
                .any(|item| item.id == "similar_wave")
        );
    }
}
