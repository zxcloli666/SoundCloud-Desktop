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

pub const PLAYER_ZONES: [Zone; 4] = [Zone::Left, Zone::Before, Zone::After, Zone::Right];
pub const DECK_ZONES: [Zone; 5] = [
    Zone::Title,
    Zone::Left,
    Zone::Before,
    Zone::After,
    Zone::Right,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Zone {
    Title,
    Left,
    Before,
    After,
    Right,
}

impl Zone {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Left => "left",
            Self::Before => "before",
            Self::After => "after",
            Self::Right => "right",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "title" => Some(Self::Title),
            "left" => Some(Self::Left),
            "before" => Some(Self::Before),
            "after" => Some(Self::After),
            "right" => Some(Self::Right),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ZoneIds {
    pub title: Vec<String>,
    pub left: Vec<String>,
    pub before: Vec<String>,
    pub after: Vec<String>,
    pub right: Vec<String>,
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
    pub const ALL: [LayoutScope; 7] = [
        Self::Sidebar,
        Self::Quick,
        Self::Library,
        Self::Home,
        Self::Stations,
        Self::Player,
        Self::Deck,
    ];

    pub const fn ids(self) -> &'static [&'static str] {
        match self {
            Self::Sidebar => SIDEBAR,
            Self::Quick => QUICK,
            Self::Library => LIBRARY,
            Self::Home => HOME,
            Self::Stations => STATIONS,
            Self::Player | Self::Deck => PLAYER,
        }
    }

    pub const fn zones(self) -> &'static [Zone] {
        match self {
            Self::Player => &PLAYER_ZONES,
            Self::Deck => &DECK_ZONES,
            _ => &[],
        }
    }

    pub const fn is_surface(self) -> bool {
        matches!(self, Self::Player | Self::Deck)
    }

    pub fn allows(self, zone: Zone) -> bool {
        match self {
            Self::Player => zone != Zone::Title,
            Self::Deck => true,
            _ => false,
        }
    }

    pub fn is_locked(self, id: &str) -> bool {
        self == Self::Stations && id == "wave"
    }
}

pub fn stays_last(id: &str) -> bool {
    id == STAYS_LAST
}

pub fn default_hidden(scope: LayoutScope, id: &str) -> bool {
    match scope {
        LayoutScope::Sidebar => matches!(id, "search" | "discover" | "offline"),
        LayoutScope::Quick => matches!(id, "playlists" | "following" | "stats" | "dislikes"),
        LayoutScope::Library => false,
        LayoutScope::Home => matches!(
            id,
            "moments" | "releases" | "superlikes" | "likes" | "recommended"
        ),
        LayoutScope::Stations => matches!(id, "top_artists" | "fresh_drops"),
        LayoutScope::Player | LayoutScope::Deck => matches!(
            id,
            "dislike" | "addToPlaylist" | "album" | "block" | "quality" | "mic"
        ),
    }
}

pub fn default_zone(scope: LayoutScope, id: &str) -> Zone {
    if scope == LayoutScope::Deck {
        if matches!(id, "more" | "queue") {
            return Zone::Title;
        }
        if id == "sound" {
            return Zone::Left;
        }
    }
    match id {
        "like" | "dislike" | "addToPlaylist" | "album" | "block" | "quality" | "more" => Zone::Left,
        "shuffle" => Zone::Before,
        "repeat" => Zone::After,
        _ => Zone::Right,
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
    pub fn scope(&self, scope: LayoutScope) -> &[LayoutEntry] {
        match scope {
            LayoutScope::Sidebar => &self.sidebar,
            LayoutScope::Quick => &self.quick,
            LayoutScope::Library => &self.library,
            LayoutScope::Home => &self.home,
            LayoutScope::Stations => &self.stations,
            LayoutScope::Player => &self.player,
            LayoutScope::Deck => &self.deck,
        }
    }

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
