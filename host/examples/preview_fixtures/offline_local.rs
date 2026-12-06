use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::media;

type Palette = ([u8; 3], [u8; 3], [u8; 3]);
type LocalSeed = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    u64,
    Palette,
);

const LOCAL_TRACKS: [LocalSeed; 9] = [
    (
        "Midnight Tape Loop",
        "Kairo",
        "Studio Sessions",
        "Studio Sessions",
        242_000,
        ([255, 110, 64], [140, 48, 120], [18, 16, 36]),
    ),
    (
        "Subway Rain (Demo)",
        "Mono Harbor",
        "Studio Sessions",
        "Studio Sessions",
        198_000,
        ([54, 198, 255], [48, 84, 196], [14, 22, 42]),
    ),
    (
        "Cassette Drift 04",
        "Vesper",
        "Studio Sessions",
        "Studio Sessions",
        276_000,
        ([124, 224, 168], [40, 128, 134], [14, 28, 34]),
    ),
    (
        "Amber Horizon",
        "Northwave",
        "Studio Sessions",
        "Studio Sessions",
        215_000,
        ([255, 178, 66], [202, 74, 96], [28, 16, 30]),
    ),
    (
        "Vinyl Dust Side A",
        "Tape Deck",
        "Vinyl Rips",
        "Vinyl Rips",
        312_000,
        ([180, 126, 255], [96, 56, 178], [22, 14, 42]),
    ),
    (
        "Glass Harbor (Master)",
        "Lumen",
        "Vinyl Rips",
        "Vinyl Rips",
        184_000,
        ([74, 220, 210], [42, 118, 160], [12, 24, 38]),
    ),
    (
        "Slow Neon Transit",
        "Halcyon",
        "Vinyl Rips",
        "Vinyl Rips",
        260_000,
        ([255, 86, 148], [134, 46, 168], [20, 14, 38]),
    ),
    (
        "Analog Fog Reprise",
        "Sable",
        "Vinyl Rips",
        "Vinyl Rips",
        228_000,
        ([94, 168, 255], [52, 82, 172], [16, 20, 40]),
    ),
    (
        "Lost Reel 1998",
        "Archive",
        "Vinyl Rips",
        "Vinyl Rips",
        204_000,
        ([140, 140, 160], [80, 80, 96], [22, 22, 28]),
    ),
];

pub fn seed_local(root: &Path, state_dir: &Path) {
    let music_root = root.join("local-music");
    let studio_dir = music_root.join("Studio Sessions");
    let vinyl_dir = music_root.join("Vinyl Rips");
    let covers_dir = root.join("local-covers");
    fs::create_dir_all(&studio_dir).unwrap();
    fs::create_dir_all(&vinyl_dir).unwrap();
    fs::create_dir_all(&covers_dir).unwrap();

    let wav_body = media::wav(0x4000);
    let mut tracks: BTreeMap<String, Value> = BTreeMap::new();
    let mut order = Vec::new();

    for (idx, (title, artist, album, folder_name, dur, palette)) in LOCAL_TRACKS.iter().enumerate()
    {
        let id = format!("{:016x}", 0x1000_0000_0000_0001u64 + idx as u64);
        let dir = if *folder_name == "Studio Sessions" {
            &studio_dir
        } else {
            &vinyl_dir
        };
        let file = dir.join(format!("{:02} - {title}.wav", idx + 1));
        if idx < 8 {
            fs::write(&file, &wav_body).unwrap();
        }
        let cover_name = format!("{id}.png");
        fs::write(covers_dir.join(&cover_name), media::render_cover(*palette)).unwrap();
        tracks.insert(
            id.clone(),
            json!({
                "id": id,
                "path": file.to_string_lossy(),
                "title": title,
                "artist": artist,
                "album": album,
                "durationMs": dur,
                "cover": cover_name,
                "bytes": wav_body.len() as u64,
                "modifiedAt": 1_765_000_000u64 - (idx as u64 * 3600),
                "addedAt": 1_765_000_000_000u64 - (idx as u64 * 60_000),
            }),
        );
        order.push(id);
    }

    let mut folders = vec![
        studio_dir.to_string_lossy().into_owned(),
        vinyl_dir.to_string_lossy().into_owned(),
    ];
    if let Ok(extra) = std::env::var("SCD_PREVIEW_LOCAL_SCAN_DIR")
        && !extra.trim().is_empty()
    {
        folders.push(extra.trim().to_owned());
    }

    let playlists = json!([
        {
            "id": "a100000000000001",
            "title": "Late Night Stems",
            "trackIds": order.iter().take(4).cloned().collect::<Vec<_>>(),
            "createdAt": 1_765_000_000_000u64,
        },
        {
            "id": "a100000000000002",
            "title": "Vinyl Archive",
            "trackIds": order.iter().skip(4).take(4).cloned().collect::<Vec<_>>(),
            "createdAt": 1_764_950_000_000u64,
        },
    ]);

    let envelope = json!({
        "version": 1,
        "value": {
            "tracks": tracks,
            "order": order,
            "folders": folders,
            "excluded": [],
            "playlists": playlists,
        }
    });
    fs::write(state_dir.join("local.json"), envelope.to_string()).unwrap();
}
