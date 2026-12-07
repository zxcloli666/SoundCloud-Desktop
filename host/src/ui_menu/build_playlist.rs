use sc_app::Store;
use sc_library::OWNED_KEY;
use sc_model::Playlist;
use scd_settings::DesktopSettings;
use serde_json::Value;

use super::track_meta::{is_online, item, push_group};
use super::types::{
    ContextMenuGroup, ContextMenuHeader, ContextMenuView, MenuIcon, OpenPlaylistMenuArgs,
};

#[derive(Debug, Clone)]
pub(crate) struct PlaylistInfo {
    pub urn: String,
    pub title: String,
    pub author: String,
    pub author_urn: Option<String>,
    pub cover_raw: Option<String>,
    pub permalink_url: Option<String>,
}

pub(crate) fn resolve_playlist(store: &Store, urn: &str) -> Option<PlaylistInfo> {
    if let Some(slice) = store.get(&format!("playlist:{urn}"))
        && let Ok(pl) = serde_json::from_value::<Playlist>((*slice.value).clone())
    {
        let cover_raw = non_empty(pl.artwork_url.as_deref()).or_else(|| {
            pl.tracks
                .iter()
                .find_map(|t| non_empty(t.artwork_url.as_deref()))
        });
        return Some(PlaylistInfo {
            urn: pl.urn,
            title: pl.title,
            author: pl.user.username,
            author_urn: non_empty(Some(&pl.user.urn)),
            cover_raw,
            permalink_url: non_empty(pl.permalink_url.as_deref()),
        });
    }
    find_in_list_slice(store, "ui.library_collection", "createdPlaylists", urn)
        .or_else(|| find_in_list_slice(store, "ui.library_collection", "likedPlaylists", urn))
        .or_else(|| find_in_list_slice(store, "ui.library_collection", "likedAlbums", urn))
        .or_else(|| find_in_list_slice(store, "ui.library_hub", "playlists", urn))
        .or_else(|| find_in_list_slice(store, "ui.playlist_more", "playlists", urn))
        .or_else(|| find_in_list_slice(store, "ui.user_playlists", "items", urn))
        .or_else(|| find_in_home_shelf(store, urn))
        .or_else(|| find_in_search(store, urn))
        .or_else(|| find_in_offline(store, urn))
}

pub(crate) fn build_playlist_menu(
    store: &Store,
    id: u64,
    args: &OpenPlaylistMenuArgs,
) -> Option<ContextMenuView> {
    let info = resolve_playlist(store, &args.urn)?;
    let online = is_online(store);
    let chat_shown = store
        .get(sc_chat_app::STATUS_KEY)
        .and_then(|s| s.value.get("shown").and_then(Value::as_bool))
        .unwrap_or(false);
    let owned = is_owned_playlist(store, &info.urn);
    let liked = store
        .get(&format!("reaction:{}", info.urn))
        .and_then(|s| s.value.get("liked").and_then(Value::as_bool))
        .unwrap_or(false);
    let pinned = store
        .get(scd_settings::SLICE_KEY)
        .and_then(|s| serde_json::from_value::<DesktopSettings>((*s.value).clone()).ok())
        .is_some_and(|d| d.pinned_playlists.iter().any(|p| p.urn == info.urn));

    let mut groups: Vec<ContextMenuGroup> = Vec::new();
    push_group(
        &mut groups,
        "play",
        vec![
            item("pl_play", MenuIcon::Play, "play"),
            item("pl_queue_next", MenuIcon::ListStart, "menuPlayNext"),
        ],
    );

    let mut lib_items = Vec::new();
    if online && !owned {
        let mut lk = item(
            "pl_toggle_like",
            MenuIcon::Heart,
            if liked { "menuUnlike" } else { "menuLike" },
        );
        lk.active = liked;
        lib_items.push(lk);
    }
    let mut pin = item(
        "pl_toggle_pin",
        MenuIcon::Pin,
        if pinned {
            "menuUnpinPlaylist"
        } else {
            "menuPinPlaylist"
        },
    );
    pin.active = pinned;
    lib_items.push(pin);
    if online {
        lib_items.push(item(
            "pl_save_offline",
            MenuIcon::HardDrive,
            "menuSaveOffline",
        ));
    }
    if online && chat_shown {
        lib_items.push(item("pl_send_to_chat", MenuIcon::Send, "chShareAction"));
    }
    push_group(&mut groups, "library", lib_items);

    let mut nav_items = vec![item("pl_open", MenuIcon::Disc, "menuOpenPlaylist")];
    if online && info.author_urn.is_some() {
        nav_items.push(item("pl_open_author", MenuIcon::User, "menuGoToArtist"));
    }
    push_group(&mut groups, "navigate", nav_items);

    let mut copy_items = Vec::new();
    if info.permalink_url.is_some() {
        copy_items.push(item("pl_copy_link", MenuIcon::Link, "menuCopyLink"));
    }
    copy_items.push(item("pl_copy_title", MenuIcon::Copy, "menuCopyTitle"));
    push_group(&mut groups, "copy", copy_items);

    Some(ContextMenuView {
        id,
        x: args.x,
        y: args.y,
        above: args.above.unwrap_or(false),
        header: ContextMenuHeader {
            title: info.title,
            subtitle: info.author,
            cover_raw: info.cover_raw,
        },
        groups,
    })
}

fn is_owned_playlist(store: &Store, urn: &str) -> bool {
    store
        .get(OWNED_KEY)
        .and_then(|s| s.value.as_array().cloned())
        .is_some_and(|arr| arr.iter().any(|v| v.as_str() == Some(urn)))
}

fn find_in_list_slice(
    store: &Store,
    slice_key: &str,
    field: &str,
    urn: &str,
) -> Option<PlaylistInfo> {
    let slice = store.get(slice_key)?;
    let arr = slice.value.get(field)?.as_array()?;
    let item = arr
        .iter()
        .find(|v| v.get("urn").and_then(Value::as_str) == Some(urn))?;
    Some(PlaylistInfo {
        urn: urn.to_owned(),
        title: str_field(item, "title").unwrap_or_default(),
        author: str_field(item, "owner")
            .or_else(|| str_field(item, "author"))
            .unwrap_or_default(),
        author_urn: str_field(item, "ownerUrn"),
        cover_raw: str_field(item, "coverRaw"),
        permalink_url: str_field(item, "permalinkUrl"),
    })
}

fn find_in_home_shelf(store: &Store, urn: &str) -> Option<PlaylistInfo> {
    let slice = store.get("ui.home_shelf")?;
    let arr = slice.value.get("items")?.as_array()?;
    let item = arr
        .iter()
        .find(|v| v.get("urn").and_then(Value::as_str) == Some(urn))?;
    Some(PlaylistInfo {
        urn: urn.to_owned(),
        title: str_field(item, "title").unwrap_or_default(),
        author: str_field(item, "subtitle").unwrap_or_default(),
        author_urn: None,
        cover_raw: str_field(item, "coverRaw"),
        permalink_url: None,
    })
}

fn find_in_search(store: &Store, urn: &str) -> Option<PlaylistInfo> {
    if let Some(slice) = store.get("ui.search_collections")
        && let Some(arr) = slice.value.get("items").and_then(Value::as_array)
        && let Some(item) = arr
            .iter()
            .find(|v| v.get("id").and_then(Value::as_str) == Some(urn))
    {
        return Some(PlaylistInfo {
            urn: urn.to_owned(),
            title: str_field(item, "title").unwrap_or_default(),
            author: str_field(item, "author").unwrap_or_default(),
            author_urn: None,
            cover_raw: str_field(item, "coverRaw"),
            permalink_url: None,
        });
    }
    let slice = store.get("ui.search_strips")?;
    for field in ["playlists", "top"] {
        if let Some(arr) = slice.value.get(field).and_then(Value::as_array)
            && let Some(item) = arr
                .iter()
                .find(|v| v.get("id").and_then(Value::as_str) == Some(urn))
        {
            return Some(PlaylistInfo {
                urn: urn.to_owned(),
                title: str_field(item, "label").unwrap_or_default(),
                author: str_field(item, "sub").unwrap_or_default(),
                author_urn: None,
                cover_raw: str_field(item, "imageRaw"),
                permalink_url: None,
            });
        }
    }
    None
}

fn find_in_offline(store: &Store, urn: &str) -> Option<PlaylistInfo> {
    let slice = store.get("ui.offline_collections")?;
    let arr = slice.value.get("items")?.as_array()?;
    let item = arr.iter().find(|v| {
        let scope = v.get("scope").and_then(Value::as_str).unwrap_or("");
        scope == urn || scope.strip_prefix("playlist:") == Some(urn)
    })?;
    Some(PlaylistInfo {
        urn: urn.to_owned(),
        title: str_field(item, "title").unwrap_or_default(),
        author: str_field(item, "author").unwrap_or_default(),
        author_urn: None,
        cover_raw: str_field(item, "artworkUrl"),
        permalink_url: None,
    })
}

fn str_field(v: &Value, key: &str) -> Option<String> {
    non_empty(v.get(key).and_then(Value::as_str))
}

fn non_empty(s: Option<&str>) -> Option<String> {
    let trimmed = s?.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}
