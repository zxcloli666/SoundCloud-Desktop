use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::media;
use super::offline_local::seed_local;

pub fn seed_profile(root: &Path, seeds: &[Value]) {
    let state_dir = root.join("state");
    fs::create_dir_all(&state_dir).unwrap();
    seed_offline(root, &state_dir, seeds);
    seed_local(root, &state_dir);
}

fn urn_file(urn: &str) -> String {
    format!("{}.audio", urn.replace(':', "_"))
}

fn seed_offline(root: &Path, state_dir: &Path, seeds: &[Value]) {
    let cache_root = root.join("cache");
    let liked_dir = cache_root.join("audio_liked");
    let audio_dir = cache_root.join("audio");
    let incoming_dir = cache_root.join("audio_incoming");
    fs::create_dir_all(&liked_dir).unwrap();
    fs::create_dir_all(&audio_dir).unwrap();
    fs::create_dir_all(&incoming_dir).unwrap();

    let count_override = std::env::var("SCD_PREVIEW_OFFLINE_COUNT")
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
        .unwrap_or(0);

    let wav_small = media::wav(0x2000);
    let wav_large = media::wav(0x20_0000);

    let mut liked_urns = Vec::new();
    let mut tracks_by_urn: BTreeMap<String, Value> = BTreeMap::new();
    let mut cache_order = Vec::new();

    if count_override > 0 {
        seed_bulk(
            count_override,
            seeds,
            &liked_dir,
            &audio_dir,
            &wav_small,
            &mut liked_urns,
            &mut tracks_by_urn,
            &mut cache_order,
        );
    } else {
        seed_demo(
            seeds,
            &liked_dir,
            &audio_dir,
            &incoming_dir,
            &wav_large,
            &mut liked_urns,
            &mut tracks_by_urn,
            &mut cache_order,
        );
    }

    let first_five: Vec<String> = liked_urns.iter().take(5).cloned().collect();
    let partial: Vec<String> = liked_urns
        .iter()
        .take(3)
        .chain(liked_urns.iter().rev().take(2))
        .cloned()
        .collect();
    let collections = json!({
        "playlist:soundcloud:playlists:501": {
            "kind": "playlist",
            "title": "Night Drive",
            "author": "loli",
            "artworkUrl": seeds[0]["artwork_url"],
            "scope": "playlist:soundcloud:playlists:501",
            "trackUrns": first_five,
            "savedAt": 1_765_000_000_000u64,
        },
        "album:101": {
            "kind": "album",
            "title": "OutRun LP",
            "author": "Kavinsky",
            "artworkUrl": seeds[3]["artwork_url"],
            "scope": "album:101",
            "trackUrns": first_five.iter().take(4).cloned().collect::<Vec<_>>(),
            "savedAt": 1_764_900_000_000u64,
        },
        "playlist:soundcloud:playlists:601": {
            "kind": "playlist",
            "title": "After Hours",
            "author": "Lorn",
            "artworkUrl": seeds[1]["artwork_url"],
            "scope": "playlist:soundcloud:playlists:601",
            "trackUrns": partial,
            "savedAt": 1_764_800_000_000u64,
        },
        "album:102": {
            "kind": "album",
            "title": "Analog Fog",
            "author": "Burial",
            "artworkUrl": seeds[2]["artwork_url"],
            "scope": "album:102",
            "trackUrns": first_five.iter().take(3).cloned().collect::<Vec<_>>(),
            "savedAt": 1_764_700_000_000u64,
        },
    });

    let envelope = json!({
        "version": 1,
        "value": {
            "likedUrns": liked_urns,
            "tracksByUrn": tracks_by_urn,
            "updatedAt": 1_765_000_000_000u64,
            "cacheOrder": cache_order,
            "collections": collections,
            "pinnedUrns": [],
        }
    });
    fs::write(state_dir.join("offline.json"), envelope.to_string()).unwrap();
}

#[allow(clippy::too_many_arguments)]
fn seed_bulk(
    count: usize,
    seeds: &[Value],
    liked_dir: &Path,
    audio_dir: &Path,
    wav: &str,
    liked_urns: &mut Vec<String>,
    tracks_by_urn: &mut BTreeMap<String, Value>,
    cache_order: &mut Vec<String>,
) {
    let artists = [
        "Kavinsky",
        "Lorn",
        "Burial",
        "HOME",
        "Clams Casino",
        "Nightshift",
        "Kairo",
        "Mono Harbor",
        "Northwave",
        "Lumen",
    ];
    let nouns = [
        "Horizon", "Signal", "Pulse", "Transit", "Echo", "Current", "Mirror", "Tide", "Skyline",
        "Harbor",
    ];
    for i in 0..count {
        let id = 50_000 + i as u64;
        let urn = format!("soundcloud:tracks:{id}");
        let base = &seeds[i % seeds.len()];
        let artist = artists[i % artists.len()];
        let noun = nouns[(i / artists.len()) % nouns.len()];
        let title = format!("{artist} - {noun} {:04}", i + 1);
        let dur = 160_000 + ((i as u64 * 1733) % 180_000);
        let track = json!({
            "id": id,
            "urn": urn,
            "title": title,
            "duration": dur,
            "artwork_url": base["artwork_url"],
            "user": {
                "id": 500 + (i % artists.len()),
                "urn": format!("soundcloud:users:{}", 500 + (i % artists.len())),
                "username": artist,
            },
        });
        liked_urns.push(urn.clone());
        tracks_by_urn.insert(urn.clone(), track);
        if i < count.saturating_sub(2) {
            let target = if i % 5 == 0 { audio_dir } else { liked_dir };
            fs::write(target.join(urn_file(&urn)), wav).unwrap();
            cache_order.push(urn);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn seed_demo(
    seeds: &[Value],
    liked_dir: &Path,
    audio_dir: &Path,
    incoming_dir: &Path,
    wav: &str,
    liked_urns: &mut Vec<String>,
    tracks_by_urn: &mut BTreeMap<String, Value>,
    cache_order: &mut Vec<String>,
) {
    for (idx, tr) in seeds.iter().enumerate() {
        let urn = tr["urn"].as_str().unwrap().to_owned();
        liked_urns.push(urn.clone());
        tracks_by_urn.insert(urn.clone(), tr.clone());
        let dir = if idx == 4 { incoming_dir } else { liked_dir };
        fs::write(dir.join(urn_file(&urn)), wav).unwrap();
        cache_order.push(urn);
    }
    let extras = [
        (
            701u64,
            "Midnight Horizon",
            "Nightshift",
            232_000u64,
            0usize,
            true,
        ),
        (702, "Glass Signal", "Kairo", 196_000, 1, true),
        (703, "Solar Pulse", "Mono Harbor", 248_000, 2, true),
        (704, "Neon Transit", "Northwave", 214_000, 3, true),
        (705, "Velvet Echo", "Lumen", 265_000, 4, true),
        (706, "Quiet Tide", "Vesper", 208_000, 0, false),
        (707, "Distant Skyline", "Cloudline", 241_000, 1, false),
    ];
    for (id, title, artist, dur, cover_idx, is_cached) in extras {
        let urn = format!("soundcloud:tracks:{id}");
        let base = &seeds[cover_idx % seeds.len()];
        let track = json!({
            "id": id,
            "urn": urn,
            "title": format!("{artist} - {title}"),
            "duration": dur,
            "artwork_url": base["artwork_url"],
            "user": {
                "id": 700 + id,
                "urn": format!("soundcloud:users:{}", 700 + id),
                "username": artist,
            },
        });
        liked_urns.push(urn.clone());
        tracks_by_urn.insert(urn.clone(), track);
        if is_cached {
            fs::write(liked_dir.join(urn_file(&urn)), wav).unwrap();
            cache_order.push(urn);
        }
    }
    let non_liked = [
        (801u64, "Late Harbor Mix", "Tape Deck", 284_000u64, 2usize),
        (802, "Silver Circuit", "Sable", 224_000, 3),
        (803, "Amber Cascade", "Halcyon", 252_000, 4),
    ];
    for (id, title, artist, dur, cover_idx) in non_liked {
        let urn = format!("soundcloud:tracks:{id}");
        let base = &seeds[cover_idx % seeds.len()];
        let track = json!({
            "id": id,
            "urn": urn,
            "title": format!("{artist} - {title}"),
            "duration": dur,
            "artwork_url": base["artwork_url"],
            "user": {
                "id": 800 + id,
                "urn": format!("soundcloud:users:{}", 800 + id),
                "username": artist,
            },
        });
        tracks_by_urn.insert(urn.clone(), track);
        fs::write(audio_dir.join(urn_file(&urn)), wav).unwrap();
        cache_order.push(urn);
    }
}
