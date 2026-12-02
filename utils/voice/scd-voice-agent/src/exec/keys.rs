use serde_json::{Value, json};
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
    Some(match entity.kind {
        "artist" => {
            json!({"list": "artistTracks", "id": entity.id, "role": "primary", "sort": "popular"})
        }
        "album" => json!({"list": "album", "id": entity.id}),
        "playlist" => json!({"list": "playlistTracks", "urn": urn(PLAYLISTS, &entity.id)}),
        _ => json!({"list": "track", "urn": urn(TRACKS, &entity.id)}),
    })
}

pub fn similar_key(view: &View) -> Option<Value> {
    Some(json!({"list": "similarWave", "urn": view.urn()?}))
}
