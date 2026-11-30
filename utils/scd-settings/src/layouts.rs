use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

const SIDEBAR: &[&str] = &[
    "home", "moments", "search", "discover", "library", "chats", "offline",
];
const QUICK: &[&str] = &[
    "history",
    "likes",
    "superlikes",
    "playlists",
    "following",
    "stats",
    "dislikes",
    "rest",
];
const LIBRARY: &[&str] = &[
    "fresh",
    "continue",
    "stats",
    "playlists",
    "likedPlaylists",
    "likedAlbums",
    "local",
    "artists",
    "superlikes",
    "likes",
    "dislikes",
];
const HOME: &[&str] = &[
    "river",
    "moments",
    "shelf",
    "releases",
    "superlikes",
    "likes",
    "recommended",
];
const STATIONS: &[&str] = &[
    "wave",
    "same_vibe",
    "deep_cuts",
    "adjacent",
    "top_artists",
    "fresh_drops",
    "discover",
];
const PLAYER: &[&str] = &[
    "like",
    "dislike",
    "addToPlaylist",
    "album",
    "block",
    "quality",
    "more",
    "shuffle",
    "repeat",
    "together",
    "mic",
    "sound",
    "lyrics",
    "queue",
    "volume",
];
const STAYS_LAST: &str = "rest";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Zone {
    Title,
    Left,
    Before,
    After,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum LayoutScope {
    Sidebar,
    Quick,
    Library,
    Home,
    Stations,
    Player,
    Deck,
}

impl LayoutScope {
    const ALL: [LayoutScope; 7] = [
        Self::Sidebar,
        Self::Quick,
        Self::Library,
        Self::Home,
        Self::Stations,
        Self::Player,
        Self::Deck,
    ];

    fn ids(self) -> &'static [&'static str] {
        match self {
            Self::Sidebar => SIDEBAR,
            Self::Quick => QUICK,
            Self::Library => LIBRARY,
            Self::Home => HOME,
            Self::Stations => STATIONS,
            Self::Player | Self::Deck => PLAYER,
        }
    }

    fn allows(self, zone: Zone) -> bool {
        match self {
            Self::Player => zone != Zone::Title,
            Self::Deck => true,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct LayoutEntry {
    pub id: String,
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub zone: Option<Zone>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Layouts {
    pub sidebar: Vec<LayoutEntry>,
    pub quick: Vec<LayoutEntry>,
    pub library: Vec<LayoutEntry>,
    pub home: Vec<LayoutEntry>,
    pub stations: Vec<LayoutEntry>,
    pub player: Vec<LayoutEntry>,
    pub deck: Vec<LayoutEntry>,
}

impl Layouts {
    fn scope_mut(&mut self, scope: LayoutScope) -> &mut Vec<LayoutEntry> {
        match scope {
            LayoutScope::Sidebar => &mut self.sidebar,
            LayoutScope::Quick => &mut self.quick,
            LayoutScope::Library => &mut self.library,
            LayoutScope::Home => &mut self.home,
            LayoutScope::Stations => &mut self.stations,
            LayoutScope::Player => &mut self.player,
            LayoutScope::Deck => &mut self.deck,
        }
    }

    pub fn set(&mut self, scope: LayoutScope, entries: Vec<LayoutEntry>) {
        *self.scope_mut(scope) = clean(scope, entries);
    }

    pub fn reset(&mut self, scope: LayoutScope) {
        self.scope_mut(scope).clear();
    }

    pub fn clean_all(&mut self) {
        for scope in LayoutScope::ALL {
            let entries = std::mem::take(self.scope_mut(scope));
            *self.scope_mut(scope) = clean(scope, entries);
        }
    }
}

fn clean(scope: LayoutScope, entries: Vec<LayoutEntry>) -> Vec<LayoutEntry> {
    let known = scope.ids();
    let mut seen = HashSet::new();
    let mut out: Vec<LayoutEntry> = entries
        .into_iter()
        .filter(|entry| known.contains(&entry.id.as_str()) && seen.insert(entry.id.clone()))
        .map(|mut entry| {
            entry.zone = entry.zone.filter(|&zone| scope.allows(zone));
            entry
        })
        .collect();
    out.sort_by_key(|entry| entry.id == STAYS_LAST);
    out
}
