use sc_app::Store;
use sc_library::{ListKey, MIN_QUERY, SearchMode};
use sc_model::UserProfile;
use serde_json::Value;

use super::build_hero::liked_tracks_count;
use super::types::{
    UserConnectionsMode, UserConnectionsView, UserMyMusicView, UserPlaylistsView, UserTabId,
    UserTabItem, UserTabsView, UserTracksView,
};
use crate::ui_collection::helpers::{read_collection_track, unique_keys};
use crate::ui_library::display::{read_playlist_item, read_user_item};
use crate::ui_library::hub::build_soundprint;
use crate::ui_library::layout::{ListSnap, read_list};

pub fn is_searching(tab: UserTabId, query: &str) -> bool {
    tab.searchable() && query.trim().chars().count() >= MIN_QUERY
}

pub fn active_list_key(urn: &str, tab: UserTabId, query: &str) -> ListKey {
    let trimmed = query.trim();
    if is_searching(tab, trimmed) {
        return match tab {
            UserTabId::Playlists => ListKey::SearchPlaylists {
                q: trimmed.to_owned(),
                user: Some(urn.to_owned()),
            },
            _ => ListKey::SearchTracks {
                mode: SearchMode::Catalog,
                q: trimmed.to_owned(),
                user: Some(urn.to_owned()),
            },
        };
    }
    match tab {
        UserTabId::Popular => ListKey::UserPopular {
            urn: urn.to_owned(),
        },
        UserTabId::Tracks => ListKey::UserTracks {
            urn: urn.to_owned(),
        },
        UserTabId::Playlists => ListKey::UserPlaylists {
            urn: urn.to_owned(),
        },
        UserTabId::Likes => ListKey::UserLikes {
            urn: urn.to_owned(),
        },
        UserTabId::Followers => ListKey::UserFollowers {
            urn: urn.to_owned(),
        },
        UserTabId::Following => ListKey::UserFollowings {
            urn: urn.to_owned(),
        },
    }
}

pub fn build_tabs(profile: Option<&UserProfile>, active: UserTabId, query: &str) -> UserTabsView {
    let tabs = match profile {
        Some(user) => vec![
            UserTabItem {
                id: UserTabId::Popular,
                count: None,
            },
            UserTabItem {
                id: UserTabId::Tracks,
                count: user.user.track_count,
            },
            UserTabItem {
                id: UserTabId::Playlists,
                count: user.user.playlist_count,
            },
            UserTabItem {
                id: UserTabId::Likes,
                count: liked_tracks_count(user),
            },
            UserTabItem {
                id: UserTabId::Followers,
                count: None,
            },
            UserTabItem {
                id: UserTabId::Following,
                count: user.user.followings_count,
            },
        ],
        None => Vec::new(),
    };
    UserTabsView {
        active,
        tabs,
        query: query.to_owned(),
        searchable: active.searchable(),
        searching: is_searching(active, query),
    }
}

fn is_private_error(list: &ListSnap) -> bool {
    list.error
        .as_ref()
        .and_then(|e| e.get("status").and_then(Value::as_u64))
        .is_some_and(|code| code == 403)
}

pub fn build_tracks(store: &Store, urn: &str, tab: UserTabId, query: &str) -> UserTracksView {
    let searching = is_searching(tab, query);
    let key = active_list_key(urn, tab, query);
    let list = read_list(store, &key);
    let keys = unique_keys(&list.items);
    let mut total_duration_ms = 0u64;
    let tracks = list
        .items
        .iter()
        .zip(keys)
        .map(|(t_urn, row_key)| {
            let item = read_collection_track(store, t_urn, row_key, false);
            total_duration_ms += item.duration_ms;
            item
        })
        .collect();
    let tab_tag = match tab {
        UserTabId::Popular => "popular",
        UserTabId::Tracks => "tracks",
        UserTabId::Likes => "likes",
        _ => "other",
    };
    UserTracksView {
        urn: urn.to_owned(),
        selection_key: Some(crate::ui_selection::selection_slice_key(&format!(
            "user:{urn}:{tab_tag}"
        ))),
        tab,
        searching,
        loading: list.loading && list.items.is_empty(),
        loading_more: list.loading_more,
        more: list.more,
        error: list.error_message(),
        private_blocked: is_private_error(&list),
        notice: list.notice(),
        tracks,
        total_duration_ms,
    }
}

pub fn build_playlists(store: &Store, urn: &str, query: &str) -> UserPlaylistsView {
    let searching = is_searching(UserTabId::Playlists, query);
    let key = active_list_key(urn, UserTabId::Playlists, query);
    let list = read_list(store, &key);
    let items = list
        .items
        .iter()
        .filter_map(|p_urn| read_playlist_item(store, p_urn))
        .collect();
    UserPlaylistsView {
        urn: urn.to_owned(),
        searching,
        loading: list.loading && list.items.is_empty(),
        loading_more: list.loading_more,
        more: list.more,
        error: list.error_message(),
        private_blocked: is_private_error(&list),
        notice: list.notice(),
        items,
    }
}

pub fn build_connections(
    store: &Store,
    urn: &str,
    mode: UserConnectionsMode,
) -> UserConnectionsView {
    let key = match mode {
        UserConnectionsMode::Followers => ListKey::UserFollowers {
            urn: urn.to_owned(),
        },
        UserConnectionsMode::Following => ListKey::UserFollowings {
            urn: urn.to_owned(),
        },
    };
    let list = read_list(store, &key);
    let users = list
        .items
        .iter()
        .map(|u_urn| read_user_item(store, u_urn))
        .collect();
    UserConnectionsView {
        urn: urn.to_owned(),
        mode,
        loading: list.loading && list.items.is_empty(),
        loading_more: list.loading_more,
        more: list.more,
        total: list.total,
        error: list.error_message(),
        private_blocked: is_private_error(&list),
        notice: list.notice(),
        users,
    }
}

pub fn build_my_music(
    store: &Store,
    is_own_profile: bool,
    selected_genre: Option<&str>,
) -> UserMyMusicView {
    if !is_own_profile {
        return UserMyMusicView::default();
    }
    let likes = read_list(store, &ListKey::Likes);
    let soundprint = build_soundprint(store, &likes.items, selected_genre);
    UserMyMusicView {
        visible: true,
        soundprint,
        selected_genre: selected_genre.map(str::to_owned),
    }
}
