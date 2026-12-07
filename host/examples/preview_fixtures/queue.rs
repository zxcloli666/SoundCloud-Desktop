use sc_app::App;
use serde_json::{Value, json};

use super::library::genre_for;

const ADJ: [&str; 12] = [
    "Midnight", "Velvet", "Solar", "Neon", "Silver", "Analog", "Quiet", "Distant", "Amber",
    "Hollow", "Glass", "Static",
];

const NOUN: [&str; 12] = [
    "Drift", "Signal", "Pulse", "Transit", "Echo", "Horizon", "Mirror", "Current", "Tide",
    "Skyline", "Harbor", "Motion",
];

const ARTISTS: [&str; 8] = [
    "Kavinsky",
    "Lorn",
    "Burial",
    "HOME",
    "Clams Casino",
    "Nightshift",
    "Vesper",
    "Halcyon",
];

pub fn env_count() -> Option<usize> {
    std::env::var("SCD_PREVIEW_QUEUE_COUNT")
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
        .filter(|&n| n > 0)
}

pub fn rich_mode() -> bool {
    std::env::var("SCD_PREVIEW_QUEUE_RICH").ok().as_deref() == Some("1")
}

pub fn build_tracks(base: &[Value], total: usize) -> Vec<Value> {
    let mut out = Vec::with_capacity(total);
    let base_len = base.len().max(1);
    for i in 0..total {
        if i < base.len() {
            out.push(base[i].clone());
            continue;
        }
        let id = 20_000 + i as u64;
        let tpl = &base[i % base_len];
        let a = ADJ[i % ADJ.len()];
        let n = NOUN[(i / ADJ.len()) % NOUN.len()];
        let artist = ARTISTS[i % ARTISTS.len()];
        let num = (i / (ADJ.len() * NOUN.len())) + 1;
        out.push(json!({
            "id": id,
            "urn": format!("soundcloud:tracks:{id}"),
            "title": format!("{artist} - {a} {n} {num:02}"),
            "genre": genre_for(i),
            "duration": 165_000 + ((i as u64 * 1733) % 140_000),
            "playback_count": 32_000 + ((i as u64 * 4999) % 1_200_000),
            "likes_count": 1_100 + ((i as u64 * 131) % 30_000),
            "artwork_url": tpl["artwork_url"],
            "waveform_url": tpl["waveform_url"],
            "permalink_url": format!("https://soundcloud.com/preview/track-{id}"),
            "user": {
                "id": 700 + (i % ARTISTS.len()),
                "urn": format!("soundcloud:users:{}", 700 + (i % ARTISTS.len())),
                "username": artist,
                "avatar_url": tpl["artwork_url"],
            }
        }));
    }
    out
}

pub struct QueueSeedPlan {
    pub tracks: Vec<Value>,
    pub current: usize,
    pub origins: Vec<(String, &'static str)>,
}

pub fn queue_seed_plan(base: &[Value]) -> Option<QueueSeedPlan> {
    let count = env_count().or_else(|| rich_mode().then_some(14))?;
    let tracks = build_tracks(base, count.max(8));
    let current = 3.min(tracks.len().saturating_sub(1));
    let mut origins = Vec::new();
    for tr in tracks.iter().skip(current + 1).take(2) {
        if let Some(urn) = tr["urn"].as_str() {
            origins.push((urn.to_owned(), "added"));
        }
    }
    let auto_start = tracks.len().saturating_sub(3).max(current + 3);
    for tr in tracks.iter().skip(auto_start) {
        if let Some(urn) = tr["urn"].as_str() {
            origins.push((urn.to_owned(), "auto"));
        }
    }
    Some(QueueSeedPlan {
        tracks,
        current,
        origins,
    })
}

pub async fn apply_env(app: &App, base: &[Value]) {
    if let Some(plan) = queue_seed_plan(base) {
        let first = plan.tracks[0].clone();
        let _ = app
            .dispatch(
                "player.play",
                json!({ "track": first, "queue": plan.tracks }),
            )
            .await;
        if plan.current > 0 {
            let _ = app
                .dispatch("player.play_index", json!({ "index": plan.current }))
                .await;
        }
        for (urn, origin) in plan.origins {
            let _ = app
                .dispatch(
                    "player.queue_set_origin",
                    json!({ "urn": urn, "origin": origin }),
                )
                .await;
        }
        let _ = app.dispatch("player.seek", json!({ "pos": 68.0 })).await;
    }
    if std::env::var("SCD_PREVIEW_QUEUE_OPEN").ok().as_deref() == Some("1") {
        let _ = app
            .dispatch("ui.set_queue_open", json!({ "open": true }))
            .await;
    }
    if std::env::var("SCD_PREVIEW_QUEUE_PLAYED").ok().as_deref() == Some("1") {
        let _ = app
            .dispatch("ui.queue_set_played_open", json!({ "open": true }))
            .await;
    }
}
