use sc_api::testing::Hit;
use serde_json::{Value, json};

pub fn stats_json(hit: &Hit, all: &[Value]) -> String {
    let period = query_param(&hit.path, "period").unwrap_or("month");
    let (unit, from, to, mult, bars): (&str, &str, &str, u64, Vec<Value>) = match period {
        "week" => (
            "day",
            "2026-11-27",
            "2026-12-03",
            1,
            (0..7)
                .map(|i| {
                    let day = if i < 4 { 27 + i } else { i - 3 };
                    let month = if i < 4 { 11 } else { 12 };
                    let plays = 14 + ((i * 7 + 3) % 19);
                    json!({ "date": format!("2026-{month:02}-{day:02}"), "plays": plays, "listenedMs": plays * 225_000 })
                })
                .collect(),
        ),
        "year" => (
            "month",
            "2026-01",
            "2026-12",
            10,
            (1..=12)
                .map(|m| {
                    let plays = 160 + ((m * 37) % 180);
                    json!({ "date": format!("2026-{m:02}"), "plays": plays, "listenedMs": plays * 220_000 })
                })
                .collect(),
        ),
        "all" => (
            "month",
            "2025-07",
            "2026-12",
            18,
            (0..18)
                .map(|i| {
                    let y = 2025 + (6 + i) / 12;
                    let m = 1 + (6 + i) % 12;
                    let plays = 140 + ((i * 53 + 17) % 210);
                    json!({ "date": format!("{y:04}-{m:02}"), "plays": plays, "listenedMs": plays * 220_000 })
                })
                .collect(),
        ),
        _ => (
            "day",
            "2026-11-04",
            "2026-12-03",
            3,
            (0..30)
                .map(|i| {
                    let day = if i < 27 { 4 + i } else { i - 26 };
                    let month = if i < 27 { 11 } else { 12 };
                    let plays = 8 + ((i * 11 + 5) % 26);
                    json!({ "date": format!("2026-{month:02}-{day:02}"), "plays": plays, "listenedMs": plays * 225_000 })
                })
                .collect(),
        ),
    };
    let top_tracks: Vec<Value> = [0, 3, 5, 6, 1, 7]
        .iter()
        .enumerate()
        .map(|(i, &idx)| {
            let tr = &all[idx % all.len()];
            let plays = (48 - i as u64 * 6) * mult;
            json!({
                "trackUrn": tr["urn"],
                "title": tr["title"],
                "artistName": tr["user"]["username"],
                "artistUrn": tr["user"]["urn"],
                "artworkUrl": tr["artwork_url"],
                "duration": tr["duration"],
                "plays": plays,
                "listenedMs": plays * 230_000,
            })
        })
        .collect();
    let top_artists: Vec<Value> = [0, 3, 5, 6, 1, 2]
        .iter()
        .enumerate()
        .map(|(i, &idx)| {
            let tr = &all[idx % all.len()];
            let plays = (64 - i as u64 * 8) * mult;
            json!({
                "artistName": tr["user"]["username"],
                "artistUrn": tr["user"]["urn"],
                "artworkUrl": tr["artwork_url"],
                "plays": plays,
                "tracks": 8 - i as u64,
                "listenedMs": plays * 230_000,
            })
        })
        .collect();
    let mut rhythm = Vec::new();
    for wd in 1..=7 {
        for hr in [9, 12, 15, 18, 20, 21, 22, 23, 0, 1] {
            let weight = if hr >= 20 || hr <= 1 { 6 } else { 2 };
            let plays = ((wd + hr) as u64 % 5 + weight) * mult;
            rhythm.push(json!({ "weekday": wd, "hour": hr, "plays": plays }));
        }
    }
    json!({
        "period": period,
        "unit": unit,
        "from": from,
        "to": to,
        "totals": {
            "plays": 182 * mult,
            "listenedMs": 41_200_000 * mult,
            "tracks": 64 * mult,
            "artists": 28 * mult
        },
        "previous": {
            "plays": 154 * mult,
            "listenedMs": 34_800_000 * mult,
            "tracks": 58 * mult,
            "artists": 25 * mult
        },
        "topTracks": top_tracks,
        "topArtists": top_artists,
        "timeline": bars,
        "rhythm": rhythm
    })
    .to_string()
}

fn query_param<'a>(path: &'a str, key: &str) -> Option<&'a str> {
    let qs = path.split_once('?')?.1;
    qs.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key).then_some(v)
    })
}
