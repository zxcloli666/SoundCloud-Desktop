use std::collections::HashSet;

use sc_model::Track;
use voice_nlu::Kind;
use voice_resolve::Entity;

use super::artists::artist_of;
use super::names::Heard;
use crate::readings::key_of;

#[derive(Debug, Clone, PartialEq)]
pub struct OwnedTrack {
    pub id: String,
    pub name: String,
    pub artist: String,
    pub plays: u64,
    pub said: Vec<String>,
    pub artist_said: Vec<String>,
}

pub fn owned_tracks(lists: &[&[Track]]) -> Vec<OwnedTrack> {
    let mut seen = HashSet::new();
    let mut owned = Vec::new();
    for track in lists.iter().flat_map(|list| list.iter()) {
        let name = track.title.trim();
        if track.urn.is_empty() || name.is_empty() || !seen.insert(track.urn.clone()) {
            continue;
        }
        owned.push(OwnedTrack {
            id: track.urn.clone(),
            name: name.to_owned(),
            artist: artist_of(track).unwrap_or_default(),
            plays: u64::from(track.playback_count.unwrap_or_default()),
            said: Vec::new(),
            artist_said: Vec::new(),
        });
    }
    owned
}

pub fn with_readings(tracks: &[OwnedTrack], heard: &Heard) -> Vec<OwnedTrack> {
    let of = |name: &str| heard.get(&key_of(name)).cloned().unwrap_or_default();
    tracks
        .iter()
        .map(|track| OwnedTrack {
            said: of(&track.name),
            artist_said: of(&track.artist),
            ..track.clone()
        })
        .collect()
}

pub fn entities(tracks: &[OwnedTrack]) -> Vec<Entity> {
    tracks
        .iter()
        .map(|track| Entity {
            kind: Kind::Track,
            name: track.name.clone(),
            artist: Some(track.artist.clone()).filter(|artist| !artist.is_empty()),
            popularity: track.plays,
            id: track.id.clone(),
            aliases: track.said.clone(),
            artist_aliases: track.artist_said.clone(),
        })
        .collect()
}
