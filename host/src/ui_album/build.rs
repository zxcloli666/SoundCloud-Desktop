use std::collections::HashMap;

use sc_app::Store;
use sc_library::{Album, AlbumArtist, ArtistStar, ListKey, resolve_aura};
use serde_json::Value;

use super::types::{
    AlbumArtistItem, AlbumCastGroup, AlbumCastView, AlbumHeroView, AlbumTrackEntry,
    AlbumTracksView,
};
use crate::ui_collection::CollectionTrackItem;
use crate::ui_collection::helpers::{non_empty, read_collection_track, unique_keys};
use crate::ui_collection::save::has_offline_copy;
use crate::ui_library::layout::{ListSnap, read_list};

const ROLE_ORDER: [&str; 4] = ["primary", "featured", "remixer", "producer"];

pub fn album_scope(id: &str) -> String {
    format!("album:{id}")
}

pub fn read_album(list: &ListSnap) -> Option<Album> {
    let page = list.page.as_ref()?;
    if page.get("page").and_then(Value::as_str) != Some("album") {
        return None;
    }
    serde_json::from_value(page.get("album")?.clone()).ok()
}

pub fn read_artist_star(store: &Store, artist_id: &str) -> Option<ArtistStar> {
    let list = read_list(
        store,
        &ListKey::ArtistStar {
            id: artist_id.to_owned(),
        },
    );
    let page = list.page.as_ref()?;
    if page.get("page").and_then(Value::as_str) != Some("star") {
        return None;
    }
    serde_json::from_value(page.get("star")?.clone()).ok()
}

fn artist_item(a: &AlbumArtist, role_override: Option<&str>) -> AlbumArtistItem {
    AlbumArtistItem {
        id: a.id.clone(),
        name: a.name.clone(),
        role: role_override.unwrap_or(&a.role).to_owned(),
        avatar_raw: non_empty(a.avatar_url.as_deref()),
    }
}

pub fn partition_tracks(
    store: &Store,
    urns: &[String],
) -> (
    Vec<CollectionTrackItem>,
    Vec<CollectionTrackItem>,
    Vec<AlbumTrackEntry>,
    u64,
) {
    let keys = unique_keys(urns);
    let mut available = Vec::new();
    let mut wanted = Vec::new();
    let mut ordered = Vec::new();
    let mut duration = 0u64;
    for (urn, key) in urns.iter().zip(keys) {
        let item = read_collection_track(store, urn, key, false);
        if item.wanted && sc_library::is_unreleased_snippet_title(&item.title) {
            continue;
        }
        let raw_pos = store
            .get(&format!("track:{urn}"))
            .and_then(|s| s.value.get("position").and_then(Value::as_u64))
            .and_then(|p| u32::try_from(p).ok())
            .filter(|&p| p > 0);
        let position = raw_pos.unwrap_or((ordered.len() + 1) as u32);
        if item.wanted {
            ordered.push(AlbumTrackEntry {
                item: item.clone(),
                position,
                play_index: None,
            });
            wanted.push(item);
        } else {
            let play_index = available.len();
            duration += item.duration_ms;
            ordered.push(AlbumTrackEntry {
                item: item.clone(),
                position,
                play_index: Some(play_index),
            });
            available.push(item);
        }
    }
    (available, wanted, ordered, duration)
}

pub fn build_hero(
    store: &Store,
    id: &str,
    list: &ListSnap,
    album: Option<&Album>,
    available_count: usize,
    total_count: usize,
    total_duration_ms: u64,
) -> AlbumHeroView {
    let offline_copy = has_offline_copy(store, &album_scope(id));
    let Some(album) = album else {
        return AlbumHeroView {
            id: id.to_owned(),
            loaded: false,
            loading: list.loading || list.error.is_none(),
            fetching: list.fetching,
            error: list.error_message(),
            offline_copy,
            ..Default::default()
        };
    };
    let star = album
        .primary_artist
        .as_ref()
        .and_then(|p| read_artist_star(store, &p.id));
    let has_star = star.as_ref().is_some_and(|s| s.premium);
    let primary_artist = album
        .primary_artist
        .as_ref()
        .map(|a| artist_item(a, Some("primary")));
    let featured_artists = album
        .artists
        .iter()
        .filter(|a| a.role != "primary")
        .map(|a| artist_item(a, None))
        .collect();
    let kind = if album.kind.trim().is_empty() {
        "album".to_owned()
    } else {
        album.kind.to_lowercase()
    };

    AlbumHeroView {
        id: album.id.clone(),
        loaded: true,
        loading: false,
        fetching: false,
        error: None,
        offline_copy,
        title: album.title.clone(),
        kind,
        cover_raw: non_empty(album.cover_url.as_deref()),
        verified: album.confidence >= 0.7,
        release_year: album.release_year,
        track_count: total_count,
        available_count,
        total_duration_ms,
        primary_artist,
        featured_artists,
        has_star,
        aura: has_star.then(|| {
            let s = star.as_ref();
            resolve_aura(
                s.and_then(|v| v.aura_id.as_deref()),
                s.and_then(|v| v.custom_hex.as_deref()),
            )
        }),
        sc_playlist_urn: non_empty(album.sc_playlist_urn.as_deref()),
    }
}

pub fn build_cast(album: Option<&Album>) -> AlbumCastView {
    let Some(album) = album else {
        return AlbumCastView::default();
    };
    if album.artists.is_empty() {
        return AlbumCastView::default();
    }
    let mut map: HashMap<String, Vec<AlbumArtistItem>> = HashMap::new();
    for artist in &album.artists {
        map.entry(artist.role.clone())
            .or_default()
            .push(artist_item(artist, None));
    }
    let mut groups = Vec::new();
    for role in ROLE_ORDER {
        if let Some(items) = map.remove(role)
            && !items.is_empty()
        {
            groups.push(AlbumCastGroup {
                role: role.to_owned(),
                items,
            });
        }
    }
    let mut rest: Vec<(String, Vec<AlbumArtistItem>)> = map.into_iter().collect();
    rest.sort_by(|a, b| a.0.cmp(&b.0));
    for (role, items) in rest {
        if !items.is_empty() {
            groups.push(AlbumCastGroup { role, items });
        }
    }
    AlbumCastView {
        total: album.artists.len(),
        groups,
    }
}

pub fn build_tracks(
    id: &str,
    available: Vec<CollectionTrackItem>,
    wanted: Vec<CollectionTrackItem>,
    ordered: Vec<AlbumTrackEntry>,
    total_duration_ms: u64,
) -> AlbumTracksView {
    AlbumTracksView {
        id: id.to_owned(),
        selection_key: Some(crate::ui_selection::selection_slice_key(&format!(
            "album:{id}"
        ))),
        available,
        wanted,
        ordered,
        total_duration_ms,
    }
}
