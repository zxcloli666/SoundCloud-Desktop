use serde_json::{Value, json};

pub const TOTAL_COMMENTS: usize = 2000;

pub const COMMENT_BODIES: [&str; 10] = [
    "That transition at 0:32 hits every single time",
    "Analog pads floating over the bassline at 1:08",
    "Late night highway energy from start to finish",
    "The snare reverb at 1:42 is pure cinema",
    "Listening on headphones with the city lights outside",
    "Wait for the synth swell around 2:05",
    "Cleanest mix on the whole tape",
    "Found this through the similar wave and stayed for hours",
    "Zero skips when this drops in the queue",
    "Still sounds fresh at 0:54 every replay",
];

pub const COMMENTERS: [(&str, &str); 8] = [
    ("Mira Sol", "nightcall"),
    ("Luma Vale", "acid-rain"),
    ("Kairo Lane", "archangel"),
    ("Nora Wave", "resonance"),
    ("Sable Dusk", "im-god"),
    ("Vesper Glow", "nightcall"),
    ("Taro Echo", "resonance"),
    ("Hana Drift", "acid-rain"),
];

pub const SYNTH_LYRICS: &str = "\
[00:00.50] Neon rain falls across the quiet glass\n\
[00:05.50] Distant headlights trace the silver lane\n\
[00:10.50] Static hums inside the midnight air\n\
[00:15.50] Every echo folds into the dark\n\
[00:20.50] Cold horizon glowing soft and low\n\
[00:25.50] Footsteps fading on the empty bridge\n\
[00:30.50] Hold the signal till the morning breaks\n\
[00:35.50] Drifting slowly past the harbor lights\n\
[00:40.50] Analog pulse steady in the haze\n\
[00:45.50] Paper shadows moving on the wall\n\
[00:50.50] Turn the dial through the velvet snow\n\
[00:55.50] Midnight static carries us away\n\
[01:00.50] Silver towers breathing in the mist\n\
[01:05.50] Keep the tape alive until the dawn\n\
[01:10.50] Every streetlamp shimmers in the blue\n\
[01:15.50] Crossing bridges under amber clouds\n\
[01:20.50] Soft reflections scatter on the road\n\
[01:25.50] Hear the current pulling through the night\n\
[01:30.50] Quiet skyline waiting for the spark\n\
[01:35.50] Analog waves rising from the floor\n\
[01:40.50] Carry this frequency beyond the storm\n\
[01:45.50] Fade into the warmth of distant sound";

pub fn cover(slug: &str) -> String {
    format!("https://i1.sndcdn.com/artworks-{slug}-t200x200.png")
}

pub fn hero_track_json(all: &[Value], locked: bool, video_url: Option<String>) -> Value {
    let mut base = all.first().cloned().unwrap_or_else(
        || json!({ "id": 101, "urn": "soundcloud:tracks:101", "title": "Nightcall" }),
    );
    let video = video_url
        .map(|url| json!([{ "kind": "loop", "url": url, "offsetMs": 0, "loop": true }]))
        .unwrap_or(Value::Null);
    if let Some(obj) = base.as_object_mut() {
        obj.insert("id".into(), json!(if locked { 106 } else { 101 }));
        obj.insert(
            "urn".into(),
            json!(if locked {
                "soundcloud:tracks:106"
            } else {
                "soundcloud:tracks:101"
            }),
        );
        obj.insert(
            "title".into(),
            json!(if locked {
                "Kavinsky - Nightcall (Preview)"
            } else {
                "Kavinsky - Nightcall"
            }),
        );
        obj.insert("genre".into(), json!("Synthwave"));
        obj.insert("release_year".into(), json!(2025));
        obj.insert("release_date".into(), json!("2025-04-18"));
        obj.insert("language".into(), json!("en"));
        obj.insert("duration".into(), json!(258_000));
        obj.insert("full_duration".into(), json!(258_000));
        obj.insert("playback_count".into(), json!(1_420_800));
        obj.insert("favoritings_count".into(), json!(2_140));
        obj.insert("likes_count".into(), json!(2_140));
        obj.insert("reposts_count".into(), json!(418));
        obj.insert("comment_count".into(), json!(TOTAL_COMMENTS));
        obj.insert(
            "permalink_url".into(),
            json!("https://soundcloud.com/kavinsky/nightcall"),
        );
        obj.insert(
            "tag_list".into(),
            json!("\"night drive\" synthwave analog outrun midnight"),
        );
        obj.insert(
            "description".into(),
            json!("Recorded through vintage tape delays. Intro swell enters at 0:32, lead arpeggio locks in at 1:18, final chorus lifts at 2:04."),
        );
        obj.insert(
            "publisher_metadata".into(),
            json!({ "isrc": "FR-SCD-25-00101" }),
        );
        obj.insert(
            "_scd_meta".into(),
            json!({
                "storage_state": "ok",
                "storage_quality": "hq",
                "index_state": "indexed",
                "enrich_state": "done"
            }),
        );
        obj.insert("videos".into(), video);
        obj.insert(
            "user".into(),
            json!({
                "id": 11,
                "urn": "soundcloud:users:11",
                "username": "Kavinsky",
                "avatar_url": cover("nightcall"),
                "followers_count": 84_200,
                "track_count": 24
            }),
        );
        obj.insert(
            "enrichment".into(),
            json!({
                "state": "enriched",
                "confidence": 0.98,
                "upload_kind": "official",
                "primary_artist": {
                    "id": "11",
                    "name": "Kavinsky",
                    "avatar_url": cover("nightcall")
                },
                "participants": [
                    { "artist": { "id": "12", "name": "Lovefoxxx" }, "role": "featured" },
                    { "artist": { "id": "13", "name": "Guy-Manuel" }, "role": "producer" }
                ],
                "album": {
                    "id": "alb-outrun",
                    "title": "OutRun",
                    "year": 2013
                }
            }),
        );
        if locked {
            obj.insert("policy".into(), json!("SNIP"));
            obj.insert("access".into(), json!("preview"));
        }
    }
    base
}

pub fn moments_json() -> String {
    json!({
        "moments": [
            { "second": 32, "total": 7, "own": null, "counts": [{ "valueUrn": "sc:interactiontypevalue:1f525", "count": 7, "emoji": "\u{1F525}" }] },
            { "second": 68, "total": 3, "own": "sc:interactiontypevalue:1f97a", "counts": [{ "valueUrn": "sc:interactiontypevalue:1f97a", "count": 3, "emoji": "\u{1F97A}" }] },
            { "second": 108, "total": 12, "own": "sc:interactiontypevalue:1f525", "counts": [{ "valueUrn": "sc:interactiontypevalue:1f525", "count": 12, "emoji": "\u{1F525}" }] },
            { "second": 162, "total": 2, "own": null, "counts": [{ "valueUrn": "sc:interactiontypevalue:1f44f", "count": 2, "emoji": "\u{1F44F}" }] },
            { "second": 212, "total": 4, "own": null, "counts": [{ "valueUrn": "sc:interactiontypevalue:1f525", "count": 4, "emoji": "\u{1F525}" }] }
        ]
    })
    .to_string()
}

pub fn favoriters_json() -> String {
    let items: Vec<Value> = COMMENTERS
        .iter()
        .enumerate()
        .map(|(i, (name, slug))| {
            json!({
                "id": 400 + i,
                "urn": format!("soundcloud:users:{}", 400 + i),
                "username": name,
                "avatar_url": cover(slug)
            })
        })
        .collect();
    json!({ "collection": items, "has_more": false }).to_string()
}

pub fn similar_json(all: &[Value]) -> String {
    let slice = |idxs: &[usize]| -> (Vec<Value>, Vec<Value>) {
        let tracks: Vec<Value> = idxs.iter().filter_map(|&i| all.get(i).cloned()).collect();
        let ids: Vec<Value> = tracks.iter().map(|t| t["id"].clone()).collect();
        (ids, tracks)
    };
    let (w_ids, w_tr) = slice(&[1, 2, 3, 4, 5, 6]);
    let (sa_ids, sa_tr) = slice(&[0, 3, 7, 8]);
    let (sv_ids, sv_tr) = slice(&[2, 4, 9, 10, 11]);
    let (fw_ids, fw_tr) = slice(&[1, 2, 3, 4]);
    let (fa_ids, fa_tr) = slice(&[4, 5, 6, 7, 8, 9]);
    let neighbors: Vec<Value> = fw_tr
        .iter()
        .map(|t| {
            json!({
                "artist_id": t["user"]["id"].to_string(),
                "artist_name": t["user"]["username"],
                "avatar_url": t["artwork_url"],
                "track_id": t["id"]
            })
        })
        .collect();
    json!({
        "clusters": [
            { "id": "wave", "track_ids": w_ids, "tracks": w_tr },
            { "id": "same_artist", "track_ids": sa_ids, "tracks": sa_tr },
            { "id": "same_vibe", "track_ids": sv_ids, "tracks": sv_tr },
            { "id": "featured_with", "track_ids": fw_ids, "tracks": fw_tr, "neighbors": neighbors },
            { "id": "fans_also", "track_ids": fa_ids, "tracks": fa_tr }
        ]
    })
    .to_string()
}
