use std::collections::HashMap;
use std::sync::{Arc, PoisonError};

use sc_app::App;
use sc_cache::CacheInventoryEntry;
use sc_model::Track;
use sc_settings::SettingsHandle;
use serde_json::Value;

use super::build::{
    build_cached_entries, build_collection_entries, build_collection_views,
    build_downloaded_entries, build_forge_view, build_likes_entries,
};
use super::controller::{OfflineController, OfflineData, OfflineSlices};
use super::sort::{filter_collections, filter_entries, sort_entries};
use super::sync::sync_track_family;
use super::types::{
    OfflineCollectionsView, OfflineFilterMode, OfflineHeadView, OfflineSection, OfflineSortMode,
    OfflineStorageView, OfflineToolbarView, OfflineTrackListView,
};

pub(crate) fn publish_state(controller: &OfflineController, app: &App, sync_tracks_family: bool) {
    update_and_publish(controller, app, sync_tracks_family, |_| true);
}

pub(crate) fn publish_if_mounted(
    controller: &OfflineController,
    app: &App,
    sync_tracks_family: bool,
) {
    update_and_publish(controller, app, sync_tracks_family, |d| d.mounted);
}

pub(crate) fn update_and_publish(
    controller: &OfflineController,
    app: &App,
    sync_tracks_family: bool,
    update: impl FnOnce(&mut OfflineData) -> bool,
) {
    let slices_guard = controller
        .slices
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let mut d = controller
        .data
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if !update(&mut d) {
        return;
    }
    let Some(slices) = slices_guard.as_ref() else {
        return;
    };
    publish_locked(app, slices, &mut d, sync_tracks_family);
}

fn publish_locked(
    app: &App,
    slices: &OfflineSlices,
    d: &mut OfflineData,
    sync_tracks_family: bool,
) {
    let limit_mb = app
        .state::<SettingsHandle>()
        .read(|s| s.audio_cache_limit_mb);
    let (local_count, local_playable) = read_local_counts(app);

    let mut stamps = std::mem::take(&mut d.sync_stamps);
    let inv_by_urn: HashMap<&str, &CacheInventoryEntry> =
        d.inventory.iter().map(|e| (e.urn.as_str(), e)).collect();

    let likes_entries = build_likes_entries(
        &d.liked_tracks,
        &d.inventory,
        &inv_by_urn,
        &d.track_by_urn,
        &d.kept_urns,
    );
    let downloaded_entries =
        build_downloaded_entries(&d.offline.pinned_urns, &d.inventory, &d.track_by_urn);
    let cached_entries = build_cached_entries(&d.inventory, &d.track_by_urn);
    let all_collections = build_collection_views(&d.offline.collections, &inv_by_urn);
    let open_collection = d
        .open_scope
        .as_deref()
        .and_then(|s| d.offline.collections.iter().find(|c| c.scope == s));
    let open_view = d
        .open_scope
        .as_deref()
        .and_then(|s| all_collections.iter().find(|c| c.scope == s).cloned());
    let open_scope = if open_collection.is_some() {
        d.open_scope.clone()
    } else {
        None
    };

    let (total_bytes, liked_bytes) = d.inventory.iter().fold((0u64, 0u64), |(tot, lik), e| {
        (
            tot.saturating_add(e.bytes),
            if e.liked {
                lik.saturating_add(e.bytes)
            } else {
                lik
            },
        )
    });
    let liked_count = likes_entries.len();
    let liked_cached_count = likes_entries.iter().filter(|e| e.inv.is_some()).count();

    let collection_entries = if d.section == OfflineSection::Playlists {
        open_collection
            .map(|col| build_collection_entries(col, &d.track_by_urn, &inv_by_urn))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let base_entries = match d.section {
        OfflineSection::Likes => &likes_entries[..],
        OfflineSection::Downloaded => &downloaded_entries[..],
        OfflineSection::Cached => &cached_entries[..],
        OfflineSection::Playlists => &collection_entries[..],
        OfflineSection::Local => &[],
    };

    let mut visible = filter_entries(base_entries, &d.query, d.filter);
    let custom_order =
        (d.section == OfflineSection::Cached).then_some(d.offline.cache_order.as_slice());
    sort_entries(&mut visible, d.sort, custom_order);

    let playable_tracks: Vec<Arc<Track>> = visible
        .iter()
        .filter(|e| e.inv.is_some())
        .map(|e| Arc::clone(&e.track))
        .collect();
    let playable_count = if d.section == OfflineSection::Local {
        local_playable
    } else {
        playable_tracks.len()
    };

    let list_urns: Vec<String> = visible.iter().map(|e| e.urn.clone()).collect();
    let sortable = d.section == OfflineSection::Cached
        && d.sort == OfflineSortMode::Custom
        && d.filter == OfflineFilterMode::All
        && d.query.trim().is_empty()
        && visible.len() <= 160;

    slices.head.set_if_changed(OfflineHeadView {
        loading: d.loading,
        error: d.error,
        cached_count: d.inventory.len(),
        liked_cached_count,
        total_bytes,
    });
    slices
        .forge
        .set_if_changed(build_forge_view(&d.forge, &d.track_by_urn));
    slices.storage.set_if_changed(OfflineStorageView {
        total_bytes,
        liked_bytes,
        cache_bytes: total_bytes.saturating_sub(liked_bytes),
        file_count: d.inventory.len(),
        liked_count,
        liked_cached_count,
        limit_mb,
        clearing: d.clearing,
        error: d.storage_error,
    });
    slices.toolbar.set_if_changed(OfflineToolbarView {
        section: d.section,
        sort: d.sort,
        filter: d.filter,
        query: d.query.clone(),
        likes_count: liked_count,
        downloaded_count: downloaded_entries.len(),
        cached_count: cached_entries.len(),
        playlists_count: all_collections.len(),
        local_count,
        playable_count,
    });
    slices.collections.set_if_changed(OfflineCollectionsView {
        open_scope: open_scope.clone(),
        open_view,
        items: filter_collections(&all_collections, &d.query),
    });
    if sync_tracks_family {
        sync_track_family(&slices.tracks, d, &mut stamps, base_entries);
    }

    let sel_tag = match d.section {
        OfflineSection::Likes => "offline:likes",
        OfflineSection::Downloaded => "offline:downloaded",
        OfflineSection::Playlists => "offline:playlists",
        OfflineSection::Cached => "offline:cached",
        OfflineSection::Local => "offline:local",
    };
    slices.list.set_if_changed(OfflineTrackListView {
        section: d.section,
        selection_key: Some(crate::ui_selection::selection_slice_key(sel_tag)),
        open_scope: open_scope.clone(),
        sortable,
        likes_section: d.section == OfflineSection::Likes,
        total: list_urns.len(),
        items: list_urns,
    });

    drop(inv_by_urn);
    d.sync_stamps = stamps;
    d.open_scope = open_scope;
    d.playable_tracks = playable_tracks;
}

fn read_local_counts(app: &App) -> (usize, usize) {
    let count = app
        .store()
        .get(sc_local::LIBRARY_KEY)
        .and_then(|s| s.value.get("count").and_then(Value::as_u64))
        .unwrap_or(0) as usize;
    let playable = app
        .store()
        .get(sc_local::VIEW_KEY)
        .and_then(|s| {
            s.value
                .get("playable_urns")
                .and_then(Value::as_array)
                .map(Vec::len)
        })
        .unwrap_or(0);
    (count, playable)
}
