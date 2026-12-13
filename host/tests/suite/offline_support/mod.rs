use std::fs;
use std::path::Path;

use sc_cache::{CollectionKind, CollectionMeta};
use sc_model::Track;
use serde_json::json;

pub fn write_audio(dir: &Path, id: i64, total_bytes: usize) {
    let samples = (total_bytes - 44) as u32;
    let mut b = vec![0x80u8; total_bytes];
    b[0..4].copy_from_slice(b"RIFF");
    b[4..8].copy_from_slice(&(36 + samples).to_le_bytes());
    b[8..16].copy_from_slice(b"WAVEfmt ");
    b[16..20].copy_from_slice(&16u32.to_le_bytes());
    b[20..22].copy_from_slice(&1u16.to_le_bytes());
    b[22..24].copy_from_slice(&1u16.to_le_bytes());
    b[24..28].copy_from_slice(&8000u32.to_le_bytes());
    b[28..32].copy_from_slice(&8000u32.to_le_bytes());
    b[32..34].copy_from_slice(&1u16.to_le_bytes());
    b[34..36].copy_from_slice(&8u16.to_le_bytes());
    b[36..40].copy_from_slice(b"data");
    b[40..44].copy_from_slice(&samples.to_le_bytes());
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join(format!("soundcloud_tracks_{id}.audio")), b).unwrap();
}

pub fn sample_track(id: i64, title: &str, artist: &str, duration: u32) -> Track {
    serde_json::from_value(json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "duration": duration,
        "user": {
            "id": id + 100,
            "urn": format!("soundcloud:users:{}", id + 100),
            "username": artist
        }
    }))
    .unwrap()
}

pub fn playlist_meta(title: &str, author: &str) -> CollectionMeta {
    CollectionMeta {
        kind: CollectionKind::Playlist,
        title: title.into(),
        author: author.into(),
        artwork_url: None,
    }
}
