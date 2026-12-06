use serde_json::{Value, json};

pub const TOTAL_FOLLOWERS: usize = 2010;
const FOLLOW_NAMES: [&str; 12] = [
    "Mira Sol",
    "Kairo",
    "Tape Deck",
    "Northwave",
    "Vesper",
    "Lumen",
    "Cloudline",
    "Sable",
    "Arcadia",
    "Nocturne",
    "Echo Vale",
    "Riven",
];
const COVERS: [&str; 5] = [
    "https://i1.sndcdn.com/artworks-nightcall-t200x200.png",
    "https://i1.sndcdn.com/artworks-acid-rain-t200x200.png",
    "https://i1.sndcdn.com/artworks-archangel-t200x200.png",
    "https://i1.sndcdn.com/artworks-resonance-t200x200.png",
    "https://i1.sndcdn.com/artworks-im-god-t200x200.png",
];

pub fn cover(idx: usize) -> &'static str {
    COVERS[idx % COVERS.len()]
}

pub fn artist_detail_json(id: &str, all: &[Value]) -> Value {
    let is_lorn = id == "12";
    let (name, country, bio, avatar, tracks_n, feat_n, albums_n) = if is_lorn {
        (
            "Lorn",
            "US",
            "Dark analog electronics, heavy sub-bass textures and nocturnal percussion. Official archive at https://scnative.dev/lorn and collaborations with @kavinsky.",
            cover(1),
            48u32,
            8u32,
            6u32,
        )
    } else if id == "empty" {
        return json!({
            "id": "empty",
            "name": "Silent Studio",
            "country": "IS",
            "bio": Value::Null,
            "avatar_url": Value::Null,
            "confidence": 0.42,
            "socials": [],
            "sc_accounts": [],
            "track_count": 0,
            "track_count_primary": 0,
            "track_count_featured": 0,
            "album_count": 0,
            "popular_tracks": [],
            "related_artists": []
        });
    } else {
        (
            "Kavinsky",
            "FR",
            "French electronic producer crafting midnight synthwave and analog cinema scores. Catalog and tour notes at https://scnative.dev/kavinsky with sessions alongside @lorn and @seba.",
            cover(0),
            64u32,
            10u32,
            10u32,
        )
    };

    let related: Vec<Value> = [
        ("12", "Lorn", "US", 0.96, 1),
        ("13", "Burial", "GB", 0.91, 2),
        ("14", "HOME", "US", 0.87, 3),
        ("15", "Clams Casino", "US", 0.82, 4),
        ("16", "SebastiAn", "FR", 0.78, 0),
        ("17", "Carpenter Brut", "FR", 0.74, 1),
        ("18", "Gesaffelstein", "FR", 0.69, 2),
        ("19", "Perturbator", "FR", 0.63, 3),
        ("20", "Daft Vault", "FR", 0.58, 4),
        ("21", "Nightshift", "DE", 0.51, 0),
    ]
    .into_iter()
    .filter(|(rid, ..)| *rid != id)
    .map(|(rid, rname, rcountry, weight, cidx)| {
        json!({
            "id": rid,
            "name": rname,
            "country": rcountry,
            "avatar_url": cover(cidx),
            "weight": weight,
        })
    })
    .collect();

    let popular: Vec<Value> = all.iter().take(6).cloned().collect();
    json!({
        "id": id,
        "name": name,
        "country": country,
        "bio": bio,
        "avatar_url": avatar,
        "confidence": 0.95,
        "socials": [
            { "kind": "instagram", "url": "https://instagram.com/kavinsky", "source": "verified", "verified": true },
            { "kind": "youtube", "url": "https://youtube.com/@kavinsky", "source": "verified", "verified": true },
            { "kind": "spotify", "url": "https://open.spotify.com/artist/kavinsky", "source": "catalog", "verified": true },
            { "kind": "bandcamp", "url": "https://kavinsky.bandcamp.com", "source": "catalog", "verified": false },
            { "kind": "musicbrainz", "url": "https://musicbrainz.org/artist/kavinsky", "source": "mb", "verified": true }
        ],
        "sc_accounts": [
            { "sc_user_id": if is_lorn { "12" } else { "11" }, "role": "main", "source": "catalog", "verified": true },
            { "sc_user_id": "7", "role": "demo", "source": "catalog", "verified": false }
        ],
        "track_count": tracks_n + feat_n,
        "track_count_primary": tracks_n,
        "track_count_featured": feat_n,
        "album_count": albums_n,
        "popular_tracks": popular,
        "related_artists": related
    })
}

pub fn artist_tracks_json(id: &str, role: &str, sort: &str, all: &[Value]) -> Value {
    if id == "empty" {
        return json!({ "collection": [] });
    }
    let count = if role == "featured" { 10 } else { 42 };
    let base_id: u64 = if id == "12" { 82_000 } else { 80_000 };
    let years = [2024u32, 2022, 2019, 2013, 2010];
    let mut items = Vec::with_capacity(count + 3);
    for i in 0..count {
        let mut tr = all[i % all.len().max(1)].clone();
        let tid = base_id + if role == "featured" { 500 } else { 0 } + i as u64;
        let year = years[i % years.len()];
        let month = (i % 11) + 1;
        let plays = if sort == "recent" {
            140_000 + ((count - i) as u64 * 9_100)
        } else {
            1_850_000u64.saturating_sub(i as u64 * 34_000)
        };
        if let Some(obj) = tr.as_object_mut() {
            obj.insert("id".into(), json!(tid));
            obj.insert("urn".into(), json!(format!("soundcloud:tracks:{tid}")));
            if i >= all.len() {
                let prefix = if role == "featured" {
                    "Midnight Feature"
                } else if id == "12" {
                    "Subharmonic Drift"
                } else {
                    "Highway Signal"
                };
                obj.insert("title".into(), json!(format!("{prefix} #{:02}", i + 1)));
            }
            obj.insert("playback_count".into(), json!(plays));
            obj.insert("likes_count".into(), json!(plays / 22 + 40));
            obj.insert(
                "enrichment".into(),
                json!({
                    "release_year": year,
                    "release_date": format!("{year}-{month:02}-14"),
                    "album": { "id": "alb-1", "title": "OutRun" }
                }),
            );
        }
        items.push(tr);
    }
    if role == "primary" {
        for (i, title) in [
            "Testarossa Overdrive (Tape)",
            "Sunset Interlude (Unreleased)",
        ]
        .into_iter()
        .enumerate()
        {
            let tid = base_id + 900 + i as u64;
            items.push(json!({
                "id": tid,
                "urn": format!("soundcloud:tracks:{tid}"),
                "title": title,
                "duration": 205_000 + (i as u64) * 18_000,
                "artwork_url": cover(i),
                "enrichment": {
                    "availability": "wanted",
                    "release_year": 2025,
                },
                "user": { "id": 11, "urn": "soundcloud:users:11", "username": "Kavinsky" }
            }));
        }
    }
    json!({ "collection": items })
}

pub fn artist_albums_json(id: &str) -> Value {
    if id == "empty" {
        return json!([]);
    }
    json!([
        { "id": "alb-1", "title": "Reborn", "type": "album", "release_year": 2022, "cover_url": cover(0), "role": "primary" },
        { "id": "alb-2", "title": "Renegade", "type": "single", "release_year": 2022, "cover_url": cover(3), "role": "primary" },
        { "id": "alb-3", "title": "OutRun", "type": "album", "release_year": 2013, "cover_url": cover(0), "role": "primary" },
        { "id": "alb-4", "title": "Odd Look", "type": "ep", "release_year": 2013, "cover_url": cover(1), "role": "primary" },
        { "id": "alb-5", "title": "Nightcall", "type": "ep", "release_year": 2010, "cover_url": cover(2), "role": "primary" },
        { "id": "alb-6", "title": "1986", "type": "ep", "release_year": 2007, "cover_url": cover(4), "role": "primary" },
        { "id": "alb-7", "title": "Teddy Boy", "type": "single", "release_year": 2006, "cover_url": cover(3), "role": "primary" },
        { "id": "alb-8", "title": "Late Drive Sessions", "type": "compilation", "release_year": Value::Null, "cover_url": cover(1), "role": "featured" }
    ])
}

pub fn artist_wave_json(id: &str, all: &[Value]) -> Value {
    if id == "empty" {
        return json!({ "clusters": [] });
    }
    let cluster = |cid: &str, start: usize, len: usize, cursor: Value| -> Value {
        let tracks: Vec<Value> = (0..len)
            .map(|i| all[(start + i) % all.len().max(1)].clone())
            .collect();
        let ids: Vec<Value> = tracks.iter().map(|t| t["id"].clone()).collect();
        json!({ "id": cid, "track_ids": ids, "tracks": tracks, "neighbors": [], "cursor": cursor })
    };
    let ntracks: Vec<Value> = (0..4)
        .map(|i| all[(1 + i) % all.len().max(1)].clone())
        .collect();
    let nids: Vec<Value> = ntracks.iter().map(|t| t["id"].clone()).collect();
    let n0 = ntracks[0]["id"].clone();
    let n1 = ntracks[1]["id"].clone();
    let n2 = ntracks[2]["id"].clone();
    let n3 = ntracks[3]["id"].clone();
    json!({
        "clusters": [
            cluster("wave", 0, 8, json!("aw-2")),
            cluster("essence", 0, 6, Value::Null),
            cluster("vibe", 2, 6, Value::Null),
            {
                "id": "neighbors",
                "track_ids": nids,
                "tracks": ntracks,
                "neighbors": [
                    { "artist_id": "12", "artist_name": "Lorn", "avatar_url": cover(1), "track_id": n0 },
                    { "artist_id": "13", "artist_name": "Burial", "avatar_url": cover(2), "track_id": n1 },
                    { "artist_id": "14", "artist_name": "HOME", "avatar_url": cover(3), "track_id": n2 },
                    { "artist_id": "15", "artist_name": "Clams Casino", "avatar_url": cover(4), "track_id": n3 }
                ],
                "cursor": Value::Null
            },
            cluster("deep", 4, 6, Value::Null)
        ]
    })
}

pub fn followers_page_json(page: usize, limit: usize) -> Value {
    let full_first = std::env::var("SCD_PREVIEW_FOLLOWERS_2000").as_deref() == Ok("1");
    let effective = if full_first && page == 0 && limit == 30 {
        TOTAL_FOLLOWERS
    } else {
        limit.max(1)
    };
    let start = page.saturating_mul(effective).min(TOTAL_FOLLOWERS);
    let end = (start + effective).min(TOTAL_FOLLOWERS);
    let mut items = Vec::with_capacity(end - start);
    for i in start..end {
        let name = FOLLOW_NAMES[i % FOLLOW_NAMES.len()];
        let uid = 20_000 + i as u64;
        items.push(json!({
            "id": uid,
            "urn": format!("soundcloud:users:{uid}"),
            "username": format!("{name} {:04}", i + 1),
            "avatar_url": cover(i),
            "followers_count": 40 + ((i as u32 * 37) % 14_000),
            "track_count": (i as u32 * 3) % 85,
        }));
    }
    json!({
        "collection": items,
        "has_more": end < TOTAL_FOLLOWERS,
        "total": TOTAL_FOLLOWERS
    })
}
