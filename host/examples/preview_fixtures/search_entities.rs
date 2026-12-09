use serde_json::{Value, json};

const DEFAULT_AVATAR: &str = "https://a1.sndcdn.com/images/default_avatar_large.png";
const GONE_AVATAR: &str = "https://i1.sndcdn.com/avatars-000000000000-gone00-large.jpg";

pub fn artists_json(all: &[Value]) -> String {
    let rows = [
        ("11", "Kavinsky", 0usize, 18u32, 3u32, 1_850_000u64, true),
        ("17", "The Midnight", 6, 44, 6, 1_420_000, true),
        ("21", "Neon Tide", 1, 9, 1, 120_000, false),
        ("16", "Timecop1983", 5, 31, 4, 890_000, false),
        ("22", "Glass Harbor", 2, 7, 1, 64_000, false),
    ];
    let items: Vec<Value> = rows
        .iter()
        .map(|&(id, name, idx, tracks, albums, listeners, star)| {
            let tr = &all[idx % all.len().max(1)];
            let avatar = match id {
                "21" => json!(DEFAULT_AVATAR),
                "22" => json!(GONE_AVATAR),
                _ => tr["artwork_url"].clone(),
            };
            json!({
                "id": id,
                "name": name,
                "avatar_url": avatar,
                "confidence": 0.98,
                "track_count_primary": tracks,
                "track_count_featured": 4,
                "album_count": albums,
                "monthly_listeners": listeners,
                "trending": 1.0,
                "popularity": 9.2,
                "tags": ["synthwave"],
                "star": star,
            })
        })
        .collect();
    json!({ "collection": items, "has_more": false }).to_string()
}

pub fn users_json(all: &[Value]) -> String {
    let items: Vec<Value> = [1usize, 2]
        .iter()
        .map(|&idx| {
            let tr = &all[idx % all.len().max(1)];
            let mut user = tr["user"].clone();
            if let Some(obj) = user.as_object_mut() {
                obj.entry("avatar_url").or_insert(tr["artwork_url"].clone());
                obj.entry("followers_count")
                    .or_insert(json!(96_000 + idx * 18_000));
            }
            user
        })
        .collect();
    json!({ "collection": items, "has_more": false }).to_string()
}

pub fn playlists_json(all: &[Value]) -> String {
    let rows = [
        (501u64, "Night Drive", 0usize, 24u32),
        (601, "After Hours", 1, 18),
        (602, "Analog Fog", 2, 31),
        (603, "Neon Highway", 3, 15),
        (604, "Deep Focus", 5, 42),
        (608, "Nocturne Tape", 12, 16),
    ];
    let items: Vec<Value> = rows
        .iter()
        .map(|&(id, title, idx, count)| {
            let tr = &all[idx % all.len().max(1)];
            json!({
                "id": id,
                "urn": format!("soundcloud:playlists:{id}"),
                "title": title,
                "artwork_url": tr["artwork_url"],
                "track_count": count,
                "likes_count": 140 + idx * 35,
                "sharing": "public",
                "user": tr["user"],
            })
        })
        .collect();
    json!({ "collection": items, "has_more": false }).to_string()
}

pub fn albums_json(all: &[Value]) -> String {
    let rows = [
        (
            "alb-1", "OutRun", "album", 2013u32, "11", "Kavinsky", 0usize, 13u32,
        ),
        (
            "alb-2",
            "Endless Summer",
            "album",
            2016,
            "17",
            "The Midnight",
            6,
            12,
        ),
        ("alb-3", "Atlas", "album", 2016, "18", "FM-84", 7, 11),
        ("alb-4", "Awake", "ep", 2014, "20", "Tycho", 9, 8),
    ];
    let items: Vec<Value> = rows
        .iter()
        .map(|&(id, title, kind, year, aid, aname, idx, count)| {
            let tr = &all[idx % all.len().max(1)];
            json!({
                "id": id,
                "title": title,
                "type": kind,
                "release_year": year,
                "cover_url": tr["artwork_url"],
                "confidence": 0.96,
                "primary_artist": { "id": aid, "name": aname },
                "track_count": count,
                "total_duration_ms": u64::from(count) * 235_000,
                "popularity": 8.8,
                "star": false,
            })
        })
        .collect();
    json!({ "collection": items, "has_more": false }).to_string()
}

pub fn album_detail_json(path: &str, all: &[Value]) -> String {
    let id = path.trim_start_matches("/albums/");
    let items: Vec<Value> = (0..6)
        .map(|i| all[(i * 2) % all.len().max(1)].clone())
        .collect();
    json!({ "id": id, "title": "OutRun", "type": "album", "tracks": items }).to_string()
}
