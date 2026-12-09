use sc_cache::{Ask, PlaybackQuality};
use sc_model::{StorageQuality, Track};
use serde_json::Value;

pub(crate) fn track_ask(track: &Track) -> Ask {
    Ask {
        duration_ms: Some(u64::from(track.full_duration.unwrap_or(track.duration))),
        storage_quality: track
            .scd_meta
            .as_ref()
            .and_then(|meta| meta.storage_quality)
            .and_then(playback_quality),
        quality: None,
    }
}

pub(crate) fn value_ask(track: &Value) -> Ask {
    let duration = track.get("duration").and_then(Value::as_u64);
    let full = track
        .get("full_duration")
        .and_then(Value::as_u64)
        .filter(|&ms| ms > 0);
    Ask {
        duration_ms: full.or(duration),
        storage_quality: track
            .pointer("/_scd_meta/storage_quality")
            .cloned()
            .and_then(|raw| serde_json::from_value::<StorageQuality>(raw).ok())
            .and_then(playback_quality),
        quality: None,
    }
}

fn playback_quality(stored: StorageQuality) -> Option<PlaybackQuality> {
    match stored {
        StorageQuality::Sq => Some(PlaybackQuality::Sq),
        StorageQuality::Hq => Some(PlaybackQuality::Hq),
        StorageQuality::Uq => Some(PlaybackQuality::Uq),
        StorageQuality::Unknown => None,
    }
}
