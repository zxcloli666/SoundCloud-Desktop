use sc_app::Store;
use sc_library::{CATALOG_ALBUM_FAMILY, CATALOG_ARTIST_FAMILY, PLAYLIST_FAMILY, USER_FAMILY};
use serde_json::Value;

use super::display::{encode_uri, non_empty};
use super::types::{
    SearchCollectionItem, SearchCollectionKind, SearchEntityChip, SearchEntityKind,
};

const DEFAULT_AVATAR: &str = "default_avatar";

fn real_avatar(raw: Option<&str>) -> Option<String> {
    non_empty(raw).filter(|url| !url.contains(DEFAULT_AVATAR))
}

pub fn read_artist_chip(store: &Store, id: &str) -> Option<SearchEntityChip> {
    let slice = store.get(&format!("{CATALOG_ARTIST_FAMILY}{id}"))?;
    let v = &slice.value;
    let name = non_empty(v.get("name").and_then(Value::as_str))?;
    let image_raw = real_avatar(v.get("avatar_url").and_then(Value::as_str));
    Some(SearchEntityChip {
        key: format!("a-{id}"),
        id: id.to_owned(),
        kind: SearchEntityKind::Artist,
        label: name,
        sub: None,
        image_raw,
        round: true,
        route: format!("/artist/{}", encode_uri(id)),
    })
}

pub fn read_user_chip(store: &Store, urn: &str) -> Option<SearchEntityChip> {
    let slice = store.get(&format!("{USER_FAMILY}{urn}"))?;
    let v = &slice.value;
    let username = non_empty(v.get("username").and_then(Value::as_str))?;
    let image_raw = real_avatar(v.get("avatar_url").and_then(Value::as_str));
    Some(SearchEntityChip {
        key: format!("u-{urn}"),
        id: urn.to_owned(),
        kind: SearchEntityKind::User,
        label: username,
        sub: None,
        image_raw,
        round: true,
        route: format!("/user/{}", encode_uri(urn)),
    })
}

pub fn read_playlist_chip(store: &Store, urn: &str) -> Option<SearchEntityChip> {
    let slice = store.get(&format!("{PLAYLIST_FAMILY}{urn}"))?;
    let v = &slice.value;
    let title = non_empty(v.get("title").and_then(Value::as_str))?;
    let sub = non_empty(v.pointer("/user/username").and_then(Value::as_str));
    let image_raw = non_empty(v.get("artwork_url").and_then(Value::as_str))
        .or_else(|| real_avatar(v.pointer("/user/avatar_url").and_then(Value::as_str)));
    Some(SearchEntityChip {
        key: format!("p-{urn}"),
        id: urn.to_owned(),
        kind: SearchEntityKind::Playlist,
        label: title,
        sub,
        image_raw,
        round: false,
        route: format!("/playlist/{}", encode_uri(urn)),
    })
}

pub fn read_sc_album_chip(store: &Store, urn: &str) -> Option<SearchEntityChip> {
    let slice = store.get(&format!("{PLAYLIST_FAMILY}{urn}"))?;
    let v = &slice.value;
    let title = non_empty(v.get("title").and_then(Value::as_str))?;
    let sub = non_empty(v.pointer("/user/username").and_then(Value::as_str));
    let image_raw = non_empty(v.get("artwork_url").and_then(Value::as_str))
        .or_else(|| real_avatar(v.pointer("/user/avatar_url").and_then(Value::as_str)));
    Some(SearchEntityChip {
        key: format!("scal-{urn}"),
        id: urn.to_owned(),
        kind: SearchEntityKind::Album,
        label: title,
        sub,
        image_raw,
        round: false,
        route: format!("/playlist/{}", encode_uri(urn)),
    })
}

pub fn read_album_chip(store: &Store, id: &str) -> Option<SearchEntityChip> {
    let slice = store.get(&format!("{CATALOG_ALBUM_FAMILY}{id}"))?;
    let v = &slice.value;
    let title = non_empty(v.get("title").and_then(Value::as_str))?;
    let sub = non_empty(v.pointer("/primary_artist/name").and_then(Value::as_str));
    let image_raw = non_empty(v.get("cover_url").and_then(Value::as_str));
    Some(SearchEntityChip {
        key: format!("al-{id}"),
        id: id.to_owned(),
        kind: SearchEntityKind::Album,
        label: title,
        sub,
        image_raw,
        round: false,
        route: format!("/album/{}", encode_uri(id)),
    })
}

pub fn read_album_collection(store: &Store, id: &str) -> Option<SearchCollectionItem> {
    let slice = store.get(&format!("{CATALOG_ALBUM_FAMILY}{id}"))?;
    let v = &slice.value;
    let title = non_empty(v.get("title").and_then(Value::as_str))?;
    let author =
        non_empty(v.pointer("/primary_artist/name").and_then(Value::as_str)).unwrap_or_default();
    let cover_raw = non_empty(v.get("cover_url").and_then(Value::as_str));
    let track_count = v.get("track_count").and_then(Value::as_u64);
    let year = v
        .get("release_year")
        .and_then(Value::as_u64)
        .and_then(|y| u32::try_from(y).ok());
    Some(SearchCollectionItem {
        key: format!("album-{id}"),
        kind: SearchCollectionKind::Album,
        id: id.to_owned(),
        title,
        author,
        cover_raw,
        route: format!("/album/{}", encode_uri(id)),
        track_count,
        year,
    })
}

pub fn read_playlist_collection(store: &Store, urn: &str) -> Option<SearchCollectionItem> {
    let slice = store.get(&format!("{PLAYLIST_FAMILY}{urn}"))?;
    let v = &slice.value;
    let title = non_empty(v.get("title").and_then(Value::as_str))?;
    let author = non_empty(v.pointer("/user/username").and_then(Value::as_str)).unwrap_or_default();
    let cover_raw = non_empty(v.get("artwork_url").and_then(Value::as_str))
        .or_else(|| real_avatar(v.pointer("/user/avatar_url").and_then(Value::as_str)));
    let track_count = v.get("track_count").and_then(Value::as_u64);
    Some(SearchCollectionItem {
        key: format!("playlist-{urn}"),
        kind: SearchCollectionKind::Playlist,
        id: urn.to_owned(),
        title,
        author,
        cover_raw,
        route: format!("/playlist/{}", encode_uri(urn)),
        track_count,
        year: None,
    })
}
