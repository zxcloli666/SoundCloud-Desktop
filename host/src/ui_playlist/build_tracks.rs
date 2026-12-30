use sc_app::Store;
use sc_library::{Library, ListKey, genre_color, genre_energy};
use sc_model::Playlist;
use sc_settings::TrackSort;
use serde_json::Value;

use super::build_hero::{declared_count, is_owner, playlist_sort, read_playlist};
use super::types::{
    PlaylistDuplicateGroup, PlaylistDuplicateItem, PlaylistNoticeKind, PlaylistNoticeView,
    PlaylistRibbonView, PlaylistTracksView, RibbonBar, notice_kind_from_lib,
};
use crate::ui_collection::CollectionPlayView;
use crate::ui_collection::helpers::{non_empty, read_collection_track, unique_keys};
use crate::ui_library::layout::{ListSnap, read_list};

const MAX_RIBBON_BARS: usize = 140;

pub fn raw_track_urns(playlist: Option<&Playlist>, tracks_list: &ListSnap) -> Vec<String> {
    if !tracks_list.items.is_empty() {
        return tracks_list.items.clone();
    }
    playlist
        .map(|p| p.tracks.iter().map(|t| t.urn.clone()).collect())
        .unwrap_or_default()
}

pub fn visible_track_urns(
    library: &Library,
    urn: &str,
    query: &str,
    genres: &[String],
    raw: &[String],
) -> Vec<String> {
    let key = ListKey::PlaylistTracks {
        urn: urn.to_owned(),
    };
    let filtered = library.filter_genres(&key, query, genres);
    if !filtered.is_empty() || !query.trim().is_empty() || !genres.is_empty() {
        return filtered;
    }
    raw.to_vec()
}

pub fn build_ribbon(
    store: &Store,
    urn: &str,
    visible_urns: &[String],
    play: &CollectionPlayView,
) -> PlaylistRibbonView {
    let total = visible_urns.len();
    if total < 2 {
        return PlaylistRibbonView {
            urn: urn.to_owned(),
            total_tracks: total,
            playing: play.playing_from,
            paused: play.paused_from,
            active_index: play.active_index,
            bars: Vec::new(),
        };
    }
    let bar_count = total.min(MAX_RIBBON_BARS);
    let mut bars = Vec::with_capacity(bar_count);
    for slot in 0..bar_count {
        let index = if bar_count == total {
            slot
        } else {
            (slot * total) / bar_count
        };
        let tr_urn = &visible_urns[index];
        let (title, genre) = store
            .get(&format!("track:{tr_urn}"))
            .map(|s| {
                let title = non_empty(s.value.pointer("/display/title").and_then(Value::as_str))
                    .or_else(|| non_empty(s.value.get("title").and_then(Value::as_str)))
                    .unwrap_or_default();
                let genre = non_empty(s.value.get("genre").and_then(Value::as_str));
                (title, genre)
            })
            .unwrap_or_default();
        let g = genre.as_deref().unwrap_or("");
        bars.push(RibbonBar {
            index,
            urn: tr_urn.clone(),
            title,
            height: genre_energy(g),
            color: genre_color(g).unwrap_or_else(|| "#ff5500".to_owned()),
        });
    }
    PlaylistRibbonView {
        urn: urn.to_owned(),
        total_tracks: total,
        playing: play.playing_from,
        paused: play.paused_from,
        active_index: play.active_index,
        bars,
    }
}

pub fn build_tracks(
    store: &Store,
    library: &Library,
    urn: &str,
    query: &str,
    genres: &[String],
    raw_urns: &[String],
    visible_urns: &[String],
) -> PlaylistTracksView {
    let list_key = ListKey::PlaylistTracks {
        urn: urn.to_owned(),
    };
    let tr_list = read_list(store, &list_key);
    let playlist = read_playlist(store, urn);
    let owner = playlist.as_ref().is_some_and(|p| is_owner(store, p));
    let sort = playlist_sort(store, urn);
    let sorted = sort != TrackSort::Default;
    let filtering = !query.trim().is_empty() || !genres.is_empty();
    let available_genres = library
        .list_genres(&list_key)
        .into_iter()
        .map(|(name, count)| crate::ui_library::GenreCountItem { name, count })
        .collect();
    let keys = unique_keys(visible_urns);
    let tracks = visible_urns
        .iter()
        .zip(keys)
        .map(|(tr_urn, key)| read_collection_track(store, tr_urn, key, true))
        .collect();
    let declared = playlist
        .as_ref()
        .map(|p| declared_count(p, &tr_list, raw_urns.len()))
        .unwrap_or(raw_urns.len() as u64);
    let notice = build_notice(&tr_list, owner, raw_urns.len(), declared);

    PlaylistTracksView {
        urn: urn.to_owned(),
        selection_key: Some(crate::ui_selection::selection_slice_key(&format!(
            "playlist:{urn}"
        ))),
        loading: tr_list.loading && raw_urns.is_empty(),
        more: tr_list.more,
        fetching_more: tr_list.loading_more,
        sort,
        query: query.to_owned(),
        genres: genres.to_vec(),
        available_genres,
        searching: filtering && tr_list.more,
        total_loaded: raw_urns.len(),
        reorderable: owner && !sorted && !filtering,
        can_save_order: owner && sorted && !tr_list.more && raw_urns.len() > 1,
        is_owner: owner,
        tracks,
        notice,
    }
}

fn build_notice(
    tr_list: &ListSnap,
    owner: bool,
    shown: usize,
    declared: u64,
) -> Option<PlaylistNoticeView> {
    let missing = !tr_list.more && (shown as u64) < declared;
    let raw_notice = tr_list.notice();
    let lib_notice = if tr_list.error.is_some() && shown == 0 {
        Some(PlaylistNoticeKind::Failed)
    } else if missing {
        raw_notice.as_ref().map(|n| notice_kind_from_lib(n.kind))
    } else {
        None
    };
    let sync = tr_list.sync.as_ref();
    let error_code = sync.and_then(|s| s.error_code.clone());
    if lib_notice == Some(PlaylistNoticeKind::Refused)
        && error_code.as_deref() == Some("auth_required")
        && !owner
    {
        return Some(PlaylistNoticeView {
            kind: PlaylistNoticeKind::Unavailable,
            waiting: None,
            lane: None,
            ahead: None,
            eta_seconds: None,
            error_code,
            queued_since: None,
            waiting_since: None,
            long_at: None,
            retry_at: 0,
            wait_at: 0,
            synced_items: None,
            shown,
            total: declared,
            owned: owner,
        });
    }
    if let Some(kind) = lib_notice {
        return Some(PlaylistNoticeView {
            kind,
            waiting: raw_notice.as_ref().and_then(|n| n.waiting),
            lane: raw_notice.as_ref().and_then(|n| n.lane),
            ahead: raw_notice.as_ref().and_then(|n| n.ahead),
            eta_seconds: raw_notice.as_ref().and_then(|n| n.eta_seconds),
            error_code,
            queued_since: raw_notice.as_ref().and_then(|n| n.queued_since.clone()),
            waiting_since: raw_notice.as_ref().and_then(|n| n.waiting_since),
            long_at: raw_notice.as_ref().and_then(|n| n.long_at),
            retry_at: raw_notice.as_ref().map_or(0, |n| n.retry_at),
            wait_at: raw_notice.as_ref().map_or(0, |n| n.wait_at),
            synced_items: raw_notice.as_ref().and_then(|n| n.synced_items),
            shown,
            total: declared,
            owned: owner,
        });
    }
    if !missing {
        return None;
    }
    let unreadable = sync.is_some_and(|s| s.unreadable);
    Some(PlaylistNoticeView {
        kind: if unreadable {
            PlaylistNoticeKind::Unavailable
        } else {
            PlaylistNoticeKind::Partial
        },
        waiting: None,
        lane: None,
        ahead: None,
        eta_seconds: None,
        error_code: None,
        queued_since: None,
        waiting_since: None,
        long_at: None,
        retry_at: 0,
        wait_at: 0,
        synced_items: None,
        shown,
        total: declared,
        owned: owner,
    })
}

pub fn build_duplicates(
    store: &Store,
    library: &Library,
    urn: &str,
) -> Vec<PlaylistDuplicateGroup> {
    let groups = library.playlist_duplicates(urn);
    let read_item = |index: usize, tr_urn: &str, same_track: bool| {
        let item = read_collection_track(store, tr_urn, tr_urn.to_owned(), false);
        PlaylistDuplicateItem {
            index,
            urn: item.urn,
            title: item.title,
            artist: item.artist,
            cover_raw: item.cover_raw,
            duration_ms: item.duration_ms,
            rating: item.rating,
            has_video: item.has_video,
            same_track,
        }
    };
    groups
        .into_iter()
        .map(|g| PlaylistDuplicateGroup {
            keep: read_item(0, &g.keep, true),
            copies: g
                .copies
                .into_iter()
                .map(|c| read_item(c.index, &c.urn, c.same_track))
                .collect(),
        })
        .collect()
}
