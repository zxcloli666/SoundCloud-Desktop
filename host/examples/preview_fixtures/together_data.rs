use std::time::{SystemTime, UNIX_EPOCH};

use sc_api::testing::Gate;
use serde_json::{Value, json};

const PRESETS: &[&str] = &[
    "aurora",
    "vinyl",
    "sunset-clouds",
    "ocean-rays",
    "dunes",
    "misty-forest",
    "snow-lamp",
    "pastel-lake",
    "peach-clouds",
    "candy-sky",
];

const HOSTS: &[(&str, &str, &str, &str, &str)] = &[
    (
        "Mika",
        "Midnight Drive",
        "Nightcall",
        "Kavinsky",
        "nightcall",
    ),
    ("Sora", "Deep Rain", "Acid Rain", "Lorn", "acid-rain"),
    ("Kira", "Late Garage", "Archangel", "Burial", "archangel"),
    ("Ren", "Synth Highway", "Resonance", "HOME", "resonance"),
    ("Yuki", "Cloud Session", "I'm God", "Clams Casino", "im-god"),
    ("Hana", "Velvet Tape", "Nightcall", "Kavinsky", "nightcall"),
    ("Taro", "Subway Echoes", "Acid Rain", "Lorn", "acid-rain"),
    ("Aoi", "Neon Pier", "Resonance", "HOME", "resonance"),
];

pub struct RoomMock {
    pub code: String,
    pub host_id: String,
    pub public: bool,
    pub title: String,
    pub version: u64,
    pub backdrop_preset: Option<String>,
    pub members: Vec<Value>,
    pub online: Vec<String>,
    pub track_idx: usize,
    pub playing: bool,
    pub position_ms: u64,
    pub playback_at: i64,
    pub poll_gate: Gate,
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(1_796_000_000_000)
}

pub fn cover(slug: &str) -> String {
    format!("https://i1.sndcdn.com/artworks-{slug}-t200x200.png")
}

pub fn room_track(idx: usize) -> Value {
    let tracks = super::tracks();
    tracks[idx % tracks.len()].clone()
}

pub fn default_host_room() -> RoomMock {
    let now = now_ms();
    let urn = room_track(0)["urn"].as_str().unwrap_or("").to_owned();
    RoomMock {
        code: "N7K4MX".to_owned(),
        host_id: "7".to_owned(),
        public: true,
        title: "Midnight Synth Session".to_owned(),
        version: 1,
        backdrop_preset: Some("aurora".to_owned()),
        members: vec![
            json!({ "userId": "7", "name": "loli", "avatarUrl": cover("nightcall"), "joinedAt": now - 120_000, "readyUrn": urn }),
            json!({ "userId": "41", "name": "Mika", "avatarUrl": cover("acid-rain"), "joinedAt": now - 90_000, "readyUrn": urn }),
            json!({ "userId": "42", "name": "Sora", "avatarUrl": cover("resonance"), "joinedAt": now - 60_000, "readyUrn": urn }),
            json!({ "userId": "43", "name": "Kira", "avatarUrl": cover("archangel"), "joinedAt": now - 30_000 }),
        ],
        online: vec!["7".to_owned(), "41".to_owned(), "42".to_owned()],
        track_idx: 0,
        playing: true,
        position_ms: 42_000,
        playback_at: now,
        poll_gate: Gate::closed(),
    }
}

pub fn guest_room(code: &str, host_id: &str, host_name: &str) -> RoomMock {
    let now = now_ms();
    let urn = room_track(0)["urn"].as_str().unwrap_or("").to_owned();
    RoomMock {
        code: code.to_owned(),
        host_id: host_id.to_owned(),
        public: true,
        title: format!("{host_name}'s Session"),
        version: 2,
        backdrop_preset: Some("sunset-clouds".to_owned()),
        members: vec![
            json!({ "userId": host_id, "name": host_name, "avatarUrl": cover("acid-rain"), "joinedAt": now - 120_000, "readyUrn": urn }),
            json!({ "userId": "7", "name": "loli", "avatarUrl": cover("nightcall"), "joinedAt": now - 5_000, "readyUrn": urn }),
            json!({ "userId": "51", "name": "Ren", "avatarUrl": cover("resonance"), "joinedAt": now - 40_000, "readyUrn": urn }),
        ],
        online: vec![host_id.to_owned(), "7".to_owned(), "51".to_owned()],
        track_idx: 0,
        playing: true,
        position_ms: 25_000,
        playback_at: now,
        poll_gate: Gate::closed(),
    }
}

pub fn render_room(room: &RoomMock) -> String {
    let track = room_track(room.track_idx);
    let track_urn = track["urn"].as_str().unwrap_or("");
    let backdrop = room
        .backdrop_preset
        .as_ref()
        .map(|id| json!({ "kind": "preset", "id": id }));
    json!({
        "code": room.code,
        "hostId": room.host_id,
        "version": room.version,
        "createdAt": now_ms() - 180_000,
        "members": room.members,
        "playback": {
            "status": if room.playing { "playing" } else { "paused" },
            "track": track,
            "trackUrn": track_urn,
            "positionMs": room.position_ms,
            "at": room.playback_at,
            "rate": 1.0,
            "crossfadeSec": 0
        },
        "public": room.public,
        "title": room.title,
        "chatEnabled": true,
        "moderators": ["41"],
        "muted": [],
        "slowModeS": 0,
        "links": true,
        "perks": { "starHost": true, "capacity": 25, "modsMax": 8 },
        "roomImages": "mods",
        "backdrop": backdrop,
        "online": room.online,
        "serverNow": now_ms()
    })
    .to_string()
}

pub fn open_rooms_json() -> String {
    let base_time = now_ms();
    let rooms: Vec<Value> = (0..40)
        .map(|i| {
            let (host, title, track_title, artist, slug) = HOSTS[i % HOSTS.len()];
            let star = i % 3 == 0;
            let capacity = if star { 25 } else { 10 };
            let full = i % 7 == 6;
            let listeners = if full {
                capacity
            } else {
                ((39 - i) % (capacity - 1)) + 1
            };
            let backdrop = if star {
                json!({ "kind": "preset", "id": PRESETS[i % PRESETS.len()] })
            } else {
                Value::Null
            };
            let custom_cover = if i % 4 == 0 {
                json!({ "url": cover(slug), "accent": i % 8 })
            } else {
                Value::Null
            };
            json!({
                "hostId": format!("{}", 200 + i),
                "title": if i < 8 { title.to_owned() } else { format!("{title} #{i}") },
                "hostName": if i < 8 { host.to_owned() } else { format!("{host}{i}") },
                "hostAvatarUrl": cover(slug),
                "status": "playing",
                "track": {
                    "title": track_title,
                    "artist": artist,
                    "artworkUrl": cover(slug),
                },
                "listeners": listeners,
                "capacity": capacity,
                "full": full,
                "starHost": star,
                "cover": custom_cover,
                "backdrop": backdrop,
                "createdAt": base_time - (i as i64) * 60_000,
            })
        })
        .collect();
    json!({ "collection": rooms }).to_string()
}
