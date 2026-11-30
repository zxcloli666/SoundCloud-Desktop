use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PinnedPlaylist {
    pub urn: String,
    pub title: String,
    pub artwork_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PinnedArtist {
    pub id: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub path: String,
}

pub fn pin_playlist(list: &mut Vec<PinnedPlaylist>, playlist: PinnedPlaylist) {
    list.retain(|item| item.urn != playlist.urn);
    list.insert(0, playlist);
}

pub fn unpin_playlist(list: &mut Vec<PinnedPlaylist>, urn: &str) {
    list.retain(|item| item.urn != urn);
}

pub fn rename_playlist(list: &mut [PinnedPlaylist], urn: &str, title: &str) {
    for item in list.iter_mut().filter(|item| item.urn == urn) {
        item.title = title.to_owned();
    }
}

pub fn reorder_playlists(list: &mut Vec<PinnedPlaylist>, urns: &[String]) {
    let mut taken = HashSet::new();
    let mut ordered = Vec::with_capacity(list.len());
    for urn in urns {
        if !taken.insert(urn.as_str()) {
            continue;
        }
        if let Some(item) = list.iter().find(|item| &item.urn == urn) {
            ordered.push(item.clone());
        }
    }
    let rest = list
        .iter()
        .filter(|item| !taken.contains(item.urn.as_str()));
    ordered.extend(rest.cloned());
    *list = ordered;
}

pub fn pin_artist(list: &mut Vec<PinnedArtist>, artist: PinnedArtist) {
    list.retain(|item| item.id != artist.id);
    list.insert(0, artist);
}

pub fn unpin_artist(list: &mut Vec<PinnedArtist>, id: &str) {
    list.retain(|item| item.id != id);
}

pub fn refresh_artist(list: &mut [PinnedArtist], artist: PinnedArtist) {
    for item in list.iter_mut().filter(|item| item.id == artist.id) {
        *item = artist.clone();
    }
}

pub fn clean_playlists(list: Vec<PinnedPlaylist>) -> Vec<PinnedPlaylist> {
    let mut seen = HashSet::new();
    list.into_iter()
        .filter(|item| !item.urn.trim().is_empty() && seen.insert(item.urn.clone()))
        .collect()
}

pub fn clean_artists(list: Vec<PinnedArtist>) -> Vec<PinnedArtist> {
    let mut seen = HashSet::new();
    list.into_iter()
        .filter(|item| !item.id.trim().is_empty() && seen.insert(item.id.clone()))
        .collect()
}
