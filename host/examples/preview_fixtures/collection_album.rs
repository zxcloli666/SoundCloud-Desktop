use sc_api::testing::Reply;
use serde_json::{Value, json};

use super::library::NO_ARTWORK_PLAYLIST;

pub fn answer_user(all: &[Value]) -> Reply {
    let cover = all.first().and_then(|t| t["artwork_url"].as_str());
    Reply::json(
        200,
        &json!({
            "id": 7,
            "urn": "soundcloud:users:7",
            "username": "loli",
            "avatar_url": cover,
            "followers_count": 4_280,
            "track_count": 36
        })
        .to_string(),
    )
}

pub fn answer_user_playlists(all: &[Value], title: &str, count: u32, sharing: &str) -> Reply {
    let rows = [
        (501u64, title, 0usize, count, sharing),
        (502, "Studio Warmup", 4, 18, "public"),
        (503, "Late Rain Session", 6, 31, "private"),
        (504, "Analog Sketches", 10, 15, "public"),
    ];
    let items: Vec<Value> = rows
        .iter()
        .map(|&(id, title, idx, count, sharing)| {
            let tr = &all[idx % all.len().max(1)];
            json!({
                "id": id,
                "urn": format!("soundcloud:playlists:{id}"),
                "title": title,
                "artwork_url": (id != NO_ARTWORK_PLAYLIST).then(|| tr["artwork_url"].clone()),
                "track_count": count,
                "sharing": sharing,
                "user": { "id": 7, "urn": "soundcloud:users:7", "username": "loli" }
            })
        })
        .collect();
    Reply::json(
        200,
        &json!({ "collection": items, "has_more": false }).to_string(),
    )
}

pub fn album_outrun_json(all: &[Value]) -> String {
    let cover = all.first().and_then(|t| t["artwork_url"].as_str());
    let av2 = all.get(1).and_then(|t| t["artwork_url"].as_str());
    let av3 = all.get(2).and_then(|t| t["artwork_url"].as_str());
    let mut tracks: Vec<Value> = (0..10)
        .map(|i| {
            let mut tr = all[i % all.len().max(1)].clone();
            if let Some(o) = tr.as_object_mut() {
                let id = 70_001 + i as u64;
                o.insert("id".into(), json!(id));
                o.insert("urn".into(), json!(format!("soundcloud:tracks:{id}")));
                o.insert("album_id".into(), json!("alb-1"));
            }
            tr
        })
        .collect();
    for (i, title) in ["Grand Canyon (Intro)", "Endless Highway (Bonus)"]
        .into_iter()
        .enumerate()
    {
        let id = 70_101 + i as u64;
        tracks.push(json!({
            "id": id,
            "urn": format!("soundcloud:tracks:{id}"),
            "title": title,
            "duration": 196_000 + (i as u64) * 24_000,
            "artwork_url": cover,
            "enrichment": { "availability": "wanted" },
            "user": { "id": 11, "urn": "soundcloud:users:11", "username": "Kavinsky" }
        }));
    }
    json!({
        "id": "alb-1",
        "title": "OutRun",
        "type": "album",
        "release_year": 2013,
        "cover_url": cover,
        "confidence": 0.96,
        "sc_playlist_urn": "soundcloud:playlists:605",
        "primary_artist": {
            "id": "11",
            "name": "Kavinsky",
            "role": "primary",
            "avatar_url": cover
        },
        "artists": [
            { "id": "11", "name": "Kavinsky", "role": "primary", "avatar_url": cover },
            { "id": "12", "name": "Lovefoxxx", "role": "featured", "avatar_url": av2 },
            { "id": "13", "name": "Guy-Manuel", "role": "producer", "avatar_url": av3 },
            { "id": "14", "name": "SebastiAn", "role": "producer", "avatar_url": cover }
        ],
        "tracks": tracks
    })
    .to_string()
}
