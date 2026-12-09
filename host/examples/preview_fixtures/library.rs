use sc_api::testing::{Hit, Reply};
use serde_json::{Value, json};

use super::stats::stats_json;

pub const NO_ARTWORK_PLAYLIST: u64 = 503;

const GENRES: [&str; 7] = [
    "Synthwave",
    "Electronic",
    "Ambient",
    "House",
    "Downtempo",
    "Indie",
    "Lo-Fi",
];

const ADJ: [&str; 16] = [
    "Velvet", "Midnight", "Glass", "Static", "Solar", "Neon", "Quiet", "Drifting", "Analog",
    "Warm", "Fading", "Silver", "Hollow", "Distant", "Amber", "Deep",
];

const NOUN: [&str; 16] = [
    "Horizon", "Signal", "Pulse", "Transit", "Echo", "Current", "Mirror", "Corridor", "Tide",
    "Memory", "Circuit", "Skyline", "Harbor", "Motion", "Cascade", "Drift",
];

const SYNTH_ARTISTS: [&str; 12] = [
    "Nightshift",
    "Kairo",
    "Mono Harbor",
    "Northwave",
    "Lumen",
    "Tape Deck",
    "Vesper",
    "Cloudline",
    "Sable",
    "Arcadia",
    "Solis",
    "Halcyon",
];

pub fn genre_for(index: usize) -> &'static str {
    let weighted = [0, 0, 0, 1, 1, 1, 2, 2, 3, 3, 4, 5, 6];
    GENRES[weighted[index % weighted.len()]]
}

pub fn attach_genres(tracks: &mut [Value]) {
    for (idx, tr) in tracks.iter_mut().enumerate() {
        if let Some(obj) = tr.as_object_mut() {
            obj.entry("genre").or_insert_with(|| json!(genre_for(idx)));
            let plays = obj
                .get("playback_count")
                .and_then(Value::as_u64)
                .unwrap_or(1_200_000 + (idx as u64) * 145_000);
            obj.entry("playback_count").or_insert_with(|| json!(plays));
            obj.entry("likes_count")
                .or_insert_with(|| json!(plays / 18 + 420));
            obj.entry("reposts_count")
                .or_insert_with(|| json!(plays / 95 + 40));
            obj.entry("created_at")
                .or_insert_with(|| json!(format!("2026-11-{:02}T14:00:00Z", 28 - (idx % 25))));
        }
    }
}

pub fn answer_library(hit: &Hit, all: &[Value]) -> Option<Reply> {
    let path = hit.path.split('?').next().unwrap_or("");
    match path {
        "/me/likes/tracks" => Some(Reply::json(200, &likes_2000_json(all))),
        "/me/playlists" => Some(Reply::json(200, &my_playlists_json(all))),
        "/me/likes/playlists" => Some(Reply::json(200, &liked_playlists_json(all))),
        "/dislikes" => Some(Reply::json(200, &dislikes_json(all))),
        "/superlikes/quota" => Some(Reply::json(200, r#"{"used":6,"limit":null}"#)),
        "/history" if hit.method == "DELETE" => Some(Reply::json(200, "{}")),
        "/history" => Some(Reply::json(200, &history_json(all))),
        "/history/stats" => Some(Reply::json(200, &stats_json(hit, all))),
        "/me/likes/tracks/order" | "/superlikes/order" => Some(Reply::json(200, r#"{"ok":true}"#)),
        p if p.starts_with("/playlists/") && p.ends_with("/tracks") => {
            Some(Reply::json(200, &playlist_tracks_json(p, all)))
        }
        _ => None,
    }
}

fn likes_2000_json(all: &[Value]) -> String {
    let mut items = Vec::with_capacity(2000);
    items.extend(all.iter().cloned());
    let base_len = all.len().max(1);
    for i in all.len()..2000 {
        let id = 10_000 + i as u64;
        let tpl = &all[i % base_len];
        let a = ADJ[i % ADJ.len()];
        let n = NOUN[(i / ADJ.len()) % NOUN.len()];
        let artist = SYNTH_ARTISTS[i % SYNTH_ARTISTS.len()];
        let num = (i / (ADJ.len() * NOUN.len())) + 1;
        let title = format!("{a} {n} {num:02}");
        let plays = 18_000 + ((i as u64 * 7919) % 4_800_000);
        let duration = 155_000 + ((i as u64 * 1733) % 190_000);
        let day = 1 + (i % 28);
        let month = 1 + ((i / 28) % 11);
        items.push(json!({
            "id": id,
            "urn": format!("soundcloud:tracks:{id}"),
            "title": format!("{artist} - {title}"),
            "genre": genre_for(i),
            "duration": duration,
            "playback_count": plays,
            "likes_count": plays / 16 + 120,
            "reposts_count": plays / 85 + 15,
            "created_at": format!("2025-{month:02}-{day:02}T12:00:00Z"),
            "artwork_url": tpl["artwork_url"],
            "waveform_url": tpl["waveform_url"],
            "permalink_url": format!("https://soundcloud.com/preview/track-{id}"),
            "user": {
                "id": 500 + (i % SYNTH_ARTISTS.len()),
                "urn": format!("soundcloud:users:{}", 500 + (i % SYNTH_ARTISTS.len())),
                "username": artist,
                "avatar_url": tpl["artwork_url"],
            }
        }));
    }
    json!({ "collection": items, "has_more": false }).to_string()
}

fn my_playlists_json(all: &[Value]) -> String {
    let rows = [
        (501u64, "Night Drive", 0usize, 24u32, "Synthwave", "public"),
        (502, "Studio Warmup", 4, 18, "Electronic", "public"),
        (503, "Late Rain Session", 6, 31, "Ambient", "private"),
        (504, "Analog Sketches", 10, 15, "Downtempo", "public"),
    ];
    let items: Vec<Value> = rows
        .iter()
        .map(|&(id, title, idx, count, genre, sharing)| {
            let tr = &all[idx % all.len()];
            json!({
                "id": id,
                "urn": format!("soundcloud:playlists:{id}"),
                "title": title,
                "genre": genre,
                "artwork_url": (id != NO_ARTWORK_PLAYLIST).then(|| tr["artwork_url"].clone()),
                "track_count": count,
                "likes_count": 48 + idx * 17,
                "sharing": sharing,
                "user": { "id": 7, "urn": "soundcloud:users:7", "username": "loli" }
            })
        })
        .collect();
    json!({ "collection": items, "has_more": false }).to_string()
}

fn liked_playlists_json(all: &[Value]) -> String {
    let rows = [
        (601u64, "After Hours", 1usize, 18u32, "Synthwave", None),
        (602, "Analog Fog", 2, 31, "Ambient", None),
        (603, "Neon Highway", 3, 15, "Electronic", None),
        (604, "Deep Focus", 5, 42, "Downtempo", None),
        (605, "OutRun LP", 0, 13, "Synthwave", Some("album")),
        (606, "Midnight EP", 7, 5, "Electronic", Some("ep")),
        (607, "Rain Drift", 8, 2, "Ambient", Some("single")),
        (608, "Nocturne Tape", 12, 16, "House", Some("compilation")),
    ];
    let items: Vec<Value> = rows
        .iter()
        .map(|&(id, title, idx, count, genre, ptype)| {
            let tr = &all[idx % all.len()];
            json!({
                "id": id,
                "urn": format!("soundcloud:playlists:{id}"),
                "title": title,
                "genre": genre,
                "playlist_type": ptype,
                "artwork_url": tr["artwork_url"],
                "track_count": count,
                "likes_count": 120 + idx * 43,
                "sharing": "public",
                "user": tr["user"],
            })
        })
        .collect();
    json!({ "collection": items, "has_more": false }).to_string()
}

fn playlist_tracks_json(path: &str, all: &[Value]) -> String {
    let seed = path
        .bytes()
        .fold(0usize, |acc, b| acc.wrapping_add(usize::from(b)));
    let items: Vec<Value> = (0..6)
        .map(|i| all[(seed + i * 3) % all.len()].clone())
        .collect();
    json!({ "collection": items, "has_more": false }).to_string()
}

fn dislikes_json(all: &[Value]) -> String {
    let items: Vec<Value> = [22, 23, 24, 25, 26, 27]
        .iter()
        .filter_map(|&i| all.get(i).cloned())
        .collect();
    json!({ "collection": items, "next_href": Value::Null }).to_string()
}

fn history_json(all: &[Value]) -> String {
    let dates = [
        "2026-12-03T08:45:00Z",
        "2026-12-03T08:20:00Z",
        "2026-12-03T07:50:00Z",
        "2026-12-03T07:10:00Z",
        "2026-12-02T22:30:00Z",
        "2026-12-02T21:15:00Z",
        "2026-12-02T19:40:00Z",
        "2026-12-01T23:05:00Z",
        "2026-12-01T20:10:00Z",
        "2026-11-30T18:22:00Z",
        "2026-11-29T16:40:00Z",
        "2026-11-28T15:00:00Z",
    ];
    let pick_idx = [0, 1, 2, 3, 4, 15, 16, 17, 18, 19, 20, 21];
    let items: Vec<Value> = pick_idx
        .iter()
        .zip(dates.iter())
        .enumerate()
        .map(|(i, (&idx, &at))| {
            let tr = &all[idx % all.len()];
            json!({
                "id": format!("hist-{i}"),
                "trackUrn": tr["urn"],
                "title": tr["title"],
                "artistName": tr["user"]["username"],
                "artistUrn": tr["user"]["urn"],
                "artworkUrl": tr["artwork_url"],
                "duration": tr["duration"],
                "playedAt": at,
            })
        })
        .collect();
    json!({ "collection": items, "hasMore": false }).to_string()
}
