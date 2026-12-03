use std::collections::HashSet;

use chrono::{Datelike, Local};
use sc_app::Store;
use scd_settings::{DesktopSettings, LayoutEntry};

pub use super::snap::{
    AuthSnap, CountsSnap, HostsSnap, ListSnap, LocalLibSnap, SyncSnap, read_list, read_slice,
};
use super::types::{LibraryHubBlock, LibraryHubBlockEntry, LibraryLayoutView, LibrarySection};

pub const BLOCK_ORDER: [LibraryHubBlock; 11] = [
    LibraryHubBlock::Fresh,
    LibraryHubBlock::Continue,
    LibraryHubBlock::Stats,
    LibraryHubBlock::Playlists,
    LibraryHubBlock::LikedPlaylists,
    LibraryHubBlock::LikedAlbums,
    LibraryHubBlock::Local,
    LibraryHubBlock::Artists,
    LibraryHubBlock::Superlikes,
    LibraryHubBlock::Likes,
    LibraryHubBlock::Dislikes,
];

pub const QUICK_SECTIONS: [LibrarySection; 7] = [
    LibrarySection::History,
    LibrarySection::Likes,
    LibrarySection::Superlikes,
    LibrarySection::Playlists,
    LibrarySection::Following,
    LibrarySection::Stats,
    LibrarySection::Dislikes,
];

pub fn block_wire_id(id: LibraryHubBlock) -> &'static str {
    match id {
        LibraryHubBlock::Fresh => "fresh",
        LibraryHubBlock::Continue => "continue",
        LibraryHubBlock::Stats => "stats",
        LibraryHubBlock::Playlists => "playlists",
        LibraryHubBlock::LikedPlaylists => "likedPlaylists",
        LibraryHubBlock::LikedAlbums => "likedAlbums",
        LibraryHubBlock::Local => "local",
        LibraryHubBlock::Artists => "artists",
        LibraryHubBlock::Superlikes => "superlikes",
        LibraryHubBlock::Likes => "likes",
        LibraryHubBlock::Dislikes => "dislikes",
    }
}

pub fn block_from_wire(raw: &str) -> Option<LibraryHubBlock> {
    match raw {
        "fresh" => Some(LibraryHubBlock::Fresh),
        "continue" => Some(LibraryHubBlock::Continue),
        "stats" => Some(LibraryHubBlock::Stats),
        "playlists" => Some(LibraryHubBlock::Playlists),
        "likedPlaylists" => Some(LibraryHubBlock::LikedPlaylists),
        "likedAlbums" => Some(LibraryHubBlock::LikedAlbums),
        "local" => Some(LibraryHubBlock::Local),
        "artists" => Some(LibraryHubBlock::Artists),
        "superlikes" => Some(LibraryHubBlock::Superlikes),
        "likes" => Some(LibraryHubBlock::Likes),
        "dislikes" => Some(LibraryHubBlock::Dislikes),
        _ => None,
    }
}

pub fn section_wire_id(section: LibrarySection) -> &'static str {
    match section {
        LibrarySection::History => "history",
        LibrarySection::Likes => "likes",
        LibrarySection::Superlikes => "superlikes",
        LibrarySection::Playlists => "playlists",
        LibrarySection::Following => "following",
        LibrarySection::Stats => "stats",
        LibrarySection::Dislikes => "dislikes",
    }
}

pub fn section_from_wire(raw: &str) -> Option<LibrarySection> {
    match raw {
        "history" => Some(LibrarySection::History),
        "likes" => Some(LibrarySection::Likes),
        "superlikes" => Some(LibrarySection::Superlikes),
        "playlists" => Some(LibrarySection::Playlists),
        "following" => Some(LibrarySection::Following),
        "stats" => Some(LibrarySection::Stats),
        "dislikes" => Some(LibrarySection::Dislikes),
        _ => None,
    }
}

pub fn build_layout_view(store: &Store) -> LibraryLayoutView {
    let settings = read_slice::<DesktopSettings>(store, scd_settings::SLICE_KEY);
    let auth = read_slice::<AuthSnap>(store, sc_auth::SLICE_KEY);
    let hosts = read_slice::<HostsSnap>(store, sc_api::HOSTS_KEY);
    let all_blocks = resolve_blocks(&settings.layouts.library);
    let blocks = all_blocks
        .iter()
        .filter(|e| !e.hidden)
        .map(|e| e.id)
        .collect();
    let quick_pinned = resolve_quick_pinned(&settings.layouts.quick);
    let (username, avatar_raw) = match auth.user {
        Some(u) => (Some(u.username), u.avatar_url),
        None => (None, None),
    };
    LibraryLayoutView {
        authenticated: auth.logged_in,
        validated: auth.validated,
        online: !hosts.offline && !hosts.offline_bypass,
        premium: auth.premium,
        username,
        avatar_raw,
        blocks,
        all_blocks,
        quick_pinned,
    }
}

fn resolve_blocks(saved: &[LayoutEntry]) -> Vec<LibraryHubBlockEntry> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for entry in saved {
        if let Some(id) = block_from_wire(&entry.id)
            && seen.insert(id)
        {
            out.push(LibraryHubBlockEntry {
                id,
                hidden: entry.hidden,
            });
        }
    }
    for &id in &BLOCK_ORDER {
        if seen.insert(id) {
            out.push(LibraryHubBlockEntry { id, hidden: false });
        }
    }
    out
}

fn resolve_quick_pinned(saved: &[LayoutEntry]) -> Vec<LibrarySection> {
    if saved.is_empty() {
        return vec![LibrarySection::History];
    }
    let mut out = Vec::new();
    for entry in saved {
        if !entry.hidden
            && let Some(section) = section_from_wire(&entry.id)
            && !out.contains(&section)
        {
            out.push(section);
        }
    }
    out
}

pub fn recap_year() -> Option<i32> {
    let now = Local::now().date_naive();
    let month = now.month();
    let day = now.day();
    if month == 12 {
        Some(now.year())
    } else if month == 1 && day <= 10 {
        Some(now.year() - 1)
    } else {
        None
    }
}

pub fn utc_offset_minutes() -> i32 {
    Local::now().offset().local_minus_utc() / 60
}
