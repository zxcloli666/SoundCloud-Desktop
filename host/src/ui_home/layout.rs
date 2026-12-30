use std::collections::HashSet;

use sc_app::Store;
use sc_library::{ClusterId, ListKey, WaveTrouble};
use scd_settings::{DesktopSettings, HomeShelfTab, LayoutEntry};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::types::{HomeBlock, HomeLayoutView, HomeShelfKind, HomeStationEntry};

pub const BLOCK_ORDER: [HomeBlock; 8] = [
    HomeBlock::River,
    HomeBlock::Activity,
    HomeBlock::Moments,
    HomeBlock::Shelf,
    HomeBlock::Releases,
    HomeBlock::Superlikes,
    HomeBlock::Likes,
    HomeBlock::Recommended,
];

pub const STATION_ORDER: [ClusterId; 7] = [
    ClusterId::Wave,
    ClusterId::SameVibe,
    ClusterId::DeepCuts,
    ClusterId::Adjacent,
    ClusterId::TopArtists,
    ClusterId::FreshDrops,
    ClusterId::Discover,
];

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
pub struct AuthSnap {
    pub logged_in: bool,
    pub premium: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case", default)]
pub struct HomeStateSnap {
    pub station: ClusterId,
    pub active: ClusterId,
}

impl Default for HomeStateSnap {
    fn default() -> Self {
        Self {
            station: ClusterId::Wave,
            active: ClusterId::Wave,
        }
    }
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
pub struct QueueSnap {
    pub tracks: Vec<String>,
    pub index: Option<usize>,
    pub detached: bool,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
pub struct NeighborSnap {
    pub artist_id: String,
    pub artist_name: String,
    pub avatar_url: Option<String>,
    pub track_urn: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ClusterSnap {
    pub id: ClusterId,
    #[serde(default)]
    pub tracks: Vec<String>,
    #[serde(default)]
    pub neighbors: Vec<NeighborSnap>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
pub struct ListSnap {
    pub items: Vec<String>,
    pub loading: bool,
    pub fetching: bool,
    pub more: bool,
    pub error: Option<Value>,
    pub page: Option<Value>,
}

impl ListSnap {
    pub fn clusters(&self) -> (Vec<ClusterSnap>, Option<WaveTrouble>) {
        let Some(page) = &self.page else {
            return (Vec::new(), None);
        };
        if page.get("page").and_then(Value::as_str) != Some("clusters") {
            return (Vec::new(), None);
        }
        let clusters = page
            .get("clusters")
            .cloned()
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        let trouble = page
            .get("trouble")
            .and_then(Value::as_str)
            .and_then(|s| match s {
                "error" => Some(WaveTrouble::Error),
                "all_liked" => Some(WaveTrouble::AllLiked),
                "building" => Some(WaveTrouble::Building),
                "cold" => Some(WaveTrouble::Cold),
                _ => None,
            });
        (clusters, trouble)
    }

    pub fn releases_heard(&self) -> Vec<String> {
        let Some(page) = &self.page else {
            return Vec::new();
        };
        if page.get("page").and_then(Value::as_str) != Some("releases") {
            return Vec::new();
        }
        page.get("heard")
            .cloned()
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default()
    }
}

pub fn block_from_wire(raw: &str) -> Option<HomeBlock> {
    match raw {
        "river" => Some(HomeBlock::River),
        "activity" => Some(HomeBlock::Activity),
        "moments" => Some(HomeBlock::Moments),
        "shelf" => Some(HomeBlock::Shelf),
        "releases" => Some(HomeBlock::Releases),
        "superlikes" => Some(HomeBlock::Superlikes),
        "likes" => Some(HomeBlock::Likes),
        "recommended" => Some(HomeBlock::Recommended),
        _ => None,
    }
}

pub fn station_from_wire(raw: &str) -> Option<ClusterId> {
    match raw {
        "wave" => Some(ClusterId::Wave),
        "same_vibe" | "sameVibe" => Some(ClusterId::SameVibe),
        "deep_cuts" | "deepCuts" => Some(ClusterId::DeepCuts),
        "adjacent" => Some(ClusterId::Adjacent),
        "top_artists" | "topArtists" => Some(ClusterId::TopArtists),
        "fresh_drops" | "freshDrops" => Some(ClusterId::FreshDrops),
        "discover" => Some(ClusterId::Discover),
        _ => None,
    }
}

pub fn shelf_list_key(kind: HomeShelfKind) -> ListKey {
    match kind {
        HomeShelfKind::Liked => ListKey::Likes,
        HomeShelfKind::Superliked => ListKey::Superlikes,
        HomeShelfKind::Releases => ListKey::Releases,
        HomeShelfKind::Artists => ListKey::Followings,
        HomeShelfKind::Playlists => ListKey::LikedPlaylists,
        HomeShelfKind::History => ListKey::History,
        HomeShelfKind::Recommended => ListKey::DiscoverFeed,
    }
}

pub fn tab_list_key(tab: HomeShelfTab) -> ListKey {
    match tab {
        HomeShelfTab::Liked => ListKey::Likes,
        HomeShelfTab::Superliked => ListKey::Superlikes,
        HomeShelfTab::Releases => ListKey::Releases,
        HomeShelfTab::Artists => ListKey::Followings,
        HomeShelfTab::Playlists => ListKey::LikedPlaylists,
        HomeShelfTab::History => ListKey::History,
    }
}

pub fn build_layout_view(store: &Store) -> HomeLayoutView {
    let settings = read_slice::<DesktopSettings>(store, scd_settings::SLICE_KEY);
    let auth = read_slice::<AuthSnap>(store, sc_auth::SLICE_KEY);
    let blocks = visible_blocks(&settings.layouts.home);
    let all_stations = resolve_stations(&settings.layouts.stations);
    HomeLayoutView {
        blocks,
        all_stations,
        authenticated: auth.logged_in,
        premium: auth.premium,
    }
}

fn visible_blocks(saved: &[LayoutEntry]) -> Vec<HomeBlock> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for entry in saved {
        if let Some(id) = block_from_wire(&entry.id)
            && seen.insert(id)
        {
            out.push((id, entry.hidden));
        }
    }
    for (index, &id) in BLOCK_ORDER.iter().enumerate() {
        if seen.insert(id) {
            let at = insert_after(&out, index, |e| e.0, &BLOCK_ORDER);
            let hidden = !matches!(
                id,
                HomeBlock::River | HomeBlock::Activity | HomeBlock::Shelf
            );
            out.insert(at, (id, hidden));
        }
    }
    out.into_iter()
        .filter(|&(_, hidden)| !hidden)
        .map(|(id, _)| id)
        .collect()
}

fn resolve_stations(saved: &[LayoutEntry]) -> Vec<HomeStationEntry> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for entry in saved {
        if let Some(id) = station_from_wire(&entry.id)
            && seen.insert(id)
        {
            let locked = id == ClusterId::Wave;
            out.push(HomeStationEntry {
                id,
                hidden: !locked && entry.hidden,
                locked,
            });
        }
    }
    for (index, &id) in STATION_ORDER.iter().enumerate() {
        if seen.insert(id) {
            let at = insert_after(&out, index, |e| e.id, &STATION_ORDER);
            let locked = id == ClusterId::Wave;
            let hidden = !locked && matches!(id, ClusterId::TopArtists | ClusterId::FreshDrops);
            out.insert(at, HomeStationEntry { id, hidden, locked });
        }
    }
    out
}

fn insert_after<T, Id: Copy + Eq>(
    out: &[T],
    index: usize,
    id_of: impl Fn(&T) -> Id,
    order: &[Id],
) -> usize {
    for prev in (0..index).rev() {
        if let Some(found) = out.iter().position(|e| id_of(e) == order[prev]) {
            return found + 1;
        }
    }
    0
}

pub fn read_slice<T: DeserializeOwned + Default>(store: &Store, key: &str) -> T {
    store
        .get(key)
        .and_then(|s| serde_json::from_value((*s.value).clone()).ok())
        .unwrap_or_default()
}

pub fn read_list(store: &Store, key: &ListKey) -> ListSnap {
    read_slice(store, &key.family_key())
}
