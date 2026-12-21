use std::collections::HashSet;

use sc_app::Store;
use sc_library::{Library, ListKey, StatsPeriod, genre_color, top_genres};
use serde::Deserialize;

use super::display::{
    deduped_continue_tracks, read_local_item, read_playlist_item, read_track_genre,
    read_track_item, read_user_item, split_playlist_items,
};
use super::layout::{
    AuthSnap, CountsSnap, ListSnap, LocalLibSnap, read_list, read_slice, utc_offset_minutes,
};
use super::types::{
    LibraryFreshView, LibraryHubBlock, LibraryHubView, LibraryLayoutView, LibrarySoundprint,
    LibraryStatsTeaser, LibraryWaitRail,
};

const SOUNDPRINT_SAMPLE: usize = 200;
const SOUNDPRINT_BARS: usize = 7;
const PREVIEW_LIMIT: usize = 12;
const CONTINUE_LIMIT: usize = 14;
const ARTISTS_LIMIT: usize = 14;
const LOCAL_LIMIT: usize = 14;

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
struct ViewerAuraSnap {
    orbs: Vec<String>,
}

pub fn build_hub_view(
    store: &Store,
    library: &Library,
    layout: &LibraryLayoutView,
    genre: Option<&str>,
) -> LibraryHubView {
    let genre_val = genre.map(str::trim).filter(|g| !g.is_empty());
    let auth = read_slice::<AuthSnap>(store, sc_auth::SLICE_KEY);
    let counts = read_slice::<CountsSnap>(store, sc_library::COUNTS_KEY);
    let local = read_slice::<LocalLibSnap>(store, sc_local::LIBRARY_KEY);

    let likes_list = read_list(store, &ListKey::Likes);
    let my_pl_list = read_list(store, &ListKey::MyPlaylists);
    let liked_pl_list = read_list(store, &ListKey::LikedPlaylists);
    let followings_list = read_list(store, &ListKey::Followings);
    let superlikes_list = read_list(store, &ListKey::Superlikes);
    let releases_list = read_list(store, &ListKey::Releases);

    let soundprint = build_soundprint(store, &likes_list.items, genre_val);

    let show_playlists = layout.blocks.contains(&LibraryHubBlock::Playlists);
    let show_liked_pl = layout.blocks.contains(&LibraryHubBlock::LikedPlaylists)
        || layout.blocks.contains(&LibraryHubBlock::LikedAlbums);
    let show_artists = layout.blocks.contains(&LibraryHubBlock::Artists);

    let fresh = build_fresh(
        store,
        library,
        &releases_list,
        genre_val,
        auth.user
            .as_ref()
            .and_then(|u| u.followings_count)
            .unwrap_or(0)
            > 0
            || !followings_list.items.is_empty(),
    );

    let continue_tracks = if genre_val.is_some() {
        Vec::new()
    } else {
        deduped_continue_tracks(store, CONTINUE_LIMIT)
    };

    let stats_key = ListKey::Stats {
        period: StatsPeriod::Month,
        offset: utc_offset_minutes(),
    };
    let stats_teaser = if genre_val.is_some() {
        None
    } else {
        read_list(store, &stats_key).stats().and_then(|s| {
            (s.totals.plays > 0).then(|| LibraryStatsTeaser {
                plays: s.totals.plays,
                listened_ms: s.totals.listened_ms,
                top_artist: s.top_artists.first().map(|a| a.artist_name.clone()),
                bars: s.bars.iter().map(|b| b.plays).collect(),
            })
        })
    };

    let pl_urns = filtered_urns(library, &ListKey::MyPlaylists, &my_pl_list.items, genre_val);
    let playlists = pl_urns
        .iter()
        .take(PREVIEW_LIMIT)
        .filter_map(|urn| read_playlist_item(store, urn))
        .collect();
    let liked_pl_urns = filtered_urns(
        library,
        &ListKey::LikedPlaylists,
        &liked_pl_list.items,
        genre_val,
    );
    let (mut liked_playlists, mut liked_albums) = split_playlist_items(store, &liked_pl_urns);
    liked_playlists.truncate(PREVIEW_LIMIT);
    liked_albums.truncate(PREVIEW_LIMIT);
    let local_tracks = local
        .rail_urns
        .iter()
        .take(LOCAL_LIMIT)
        .filter_map(|urn| read_local_item(store, urn))
        .collect();
    let artists = followings_list
        .items
        .iter()
        .take(ARTISTS_LIMIT)
        .map(|urn| read_user_item(store, urn))
        .collect();
    let super_urns = filtered_urns(
        library,
        &ListKey::Superlikes,
        &superlikes_list.items,
        genre_val,
    );
    let superlikes = super_urns
        .iter()
        .take(PREVIEW_LIMIT)
        .map(|urn| read_track_item(store, urn, false))
        .collect();
    let like_urns = filtered_urns(library, &ListKey::Likes, &likes_list.items, genre_val);
    let likes = like_urns
        .iter()
        .take(PREVIEW_LIMIT)
        .map(|urn| read_track_item(store, urn, false))
        .collect();

    let mut collections: Vec<&ListSnap> = vec![&likes_list];
    if show_playlists {
        collections.push(&my_pl_list);
    }
    if show_liked_pl {
        collections.push(&liked_pl_list);
    }
    if show_artists {
        collections.push(&followings_list);
    }
    let library_empty = collections.iter().all(|q| !q.loading && q.items.is_empty());
    let notice = collections.iter().find_map(|q| q.notice());
    let waiting_rails = if library_empty {
        Vec::new()
    } else {
        build_waiting_rails(
            &layout.blocks,
            &my_pl_list,
            &liked_pl_list,
            &followings_list,
            &likes_list,
        )
    };
    let count_of = |items: &[String]| (!items.is_empty()).then_some(items.len() as u64);
    let likes_count = auth
        .user
        .as_ref()
        .and_then(|u| u.public_favorites_count.or(u.likes_count))
        .or(likes_list.total)
        .or_else(|| count_of(&likes_list.items));
    let playlists_count = auth
        .user
        .as_ref()
        .and_then(|u| u.playlist_count)
        .or_else(|| count_of(&my_pl_list.items));
    let artists_count = auth
        .user
        .as_ref()
        .and_then(|u| u.followings_count)
        .or_else(|| count_of(&followings_list.items));
    let superlikes_count = counts
        .superlikes
        .as_ref()
        .map(|q| u64::from(q.used))
        .unwrap_or(superlikes_list.items.len() as u64);

    let recap_window = read_slice::<sc_recap::RecapState>(store, sc_recap::SLICE_KEY).window_year;

    LibraryHubView {
        genre: genre_val.map(str::to_owned),
        soundprint,
        fresh,
        continue_tracks,
        stats_teaser,
        recap_year: genre_val.is_none().then_some(recap_window).flatten(),
        playlists,
        playlists_count,
        liked_playlists,
        liked_albums,
        local_tracks,
        local_count: local.playable_count,
        artists,
        artists_count,
        superlikes,
        superlikes_count,
        likes,
        likes_count,
        disliked_count: u64::from(counts.disliked),
        library_empty,
        notice,
        waiting_rails,
    }
}

pub(crate) fn build_soundprint(
    store: &Store,
    like_urns: &[String],
    genre: Option<&str>,
) -> LibrarySoundprint {
    let genres: Vec<Option<String>> = like_urns
        .iter()
        .take(SOUNDPRINT_SAMPLE)
        .map(|urn| read_track_genre(store, urn))
        .collect();
    let spectrum = top_genres(&genres, SOUNDPRINT_BARS, None);
    let viewer_aura = read_slice::<ViewerAuraSnap>(store, sc_pay::VIEWER_AURA_KEY);
    let tint = genre
        .and_then(genre_color)
        .or_else(|| viewer_aura.orbs.first().cloned())
        .or_else(|| spectrum.first().map(|g| g.color.clone()));
    LibrarySoundprint {
        has_data: !spectrum.is_empty(),
        spectrum,
        tint,
    }
}

fn build_fresh(
    store: &Store,
    library: &Library,
    list: &ListSnap,
    genre: Option<&str>,
    has_followings: bool,
) -> LibraryFreshView {
    let heard_vec = list.releases_heard();
    let heard: HashSet<&str> = heard_vec.iter().map(String::as_str).collect();
    let urns = filtered_urns(library, &ListKey::Releases, &list.items, genre);
    let tracks: Vec<_> = urns
        .iter()
        .map(|urn| read_track_item(store, urn, heard.contains(urn.as_str())))
        .collect();
    let unheard = tracks.iter().filter(|t| !t.heard).count();
    LibraryFreshView {
        tracks,
        unheard,
        loading: list.loading,
        fetching: list.fetching,
        has_followings,
    }
}

fn filtered_urns(
    library: &Library,
    key: &ListKey,
    items: &[String],
    genre: Option<&str>,
) -> Vec<String> {
    match genre {
        Some(g) => library.filter_genre(key, g),
        None => items.to_vec(),
    }
}

fn build_waiting_rails(
    blocks: &[LibraryHubBlock],
    my_pl: &ListSnap,
    liked_pl: &ListSnap,
    followings: &ListSnap,
    likes: &ListSnap,
) -> Vec<LibraryWaitRail> {
    let has_liked_pl = blocks.contains(&LibraryHubBlock::LikedPlaylists);
    let mut out = Vec::new();
    for &id in blocks {
        let query = match id {
            LibraryHubBlock::Playlists => Some(my_pl),
            LibraryHubBlock::LikedPlaylists => Some(liked_pl),
            LibraryHubBlock::LikedAlbums if !has_liked_pl => Some(liked_pl),
            LibraryHubBlock::Artists => Some(followings),
            LibraryHubBlock::Likes => Some(likes),
            _ => None,
        };
        if let Some(q) = query
            && q.items.is_empty()
            && let Some(notice) = q.wait_notice()
        {
            out.push(LibraryWaitRail { id, notice });
        }
    }
    out
}
