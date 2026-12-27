mod hidden;

use sc_api::testing::{Hit, Reply};
use serde_json::{Value, json};

use crate::common;
pub use hidden::assert_discover_hidden_gating;

pub fn track(id: u64, title: &str, genre: &str, snip: bool) -> Value {
    let mut obj = json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "genre": genre,
        "duration": 210_000,
        "playback_count": 482_000,
        "likes_count": 9_400,
        "artwork_url": format!("https://i1.sndcdn.com/artworks-{id}-large.jpg"),
        "user": {
            "id": 11,
            "urn": "soundcloud:users:11",
            "username": "Kavinsky",
            "avatar_url": "https://i1.sndcdn.com/avatars-11-large.jpg",
        }
    });
    if snip && let Some(m) = obj.as_object_mut() {
        m.insert("access".into(), json!("preview"));
        m.insert("policy".into(), json!("SNIP"));
    }
    obj
}

pub fn discover_answer(hit: &Hit) -> Reply {
    discover_answer_rev(hit, 0)
}

pub fn discover_answer_rev(hit: &Hit, rev: usize) -> Reply {
    let suffix = if rev == 0 {
        String::new()
    } else {
        format!(" v{rev}")
    };
    let path = hit.path.split('?').next().unwrap_or(&hit.path);
    let body = match path {
        "/me" => return Reply::json(200, common::USER),
        "/me/subscription" => json!({ "premium": true }),
        "/discover/summary" => json!({
            "artists_count": 1200 + rev,
            "albums_count": 3400,
            "fresh_count": 48,
            "fresh_window_days": 14,
        }),
        "/featured" => json!({
            "type": "track",
            "data": track(101, &format!("Glass Meridian{suffix}"), "Ambient", false),
        }),
        "/discover/spotlight" => json!({
            "items": [
                {
                    "kind": "album",
                    "album": {
                        "id": "al-1",
                        "title": "Afterlight 04",
                        "type": "ep",
                        "release_year": 2026,
                        "cover_url": "https://i1.sndcdn.com/al1.jpg",
                        "primary_artist": { "id": "ar-1", "name": "Nox & Teller" },
                        "track_count": 6,
                        "total_duration_ms": 1_200_000,
                        "star": true
                    }
                },
                {
                    "kind": "artist",
                    "artist": {
                        "id": "ar-2",
                        "name": "Vespera",
                        "country": "JP",
                        "avatar_url": "https://i1.sndcdn.com/ar2.jpg",
                        "confidence": 0.95,
                        "track_count_primary": 18,
                        "track_count_featured": 2,
                        "album_count": 3,
                        "monthly_listeners": 340_000,
                        "popularity": 0.88,
                        "tags": ["ambient"],
                        "star": true,
                        "aura_id": "sunset"
                    }
                }
            ]
        }),
        "/albums/al-1" => json!({
            "id": "al-1",
            "title": "Afterlight 04",
            "type": "ep",
            "release_year": 2026,
            "primary_artist": { "id": "ar-1", "name": "Nox & Teller", "role": "primary" },
            "artists": [{ "id": "ar-1", "name": "Nox & Teller", "role": "primary" }],
            "tracks": [
                track(701, "Album Track 1", "Ambient", false),
                track(702, "Album Preview", "Ambient", true),
                track(703, "Album Track 3", "Ambient", false),
            ]
        }),
        "/artists/ar-2/tracks" => json!({
            "collection": [
                track(801, "Vespera One", "Ambient", false),
                track(802, "Vespera Two", "Ambient", false),
            ]
        }),
        "/recommendations" => json!({
            "clusters": [
                {
                    "id": "wave",
                    "track_ids": ["201", "202"],
                    "tracks": [track(201, "Wave 1", "Ambient", false), track(202, "Wave 2", "House", false)]
                },
                {
                    "id": "fresh_drops",
                    "track_ids": ["211", "212"],
                    "tracks": [track(211, &format!("Fresh 1{suffix}"), "House", false), track(212, "Fresh 2", "House", false)]
                },
                {
                    "id": "same_vibe",
                    "track_ids": ["221", "222"],
                    "tracks": [track(221, "Vibe 1", "Ambient", false), track(222, "Vibe 2", "Ambient", false)]
                }
            ]
        }),
        "/me/likes/tracks" => json!({
            "collection": [
                track(1, "Like A1", "Ambient", false),
                track(2, "Like A2", "Ambient", false),
                track(3, "Like H1", "House", false),
            ]
        }),
        p if p.starts_with("/tracks/") && p.ends_with("/related") => json!({
            "collection": [
                track(301, &format!("Amb 1{suffix}"), "Ambient", false),
                track(302, "Amb 2", "Ambient", false),
                track(303, "Amb 3", "Ambient", true),
                track(304, "Amb 4", "Ambient", false),
                track(305, "Amb 5", "Ambient", false),
                track(401, "House 1", "House", false),
                track(402, "House 2", "House", false),
                track(403, "House 3", "House", false),
                track(404, "House 4", "House", false),
            ]
        }),
        "/search/vibe" => json!({
            "items": [
                track(601, "Techno Pulse 1", "Techno", false),
                track(602, "Techno Preview", "Techno", true),
                track(603, "Techno Pulse 2", "Techno", false),
            ],
            "status": "ready"
        }),
        "/discover/tags" => json!({
            "items": [
                { "id": "ambient", "label": "Ambient", "count": 900 },
                { "id": "techno", "label": "Techno", "count": 700 }
            ]
        }),
        "/discover/albums/feed" => json!({
            "personalized": true,
            "today": {
                "window_days": 1,
                "items": [{
                    "id": "al-1",
                    "title": format!("Afterlight 04{suffix}"),
                    "type": "ep",
                    "release_year": 2026,
                    "release_date": "2026-12-14",
                    "primary_artist": { "id": "ar-1", "name": "Nox & Teller" },
                    "track_count": 6,
                    "total_duration_ms": 1_200_000,
                    "star": true,
                    "reason": "artist"
                }]
            },
            "week": {
                "window_days": 7,
                "items": [{
                    "id": "al-2",
                    "title": "Night Shift",
                    "type": "album",
                    "release_year": 2026,
                    "release_date": "2026-12-10",
                    "primary_artist": { "id": "ar-2", "name": "Vespera" },
                    "track_count": 9,
                    "total_duration_ms": 1_900_000,
                    "star": false,
                    "reason": "taste"
                }]
            },
            "for_you": {
                "window_days": Value::Null,
                "items": [{
                    "id": "al-3",
                    "title": "Mirror Lake",
                    "type": "album",
                    "release_year": 2024,
                    "release_date": "2024-06-15",
                    "primary_artist": { "id": "ar-2", "name": "Vespera" },
                    "track_count": 11,
                    "total_duration_ms": 2_400_000,
                    "star": false,
                    "reason": "taste"
                }]
            }
        }),
        "/discover/albums" => json!({
            "items": [{
                "id": "al-1",
                "title": format!("Afterlight 04{suffix}"),
                "type": "ep",
                "release_year": 2026,
                "primary_artist": { "id": "ar-1", "name": "Nox & Teller" },
                "track_count": 6,
                "total_duration_ms": 1_200_000,
                "star": true
            }],
            "next_cursor": Value::Null
        }),
        "/discover/albums/by-year" => json!({
            "buckets": [{
                "year": 2026,
                "items": [{
                    "id": "al-1",
                    "title": format!("Afterlight 04{suffix}"),
                    "type": "ep",
                    "release_year": 2026,
                    "primary_artist": { "id": "ar-1", "name": "Nox & Teller" },
                    "track_count": 6,
                    "total_duration_ms": 1_200_000,
                    "star": true
                }]
            }]
        }),
        "/discover/artists" => json!({
            "items": [{
                "id": "ar-2",
                "name": "Vespera",
                "confidence": 0.95,
                "track_count_primary": 18,
                "track_count_featured": 2,
                "album_count": 3,
                "monthly_listeners": 340_000,
                "popularity": 0.88,
                "tags": ["ambient"],
                "star": true,
                "aura_id": "sunset"
            }],
            "next_cursor": Value::Null
        }),
        "/discover/charts" => json!({
            "window": "7d",
            "computed_at": "2026-12-21T00:00:00Z",
            "items": [
                {
                    "rank": 1,
                    "prev_rank": 3,
                    "unique_listeners": 142,
                    "capped_plays": 510,
                    "track": track(901, "Top Track One", "Ambient", false)
                },
                {
                    "rank": 2,
                    "prev_rank": Value::Null,
                    "unique_listeners": 87,
                    "capped_plays": 220,
                    "track": track(902, "Top Track New", "House", false)
                }
            ]
        }),
        "/discover/random" => json!({ "id": "ar-2" }),
        _ => json!({}),
    };
    Reply::json(200, &body.to_string())
}
