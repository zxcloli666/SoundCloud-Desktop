use sc_app::Store;
use sc_library::{Library, ListKey, Stats, StatsPeriod};
use sc_settings::{Settings, TrackSort};

use super::display::{
    read_history_items, read_playlist_item, read_track_item, read_user_item, split_playlist_items,
};
use super::layout::{AuthSnap, CountsSnap, read_list, read_slice, utc_offset_minutes};
use super::types::{LibraryCollectionView, LibraryLayoutView, LibrarySection};

pub fn build_collection_view(
    store: &Store,
    library: &Library,
    layout: &LibraryLayoutView,
    section: LibrarySection,
    filter: &str,
    stats_period: StatsPeriod,
    prev_stats: Option<&Stats>,
) -> LibraryCollectionView {
    let auth = read_slice::<AuthSnap>(store, sc_auth::SLICE_KEY);
    let core_settings = read_slice::<Settings>(store, sc_settings::SLICE_KEY);
    let counts = read_slice::<CountsSnap>(store, sc_library::COUNTS_KEY);
    let trimmed = filter.trim();

    let sel_id = match section {
        LibrarySection::Likes => "library:likes",
        LibrarySection::Superlikes => "library:superlikes",
        LibrarySection::History => "library:history",
        LibrarySection::Dislikes => "library:dislikes",
        _ => "library:other",
    };
    let mut view = LibraryCollectionView {
        section,
        selection_key: Some(crate::ui_selection::selection_slice_key(sel_id)),
        filter: filter.to_owned(),
        sort: if section == LibrarySection::Likes {
            core_settings.likes_sort
        } else {
            TrackSort::Default
        },
        online: layout.online,
        stats_period,
        superlike_quota: counts.quota(),
        ..Default::default()
    };

    match section {
        LibrarySection::Likes => {
            let list = read_list(store, &ListKey::Likes);
            let urns = if trimmed.is_empty() {
                list.items.clone()
            } else {
                library.filter(&ListKey::Likes, trimmed)
            };
            view.loading = list.loading && list.items.is_empty();
            view.fetching_more = list.loading_more;
            view.more = list.more;
            view.orderable = layout.online && trimmed.is_empty() && view.sort == TrackSort::Default;
            view.total = auth
                .user
                .as_ref()
                .and_then(|u| u.public_favorites_count.or(u.likes_count))
                .or(list.total)
                .or_else(|| (!list.items.is_empty()).then_some(list.items.len() as u64));
            view.tracks = urns
                .iter()
                .map(|urn| read_track_item(store, urn, false))
                .collect();
            view.notice = list.notice();
        }
        LibrarySection::Superlikes => {
            let list = read_list(store, &ListKey::Superlikes);
            let urns = if trimmed.is_empty() {
                list.items.clone()
            } else {
                library.filter(&ListKey::Superlikes, trimmed)
            };
            view.loading = list.loading && list.items.is_empty();
            view.fetching_more = list.loading_more;
            view.more = list.more;
            view.orderable = layout.online && trimmed.is_empty();
            view.total = Some(
                counts
                    .superlikes
                    .as_ref()
                    .map(|q| u64::from(q.used))
                    .unwrap_or(list.items.len() as u64),
            );
            view.tracks = urns
                .iter()
                .map(|urn| read_track_item(store, urn, false))
                .collect();
            view.notice = list.notice();
        }
        LibrarySection::Dislikes => {
            let list = read_list(store, &ListKey::Dislikes);
            let urns = if trimmed.is_empty() {
                list.items.clone()
            } else {
                library.filter(&ListKey::Dislikes, trimmed)
            };
            view.loading = list.loading && list.items.is_empty();
            view.fetching_more = list.loading_more;
            view.more = list.more;
            view.total = Some(u64::from(counts.disliked).max(list.items.len() as u64));
            view.tracks = urns
                .iter()
                .map(|urn| read_track_item(store, urn, false))
                .collect();
            view.notice = list.notice();
        }
        LibrarySection::Playlists => {
            let mine = read_list(store, &ListKey::MyPlaylists);
            let liked = read_list(store, &ListKey::LikedPlaylists);
            let mine_urns = if trimmed.is_empty() {
                mine.items.clone()
            } else {
                library.filter(&ListKey::MyPlaylists, trimmed)
            };
            let liked_urns = if trimmed.is_empty() {
                liked.items.clone()
            } else {
                library.filter(&ListKey::LikedPlaylists, trimmed)
            };
            view.created_playlists = mine_urns
                .iter()
                .filter_map(|urn| read_playlist_item(store, urn))
                .collect();
            let (sets, releases) = split_playlist_items(store, &liked_urns);
            view.liked_playlists = sets;
            view.liked_albums = releases;
            view.loading = (mine.loading && mine.items.is_empty())
                && (liked.loading && liked.items.is_empty());
            view.fetching_more = mine.loading_more || liked.loading_more;
            view.more = mine.more || liked.more;
            let loaded_total = (mine.items.len() + liked.items.len()) as u64;
            let user_created = auth
                .user
                .as_ref()
                .and_then(|u| u.playlist_count)
                .unwrap_or(0);
            view.total = Some(loaded_total.max(user_created));
            if trimmed.is_empty() && mine.items.is_empty() && !liked.items.is_empty() {
                view.mine_wait = mine.wait_notice();
            }
            if trimmed.is_empty() && liked.items.is_empty() && !mine.items.is_empty() {
                view.liked_wait = liked.wait_notice();
            }
            view.notice = mine.notice().or_else(|| liked.notice());
        }
        LibrarySection::Following => {
            let list = read_list(store, &ListKey::Followings);
            let urns = if trimmed.is_empty() {
                list.items.clone()
            } else {
                library.filter(&ListKey::Followings, trimmed)
            };
            view.loading = list.loading && list.items.is_empty();
            view.fetching_more = list.loading_more;
            view.more = list.more;
            view.total = auth
                .user
                .as_ref()
                .and_then(|u| u.followings_count)
                .or_else(|| (!list.items.is_empty()).then_some(list.items.len() as u64));
            view.users = urns.iter().map(|urn| read_user_item(store, urn)).collect();
            view.notice = list.notice();
        }
        LibrarySection::History => {
            let list = read_list(store, &ListKey::History);
            view.loading = list.loading && list.items.is_empty();
            view.fetching_more = list.loading_more;
            view.more = list.more;
            view.history = read_history_items(store);
            view.notice = list.notice();
        }
        LibrarySection::Stats => {
            let key = ListKey::Stats {
                period: stats_period,
                offset: utc_offset_minutes(),
            };
            let list = read_list(store, &key);
            let fresh = list.stats();
            match fresh {
                Some(stats) => {
                    view.stats = Some(stats);
                    view.stats_placeholder = false;
                }
                None if prev_stats.is_some() => {
                    view.stats = prev_stats.cloned();
                    view.stats_placeholder = true;
                }
                None => {
                    view.loading = list.loading;
                }
            }
            view.notice = if view.stats.is_none() {
                list.notice()
            } else {
                None
            };
        }
    }

    view
}
