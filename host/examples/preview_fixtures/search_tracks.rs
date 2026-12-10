use std::sync::OnceLock;

use serde_json::{Value, json};

use super::library::genre_for;

static VIDEO_BASE: OnceLock<String> = OnceLock::new();

pub fn set_video_base(base: String) {
    let _ = VIDEO_BASE.set(base);
}

const ADJ: [&str; 16] = [
    "Midnight", "Neon", "Velvet", "Analog", "Silver", "Distant", "Hollow", "Amber", "Static",
    "Solar", "Quiet", "Drifting", "Glass", "Warm", "Fading", "Deep",
];

const NOUN: [&str; 16] = [
    "Boulevard",
    "Horizon",
    "Pulse",
    "Transit",
    "Echo",
    "Signal",
    "Mirror",
    "Harbor",
    "Corridor",
    "Skyline",
    "Circuit",
    "Tide",
    "Memory",
    "Current",
    "Cascade",
    "Drift",
];

const ARTISTS: [&str; 12] = [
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

pub fn synth_track(idx: usize, all: &[Value], id_base: u64) -> Value {
    if idx < all.len() {
        let mut tr = all[idx].clone();
        if idx != 0 && idx != 3 {
            let id = id_base + idx as u64;
            if let Some(obj) = tr.as_object_mut() {
                obj.insert("id".into(), json!(id));
                obj.insert("urn".into(), json!(format!("soundcloud:tracks:{id}")));
            }
        }
        if (idx == 0 || idx == 1)
            && let Some(base) = VIDEO_BASE.get()
            && let Some(obj) = tr.as_object_mut()
        {
            let file = if idx == 0 {
                "nightcall-clip.mp4"
            } else {
                "acid-rain-clip.mp4"
            };
            obj.insert(
                "videos".into(),
                json!([{ "kind": "loop", "url": format!("{base}/video/{file}"), "offsetMs": 0, "loop": true }]),
            );
            obj.insert(
                "highlight".into(),
                json!({ "startMs": 32_000, "lengthMs": 15_000 }),
            );
        }
        if idx == 3
            && let Some(obj) = tr.as_object_mut()
        {
            obj.insert("user_favorite".into(), json!(true));
            obj.insert("user_superlike".into(), json!(true));
            obj.insert("access".into(), json!("blocked"));
            obj.insert("policy".into(), json!("BLOCK"));
        }
        if let Some(obj) = tr.as_object_mut() {
            obj.insert("_scd_meta".into(), scd_meta(idx));
        }
        return tr;
    }
    let tpl = &all[idx % all.len().max(1)];
    let id = id_base + idx as u64;
    let a = ADJ[idx % ADJ.len()];
    let n = NOUN[(idx / ADJ.len()) % NOUN.len()];
    let artist = ARTISTS[idx % ARTISTS.len()];
    let num = (idx / (ADJ.len() * NOUN.len())) + 1;
    let plays = 24_000 + ((idx as u64 * 7919) % 4_200_000);
    let duration = 162_000 + ((idx as u64 * 1733) % 185_000);
    let uid = 700 + (idx % ARTISTS.len());
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": format!("{artist} - {a} {n} {num:02}"),
        "genre": genre_for(idx),
        "duration": duration,
        "playback_count": plays,
        "likes_count": plays / 18 + 90,
        "reposts_count": plays / 90 + 12,
        "created_at": "2026-10-15T12:00:00Z",
        "artwork_url": tpl["artwork_url"],
        "waveform_url": tpl["waveform_url"],
        "user": {
            "id": uid,
            "urn": format!("soundcloud:users:{uid}"),
            "username": artist,
            "avatar_url": tpl["artwork_url"],
        },
        "_scd_meta": scd_meta(idx),
    })
}

fn scd_meta(idx: usize) -> Value {
    let (storage, index, quality) = match idx % 3 {
        0 => ("ok", "indexed", Some("hq")),
        1 => ("pending", "pending", None),
        _ => ("ok", "pending", None),
    };
    json!({
        "storage_state": storage,
        "storage_quality": quality,
        "index_state": index,
        "enrich_state": "done",
    })
}
