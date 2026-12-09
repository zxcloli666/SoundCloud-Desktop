use sc_library::{ArtistRole, ListKey, TracksSort};
use serde_json::Value;
use voice_engine::EntityEvent;

use super::view::View;

const TRACKS: &str = "soundcloud:tracks:";
const PLAYLISTS: &str = "soundcloud:playlists:";

fn urn(prefix: &str, id: &str) -> String {
    if id.contains(':') {
        id.to_owned()
    } else {
        format!("{prefix}{id}")
    }
}

pub fn entity_key(entity: &EntityEvent) -> Option<Value> {
    if entity.id.is_empty() {
        return None;
    }
    let key = match entity.kind {
        "artist" => ListKey::ArtistTracks {
            id: entity.id.clone(),
            role: ArtistRole::Primary,
            sort: TracksSort::Popular,
        },
        "album" => ListKey::Album {
            id: entity.id.clone(),
        },
        "playlist" => ListKey::PlaylistTracks {
            urn: urn(PLAYLISTS, &entity.id),
        },
        _ => ListKey::Track {
            urn: urn(TRACKS, &entity.id),
        },
    };
    serde_json::to_value(key).ok()
}

pub fn similar_key(view: &View) -> Option<Value> {
    serde_json::to_value(ListKey::SimilarWave {
        urn: view.urn()?.to_owned(),
    })
    .ok()
}
