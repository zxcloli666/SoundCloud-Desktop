use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use scd_dialogs::{DialogMode, DialogRunner, DialogsConfig};
use serde_json::json;

use super::media;

pub fn seed_import_profile(root: &Path) {
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(1_796_000_000_000);
    let stored = json!({
        "value": {
            "history": [
                {
                    "owner": "soundcloud:users:7",
                    "id": "hist-1",
                    "at": now_ms.saturating_sub(2 * 3_600_000),
                    "kind": "spotify",
                    "title": "Late Night Synthwave",
                    "total": 48,
                    "found": 45,
                    "request": {
                        "kind": "link",
                        "url": "https://open.spotify.com/playlist/37i9dQZF1DXdLEN7aqioXM"
                    },
                    "playlistUrn": "soundcloud:playlists:501",
                    "sync": {
                        "request": {
                            "kind": "link",
                            "url": "https://open.spotify.com/playlist/37i9dQZF1DXdLEN7aqioXM"
                        },
                        "target": { "mode": "playlist", "urns": ["soundcloud:playlists:501"] }
                    }
                },
                {
                    "owner": "soundcloud:users:7",
                    "id": "hist-2",
                    "at": now_ms.saturating_sub(26 * 3_600_000),
                    "kind": "youtube",
                    "title": "Ambient Study Mix",
                    "total": 32,
                    "found": 29,
                    "request": {
                        "kind": "link",
                        "url": "https://www.youtube.com/playlist?list=PLpreviewAmbientMix"
                    },
                    "playlistUrn": "soundcloud:playlists:502",
                    "sync": null
                },
                {
                    "owner": "soundcloud:users:7",
                    "id": "hist-3",
                    "at": now_ms.saturating_sub(72 * 3_600_000),
                    "kind": "text",
                    "title": "Weekend Crate",
                    "total": 18,
                    "found": 17,
                    "request": {
                        "kind": "text",
                        "text": "Kavinsky - Nightcall\nLorn - Acid Rain\nHOME - Resonance"
                    },
                    "playlistUrn": null,
                    "sync": null
                }
            ],
            "sync": [
                {
                    "owner": "soundcloud:users:7",
                    "id": "sync-1",
                    "title": "Late Night Synthwave",
                    "kind": "spotify",
                    "request": {
                        "kind": "link",
                        "url": "https://open.spotify.com/playlist/37i9dQZF1DXdLEN7aqioXM"
                    },
                    "target": { "mode": "playlist", "urns": ["soundcloud:playlists:501"] },
                    "baseTitle": "Late Night Synthwave",
                    "enabled": true,
                    "seen": ["kavinsky|nightcall", "lorn|acid rain"],
                    "added": ["soundcloud:tracks:101", "soundcloud:tracks:102"],
                    "latest": ["soundcloud:tracks:101", "soundcloud:tracks:102"],
                    "removed": [],
                    "lastAt": now_ms.saturating_sub(1_800_000),
                    "nextAt": now_ms.saturating_add(19_800_000),
                    "fresh": 3,
                    "error": null,
                    "failures": 0
                }
            ],
            "pending": [],
            "owned": [],
            "adopt": true
        },
        "version": 1
    });
    let state_dir = root.join("state");
    let _ = fs::create_dir_all(&state_dir);
    let _ = fs::write(state_dir.join("import.json"), stored.to_string());
    let audio_path = upload_audio_path(root);
    let wav_bytes = media::wav(0x0008_0000);
    let _ = fs::write(&audio_path, wav_bytes.as_bytes());
    let cover_path = upload_cover_path(root);
    let _ = fs::write(&cover_path, TINY_PNG);
    let audio_dir = root.join("cache").join("audio");
    let liked_dir = root.join("cache").join("audio_liked");
    let _ = fs::create_dir_all(&audio_dir);
    let _ = fs::create_dir_all(&liked_dir);
    for id in 70_001u64..=70_010 {
        let dir = if id <= 70_003 { &liked_dir } else { &audio_dir };
        let file = dir.join(format!("soundcloud_tracks_{id}.audio"));
        let _ = fs::write(&file, wav_bytes.as_bytes());
    }
    let track_wav = media::wav(0x001F_7E00);
    for id in 101u64..=104 {
        let file = liked_dir.join(format!("soundcloud_tracks_{id}.audio"));
        let _ = fs::write(&file, track_wav.as_bytes());
    }
    if let Ok(raw) = std::env::var("SCD_PREVIEW_RELOCATE_FILES")
        && let Ok(count) = raw.trim().parse::<u64>()
    {
        let payload = vec![b's'; 16 * 1024];
        for i in 0..count {
            let id = 80_000 + i;
            let file = audio_dir.join(format!("soundcloud_tracks_{id}.audio"));
            let _ = fs::write(&file, &payload);
        }
    }
}

const TINY_PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 2, 0,
    0, 0, 144, 119, 83, 222, 0, 0, 0, 12, 73, 68, 65, 84, 8, 215, 99, 248, 207, 192, 0, 0, 3, 1, 1,
    0, 24, 221, 141, 176, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

pub fn upload_audio_path(root: &Path) -> PathBuf {
    root.join("Midnight_Demo.wav")
}

pub fn upload_cover_path(root: &Path) -> PathBuf {
    root.join("cover.png")
}

pub fn dialogs_config(root: &Path) -> DialogsConfig {
    let audio = upload_audio_path(root);
    let cover = upload_cover_path(root);
    let exports = root.join("exports");
    let relocate_dir = root.join("relocated-data");
    let obs_txt = root.join("now-playing.txt");
    let runner: DialogRunner = Arc::new(move |spec| {
        let audio = audio.clone();
        let cover = cover.clone();
        let exports = exports.clone();
        let relocate_dir = relocate_dir.clone();
        let obs_txt = obs_txt.clone();
        Box::pin(async move {
            match spec.mode {
                DialogMode::Folder if spec.directory.is_some() => {
                    let _ = fs::create_dir_all(&relocate_dir);
                    return Ok(vec![relocate_dir]);
                }
                DialogMode::Folder => {
                    let _ = fs::create_dir_all(&exports);
                    return Ok(vec![exports]);
                }
                DialogMode::Folders => {
                    let _ = fs::create_dir_all(&relocate_dir);
                    return Ok(vec![relocate_dir]);
                }
                DialogMode::Save => {
                    return Ok(vec![obs_txt]);
                }
                _ => {}
            }
            let wants_image = spec
                .filter
                .as_ref()
                .is_some_and(|f| f.extensions.iter().any(|e| e == "png" || e == "jpg"));
            if wants_image {
                return Ok(vec![cover]);
            }
            Ok(vec![audio])
        })
    });
    DialogsConfig::with_runner(runner)
}
