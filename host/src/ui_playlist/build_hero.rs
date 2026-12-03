use std::collections::HashSet;

use sc_app::Store;
use sc_library::{COVER_FAMILY, CoverChange, ListKey, top_genres};
use sc_model::{Playlist, PlaylistKind};
use sc_settings::{Settings, TrackSort};
use scd_settings::DesktopSettings;
use serde_json::Value;

use super::types::{PlaylistCuratorView, PlaylistHeroView, PlaylistLedgerView, PlaylistMoreView};
use crate::ui_collection::helpers::non_empty;
use crate::ui_collection::save::has_offline_copy;
use crate::ui_library::display::read_playlist_item;
use crate::ui_library::layout::{AuthSnap, ListSnap, SyncSnap, read_list, read_slice};

const MAX_COVERS: usize = 5;
const MAX_MORE: usize = 12;

pub fn read_playlist(store: &Store, urn: &str) -> Option<Playlist> {
    let slice = store.get(&format!("playlist:{urn}"))?;
    serde_json::from_value((*slice.value).clone()).ok()
}

pub fn playlist_sort(store: &Store, urn: &str) -> TrackSort {
    let settings = read_slice::<Settings>(store, sc_settings::SLICE_KEY);
    settings
        .playlist_sorts
        .get(urn)
        .copied()
        .unwrap_or(TrackSort::Default)
}

pub fn is_owner(store: &Store, playlist: &Playlist) -> bool {
    let auth = read_slice::<AuthSnap>(store, sc_auth::SLICE_KEY);
    auth.user
        .as_ref()
        .is_some_and(|u| u.urn == playlist.user.urn)
}

fn auth_pending(store: &Store) -> bool {
    let auth = read_slice::<AuthSnap>(store, sc_auth::SLICE_KEY);
    auth.logged_in && !auth.validated && auth.user.is_none()
}

pub fn declared_count(playlist: &Playlist, tracks_list: &ListSnap, loaded: usize) -> u64 {
    if let Some(proj) = tracks_list.sync.as_ref().and_then(|s| s.track_count) {
        return proj;
    }
    if playlist.track_count > 0 {
        u64::from(playlist.track_count)
    } else {
        loaded as u64
    }
}

pub fn playlist_scope(urn: &str) -> String {
    format!("playlist:{urn}")
}

fn kind_key_of(playlist: &Playlist) -> &'static str {
    match playlist.release_kind().or(playlist.kind) {
        Some(PlaylistKind::Compilation) => "collection",
        Some(PlaylistKind::Album) => "album",
        Some(PlaylistKind::Ep) => "ep",
        Some(PlaylistKind::Single) => "single",
        _ => "set",
    }
}

fn collect_covers(store: &Store, playlist: &Playlist, raw_urns: &[String]) -> Vec<String> {
    let mut out = Vec::with_capacity(MAX_COVERS);
    let mut seen = HashSet::new();
    if let Some(u) = non_empty(playlist.artwork_url.as_deref())
        && seen.insert(u.clone())
    {
        out.push(u);
    }
    for urn in raw_urns {
        if out.len() >= MAX_COVERS {
            break;
        }
        if let Some(u) = store
            .get(&format!("track:{urn}"))
            .and_then(|s| non_empty(s.value.get("artwork_url").and_then(Value::as_str)))
            && seen.insert(u.clone())
        {
            out.push(u);
        }
    }
    out
}

pub fn build_hero(store: &Store, urn: &str, raw_urns: &[String]) -> PlaylistHeroView {
    let pl_list = read_list(
        store,
        &ListKey::Playlist {
            urn: urn.to_owned(),
        },
    );
    let tr_list = read_list(
        store,
        &ListKey::PlaylistTracks {
            urn: urn.to_owned(),
        },
    );
    let scope = playlist_scope(urn);
    let offline_copy = has_offline_copy(store, &scope);
    let pending_auth = auth_pending(store);
    let playlist = (!pending_auth).then(|| read_playlist(store, urn)).flatten();
    let Some(playlist) = playlist else {
        return PlaylistHeroView {
            urn: urn.to_owned(),
            loaded: false,
            loading: pending_auth
                || pl_list.loading
                || (pl_list.error.is_none() && tr_list.loading),
            fetching: pl_list.fetching,
            error: (!pending_auth).then(|| pl_list.error_message()).flatten(),
            offline_copy,
            ..Default::default()
        };
    };
    let owner = is_owner(store, &playlist);
    let desktop = read_slice::<DesktopSettings>(store, scd_settings::SLICE_KEY);
    let is_pinned = desktop.pinned_playlists.iter().any(|p| p.urn == urn);
    let track_count = declared_count(&playlist, &tr_list, raw_urns.len());
    let loaded_duration: u64 = raw_urns
        .iter()
        .filter_map(|u| {
            store
                .get(&format!("track:{u}"))
                .and_then(|s| s.value.get("duration").and_then(Value::as_u64))
        })
        .sum();
    let duration_ms = if loaded_duration > 0 {
        loaded_duration
    } else {
        u64::from(playlist.duration)
    };
    let genres_raw: Vec<Option<String>> = raw_urns
        .iter()
        .map(|u| {
            store
                .get(&format!("track:{u}"))
                .and_then(|s| non_empty(s.value.get("genre").and_then(Value::as_str)))
        })
        .collect();
    let genres = top_genres(&genres_raw, 4, playlist.genre.as_deref());
    let delivery = if owner {
        tr_list.sync.as_ref().and_then(SyncSnap::delivery)
    } else {
        None
    };
    let cover_change = store
        .get(&format!("{COVER_FAMILY}{urn}"))
        .and_then(|s| serde_json::from_value::<CoverChange>((*s.value).clone()).ok());
    let can_share = store
        .get("chat.state")
        .and_then(|s| s.value.get("enabled").and_then(Value::as_bool))
        .unwrap_or(false);

    PlaylistHeroView {
        urn: urn.to_owned(),
        loaded: true,
        loading: false,
        fetching: false,
        error: None,
        offline_copy,
        title: playlist.title.clone(),
        kind_key: kind_key_of(&playlist).to_owned(),
        sharing: playlist.sharing.clone(),
        is_owner: owner,
        is_pinned,
        covers: collect_covers(store, &playlist, raw_urns),
        track_count,
        duration_ms,
        last_modified: playlist.last_modified.clone(),
        label_name: non_empty(playlist.label_name.as_deref()),
        permalink_url: non_empty(playlist.permalink_url.as_deref()),
        genres,
        delivery,
        cover_change,
        can_arrange: !tr_list.more && raw_urns.len() > 1,
        can_share,
    }
}

pub fn build_curator(store: &Store, urn: &str) -> PlaylistCuratorView {
    let Some(playlist) = read_playlist(store, urn) else {
        return PlaylistCuratorView::default();
    };
    let curator_urn = playlist.user.urn.clone();
    let profile = store.get(&format!("user:{curator_urn}"));
    let avatar_raw = profile
        .as_ref()
        .and_then(|s| non_empty(s.value.get("avatar_url").and_then(Value::as_str)))
        .or_else(|| non_empty(playlist.user.avatar_url.as_deref()));
    let followers = profile
        .as_ref()
        .and_then(|s| s.value.get("followers_count").and_then(Value::as_u64))
        .or_else(|| playlist.user.followers_count.map(u64::from));
    let track_count = profile
        .as_ref()
        .and_then(|s| s.value.get("track_count").and_then(Value::as_u64))
        .or_else(|| playlist.user.track_count.map(u64::from));
    let followed = store
        .get(&format!("reaction:{curator_urn}"))
        .and_then(|s| s.value.get("followed").and_then(Value::as_bool))
        .unwrap_or(false);
    PlaylistCuratorView {
        urn: curator_urn,
        username: playlist.user.username.clone(),
        avatar_raw,
        followers,
        track_count,
        is_owner: is_owner(store, &playlist),
        followed,
        description: non_empty(playlist.description.as_deref()),
    }
}

pub fn build_ledger(store: &Store, urn: &str, raw_urns: &[String]) -> PlaylistLedgerView {
    let Some(playlist) = read_playlist(store, urn) else {
        return PlaylistLedgerView::default();
    };
    let tr_list = read_list(
        store,
        &ListKey::PlaylistTracks {
            urn: urn.to_owned(),
        },
    );
    let mut artists = HashSet::new();
    let mut genres = HashSet::new();
    let mut min_year = u32::MAX;
    let mut max_year = 0u32;
    let mut duration_sum = 0u64;
    for tr_urn in raw_urns {
        let Some(s) = store.get(&format!("track:{tr_urn}")) else {
            continue;
        };
        let v = &s.value;
        if let Some(u) = v.pointer("/user/urn").and_then(Value::as_str)
            && !u.is_empty()
        {
            artists.insert(u.to_owned());
        }
        if let Some(g) = non_empty(v.get("genre").and_then(Value::as_str)) {
            genres.insert(g.to_lowercase());
        }
        if let Some(y) = v
            .get("release_year")
            .and_then(Value::as_u64)
            .map(|n| n as u32)
            .filter(|&y| y > 1900)
        {
            min_year = min_year.min(y);
            max_year = max_year.max(y);
        }
        duration_sum += v.get("duration").and_then(Value::as_u64).unwrap_or(0);
    }
    PlaylistLedgerView {
        track_count: declared_count(&playlist, &tr_list, raw_urns.len()),
        duration_ms: if duration_sum > 0 {
            duration_sum
        } else {
            u64::from(playlist.duration)
        },
        distinct_artists: artists.len() as u64,
        distinct_genres: genres.len() as u64,
        year_from: (min_year != u32::MAX).then_some(min_year),
        year_to: (max_year > 0).then_some(max_year),
    }
}

pub fn build_more(store: &Store, urn: &str) -> PlaylistMoreView {
    let Some(playlist) = read_playlist(store, urn) else {
        return PlaylistMoreView::default();
    };
    let list = read_list(
        store,
        &ListKey::UserPlaylists {
            urn: playlist.user.urn.clone(),
        },
    );
    let playlists = list
        .items
        .iter()
        .filter(|item| item.as_str() != urn)
        .filter_map(|item| read_playlist_item(store, item))
        .take(MAX_MORE)
        .collect();
    PlaylistMoreView {
        curator_name: playlist.user.username,
        playlists,
    }
}
