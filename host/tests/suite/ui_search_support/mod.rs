use sc_api::testing::{Hit, Reply};
use serde_json::{Value, json};

use crate::common;

fn track(id: u64, title: &str, artist: &str, access: Option<&str>) -> Value {
    let mut v = json!({
        "id": id, "urn": format!("soundcloud:tracks:{id}"), "title": title, "genre": "Synthwave",
        "duration": 210_000, "playback_count": 4000 + id * 100, "likes_count": 300 + id,
        "artwork_url": format!("https://i1.sndcdn.com/artworks-{id}-large.jpg"),
        "user": { "id": id + 100, "urn": format!("soundcloud:users:{}", id + 100), "username": artist }
    });
    if let Some(a) = access {
        v["access"] = json!(a);
    }
    v
}

fn playlist(id: u64, title: &str, owner: &str) -> Value {
    json!({
        "id": id, "urn": format!("soundcloud:playlists:{id}"), "title": title,
        "track_count": 2, "likes_count": 15, "sharing": "public",
        "user": { "id": id + 200, "urn": format!("soundcloud:users:{}", id + 200), "username": owner }
    })
}

pub fn search_answer(hit: &Hit) -> Reply {
    let (path, qs) = hit.path.split_once('?').unwrap_or((&hit.path, ""));
    let page = qs
        .split('&')
        .find_map(|p| p.strip_prefix("page="))
        .unwrap_or("0");
    let body = match path {
        "/me" => return Reply::json(200, common::USER),
        "/me/subscription" => json!({ "premium": true }),
        "/search/db/tracks" if page == "0" => json!({
            "collection": [
                track(10, "Night Drive", "Kavinsky", None),
                track(11, "Snip Preview", "Locked", Some("preview")),
                track(12, "Midnight Echo", "Lorn", None),
            ],
            "has_more": true
        }),
        "/search/db/tracks" => json!({
            "collection": [track(13, "Page Two", "HOME", None)],
            "has_more": false
        }),
        "/search/lyrics" => json!({
            "collection": [{
                "track": track(14, "Lyric Hit", "Burial", None),
                "matchedLine": "synthetic rain across the neon road",
                "score": 0.92
            }],
            "has_more": false
        }),
        "/search/db/artists" => json!({
            "collection": [{
                "id": "art-1", "name": "Kavinsky", "confidence": 0.99,
                "avatar_url": "https://i1.sndcdn.com/avatars-kavinsky-large.jpg",
                "track_count_primary": 12, "track_count_featured": 1, "album_count": 2,
                "monthly_listeners": 50000, "trending": 1.0, "popularity": 9.0, "tags": [], "star": false
            }],
            "has_more": false
        }),
        "/search/db/users" | "/users" => json!({
            "collection": [{
                "id": 110, "urn": "soundcloud:users:110", "username": "KavinskySC",
                "avatar_url": "https://a1.sndcdn.com/images/default_avatar_large.png"
            }],
            "has_more": false
        }),
        "/search/db/playlists" | "/playlists" => json!({
            "collection": [playlist(50, "Drive Mix", "Loli")],
            "has_more": false
        }),
        "/search/db/albums" => json!({
            "collection": [{
                "id": "alb-1", "title": "OutRun", "type": "album", "release_year": 2013,
                "confidence": 0.95, "primary_artist": { "id": "art-1", "name": "Kavinsky" },
                "track_count": 2, "total_duration_ms": 420000, "popularity": 8.0, "star": false
            }],
            "has_more": false
        }),
        "/tracks" => json!({
            "collection": [track(20, "SC Live Track", "LiveUser", None)],
            "has_more": false
        }),
        "/search/vibe" => json!({
            "items": [track(30, "Vibe Drift", "Lorn", None)],
            "atmosphere": { "topGenres": ["lofi"] },
            "status": "ready"
        }),
        "/playlists/soundcloud%3Aplaylists%3A50/tracks" => json!({
            "collection": [
                track(51, "Playlist Track One", "Loli", None),
                track(52, "Playlist Track Two", "Loli", None),
            ],
            "has_more": false
        }),
        "/albums/alb-1" => json!({
            "id": "alb-1", "title": "OutRun", "type": "album",
            "tracks": [track(61, "Album Track One", "Kavinsky", None)]
        }),
        "/artists/art-1/tracks" => json!({
            "collection": [track(71, "Artist Top Track", "Kavinsky", None)]
        }),
        "/resolve" if qs.contains("gone") => return Reply::json(404, "{}"),
        "/resolve" => json!({ "urn": "soundcloud:tracks:99" }),
        p if p.starts_with("/tracks/") && p.ends_with("/stream") => return common::answer(hit),
        "/audio/1" => return common::answer(hit),
        _ => json!({}),
    };
    Reply::json(200, &body.to_string())
}
