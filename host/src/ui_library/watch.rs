use std::collections::HashSet;

use sc_library::{ListKey, StatsPeriod};

use super::args::LibraryMountMode;
use super::layout::utc_offset_minutes;
use super::types::{LibraryHubBlock, LibraryLayoutView, LibrarySection};

pub fn desired_lists(
    layout: &LibraryLayoutView,
    mode: LibraryMountMode,
    section: LibrarySection,
    stats_period: StatsPeriod,
    liked_catalog_albums: &[String],
) -> HashSet<ListKey> {
    let mut keys = HashSet::new();
    if !layout.authenticated {
        return keys;
    }
    match mode {
        LibraryMountMode::None => {}
        LibraryMountMode::Hub => {
            keys.insert(ListKey::Likes);
            for block in &layout.blocks {
                match block {
                    LibraryHubBlock::Fresh => {
                        keys.insert(ListKey::Releases);
                    }
                    LibraryHubBlock::Continue => {
                        keys.insert(ListKey::History);
                    }
                    LibraryHubBlock::Stats => {
                        keys.insert(ListKey::Stats {
                            period: StatsPeriod::Month,
                            offset: utc_offset_minutes(),
                        });
                    }
                    LibraryHubBlock::Playlists => {
                        keys.insert(ListKey::MyPlaylists);
                    }
                    LibraryHubBlock::LikedPlaylists | LibraryHubBlock::LikedAlbums => {
                        keys.insert(ListKey::LikedPlaylists);
                        if *block == LibraryHubBlock::LikedAlbums {
                            for id in liked_catalog_albums {
                                keys.insert(ListKey::Album { id: id.clone() });
                            }
                        }
                    }
                    LibraryHubBlock::Artists => {
                        keys.insert(ListKey::Followings);
                    }
                    LibraryHubBlock::Superlikes => {
                        keys.insert(ListKey::Superlikes);
                    }
                    LibraryHubBlock::Likes | LibraryHubBlock::Local | LibraryHubBlock::Dislikes => {
                    }
                }
            }
        }
        LibraryMountMode::Releases => {
            keys.insert(ListKey::Releases);
            keys.insert(ListKey::Followings);
        }
        LibraryMountMode::Collection => match section {
            LibrarySection::Likes => {
                keys.insert(ListKey::Likes);
            }
            LibrarySection::Superlikes => {
                keys.insert(ListKey::Superlikes);
            }
            LibrarySection::Dislikes => {
                keys.insert(ListKey::Dislikes);
            }
            LibrarySection::Playlists => {
                keys.insert(ListKey::MyPlaylists);
                keys.insert(ListKey::LikedPlaylists);
                for id in liked_catalog_albums {
                    keys.insert(ListKey::Album { id: id.clone() });
                }
            }
            LibrarySection::Following => {
                keys.insert(ListKey::Followings);
            }
            LibrarySection::History => {
                keys.insert(ListKey::History);
            }
            LibrarySection::Stats => {
                keys.insert(ListKey::Stats {
                    period: stats_period,
                    offset: utc_offset_minutes(),
                });
            }
        },
    }
    keys
}

pub fn is_layout_key(k: &str) -> bool {
    k == scd_settings::SLICE_KEY || k == sc_auth::SLICE_KEY || k == sc_api::HOSTS_KEY
}

pub fn is_hub_key(k: &str) -> bool {
    k == sc_library::COUNTS_KEY
        || k == sc_settings::SLICE_KEY
        || k == sc_pay::VIEWER_AURA_KEY
        || k == sc_recap::SLICE_KEY
        || k == sc_local::LIBRARY_KEY
        || k.starts_with("local_track:")
        || k.starts_with("list:")
        || k.starts_with("track:")
        || k.starts_with("playlist:")
        || k.starts_with("user:")
        || k.starts_with("history:")
        || k.starts_with("rating:")
}

pub fn is_releases_key(k: &str) -> bool {
    k == ListKey::Releases.family_key()
        || k == ListKey::Followings.family_key()
        || k.starts_with("track:")
        || k.starts_with("rating:")
}

pub fn is_collection_key(section: LibrarySection, k: &str) -> bool {
    match section {
        LibrarySection::Likes => {
            k == ListKey::Likes.family_key()
                || k.starts_with("track:")
                || k.starts_with("rating:")
                || k.starts_with("reaction:")
        }
        LibrarySection::Superlikes => {
            k == sc_library::COUNTS_KEY
                || k == ListKey::Superlikes.family_key()
                || k.starts_with("track:")
                || k.starts_with("rating:")
        }
        LibrarySection::Dislikes => {
            k == sc_library::COUNTS_KEY
                || k == ListKey::Dislikes.family_key()
                || k.starts_with("track:")
                || k.starts_with("rating:")
        }
        LibrarySection::Playlists => {
            k == sc_settings::SLICE_KEY
                || k == ListKey::MyPlaylists.family_key()
                || k == ListKey::LikedPlaylists.family_key()
                || k.starts_with("list:album:")
                || k.starts_with("playlist:")
        }
        LibrarySection::Following => {
            k == ListKey::Followings.family_key() || k.starts_with("user:")
        }
        LibrarySection::History => k == ListKey::History.family_key() || k.starts_with("history:"),
        LibrarySection::Stats => k.starts_with("list:stats:"),
    }
}
