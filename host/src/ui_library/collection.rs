use sc_app::Store;
use sc_library::{Library, ListKey, Stats, StatsPeriod};
use sc_settings::{Settings, TrackSort};

use super::display::{
    read_history_items, read_liked_catalog_albums, read_playlist_item, read_track_item,
    read_user_item, split_playlist_items,
};
use super::layout::{AuthSnap, CountsSnap, read_list, read_slice, utc_offset_minutes};
use super::types::{GenreCountItem, LibraryCollectionView, LibraryLayoutView, LibrarySection};

pub struct CollectionFilter<'a> {
    pub query: &'a str,
    pub genres: &'a [String],
}

pub fn build_collection_view(
    store: &Store,
    library: &Library,
    layout: &LibraryLayoutView,
    section: LibrarySection,
    filter: CollectionFilter<'_>,
    stats_period: StatsPeriod,
    prev_stats: Option<&Stats>,
) -> LibraryCollectionView {
    let CollectionFilter {
        query: filter,
        genres,
    } = filter;
    let auth = read_slice::<AuthSnap>(store, sc_auth::SLICE_KEY);
    let core_settings = read_slice::<Settings>(store, sc_settings::SLICE_KEY);
    let counts = read_slice::<CountsSnap>(store, sc_library::COUNTS_KEY);
    let trimmed = filter.trim();
    let filtering = !trimmed.is_empty() || !genres.is_empty();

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
        genres: genres.to_vec(),
        available_genres: Vec::new(),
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
            view.available_genres = library
                .list_genres(&ListKey::Likes)
                .into_iter()
                .map(|(name, count)| GenreCountItem { name, count })
                .collect();
            let urns = if !filtering {
                list.items.clone()
            } else {
                library.filter_genres(&ListKey::Likes, trimmed, genres)
            };
            view.loading = list.loading && list.items.is_empty();
            view.fetching_more = list.loading_more;
            view.more = list.more;
            view.orderable = layout.online && !filtering && view.sort == TrackSort::Default;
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
            view.available_genres = library
                .list_genres(&ListKey::Superlikes)
                .into_iter()
                .map(|(name, count)| GenreCountItem { name, count })
                .collect();
            let urns = if !filtering {
                list.items.clone()
            } else {
                library.filter_genres(&ListKey::Superlikes, trimmed, genres)
            };
            view.loading = list.loading && list.items.is_empty();
            view.fetching_more = list.loading_more;
            view.more = list.more;
            view.orderable = layout.online && !filtering;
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
            view.available_genres = library
                .list_genres(&ListKey::Dislikes)
                .into_iter()
                .map(|(name, count)| GenreCountItem { name, count })
                .collect();
            let urns = if !filtering {
                list.items.clone()
            } else {
                library.filter_genres(&ListKey::Dislikes, trimmed, genres)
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
            let (sets, mut releases) = split_playlist_items(store, &liked_urns);
            releases.extend(read_liked_catalog_albums(store, library, trimmed));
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
