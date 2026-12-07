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
[00:00.50]<00:00.50>Neon <00:01.00>rain <00:01.55>falls <00:02.15>across <00:02.95>the <00:03.40>quiet <00:04.10>glass<00:04.90>\n\
[00:05.50]<00:05.50>Distant <00:06.25>headlights <00:07.15>trace <00:07.80>the <00:08.25>silver <00:09.00>lane<00:09.85>\n\
[00:10.50]<00:10.50>Static <00:11.20>hums <00:11.85>inside <00:12.60>the <00:13.05>midnight <00:13.95>air<00:14.70>\n\
[00:15.50]<00:15.50>Every <00:16.15>echo <00:16.85>folds <00:17.55>into <00:18.25>the <00:18.75>dark<00:19.65>\n\
[00:20.50]<00:20.50>Cold <00:21.15>horizon <00:22.10>glowing <00:23.00>soft <00:23.60>and <00:24.10>low<00:24.85>\n\
[00:32.00]<00:32.00>Hold <00:32.60>the <00:33.05>signal <00:33.85>till <00:34.35>the <00:34.80>morning <00:35.65>breaks<00:36.50>\n\
[00:37.20]<00:37.20>Drifting <00:38.00>slowly <00:38.80>past <00:39.40>the <00:39.85>harbor <00:40.65>lights<00:41.55>\n\
[00:42.20]<00:42.20>Analog <00:43.00>pulse <00:43.75>steady <00:44.55>in <00:45.00>the <00:45.45>haze<00:46.30>\n\
[00:47.00]<00:47.00>Paper <00:47.70>shadows <00:48.55>moving <00:49.30>on <00:49.75>the <00:50.20>wall<00:51.05>\n\
[00:52.00]<00:52.00>Turn <00:52.65>the <00:53.10>dial <00:53.85>through <00:54.50>the <00:54.95>velvet <00:55.75>snow<00:56.60>\n\
[00:57.50]<00:57.50>Midnight <00:58.35>static <00:59.10>carries <00:59.95>us <01:00.55>away<01:01.40>\n\
[01:02.00]<01:02.00>Silver <01:02.75>towers <01:03.55>breathing <01:04.45>in <01:04.90>the <01:05.35>mist<01:06.15>\n\
[01:06.80]<01:06.80>Keep <01:07.45>the <01:07.90>tape <01:08.55>alive <01:09.35>until <01:10.05>the <01:10.50>dawn<01:11.40>\n\
[01:12.00]<01:12.00>Every <01:12.70>streetlamp <01:13.70>shimmers <01:14.55>in <01:15.00>the <01:15.45>blue<01:16.35>\n\
[01:17.20]<01:17.20>Crossing <01:18.00>bridges <01:18.85>under <01:19.55>amber <01:20.30>clouds<01:21.25>\n\
[01:22.00]<01:22.00>Soft <01:22.70>reflections <01:23.75>scatter <01:24.60>on <01:25.05>the <01:25.50>road<01:26.40>\n\
[01:27.20]<01:27.20>Hear <01:27.90>the <01:28.35>current <01:29.20>pulling <01:30.00>through <01:30.65>the <01:31.10>night<01:32.00>\n\
[01:39.00]<01:39.00>Quiet <01:39.75>skyline <01:40.65>waiting <01:41.50>for <01:42.00>the <01:42.45>spark<01:43.35>\n\
[01:44.00]<01:44.00>Analog <01:44.85>waves <01:45.65>rising <01:46.50>from <01:47.10>the <01:47.55>floor<01:48.50>\n\
[01:49.20]<01:49.20>Carry <01:49.95>this <01:50.55>frequency <01:51.60>beyond <01:52.45>the <01:52.90>storm<01:53.85>\n\
[01:54.50]<01:54.50>Fade <01:55.20>into <01:55.90>the <01:56.40>warmth <01:57.20>of <01:57.70>distant <01:58.65>sound<01:59.60>";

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
