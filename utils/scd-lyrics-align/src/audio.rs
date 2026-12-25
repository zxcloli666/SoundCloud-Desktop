use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use sc_audio::{DecodeMonoError, MONO_16K_RATE, decode_mono_16k};
use sc_cache::{Cache, Priority};
use sc_local::Local;
use sc_player::LocalFiles;

use crate::align::MAX_AUDIO_SECS;
use crate::types::LyricsAlignErrorKind;

const LOCAL_PREFIX: &str = "local:tracks:";

pub enum AudioError {
    Cancelled,
    Kind(LyricsAlignErrorKind, String),
}

pub fn has_cached_audio(cache: &Cache, urn: &str) -> bool {
    if urn.starts_with(LOCAL_PREFIX) {
        return true;
    }
    cache.get_cache_path(urn).is_some()
}

pub async fn resolve_audio_path(
    cache: &Cache,
    local: &Local,
    urn: &str,
    allow_download: bool,
) -> Result<PathBuf, AudioError> {
    if urn.starts_with(LOCAL_PREFIX) {
        return local.path(urn).await.ok_or_else(|| {
            AudioError::Kind(
                LyricsAlignErrorKind::AudioUnavailable,
                "local audio file missing".to_owned(),
            )
        });
    }
    if let Some(path) = cache.get_cache_path(urn) {
        return Ok(PathBuf::from(path));
    }
    if !allow_download {
        return Err(AudioError::Kind(
            LyricsAlignErrorKind::AudioUnavailable,
            "audio not cached".to_owned(),
        ));
    }
    let entry = cache
        .ensure(urn, &Default::default(), Priority::Playback)
        .await
        .map_err(|err| AudioError::Kind(LyricsAlignErrorKind::AudioUnavailable, err))?;
    Ok(PathBuf::from(entry.path))
}

pub async fn decode_track_pcm(
    path: PathBuf,
    cancel: Arc<AtomicBool>,
) -> Result<Vec<f32>, AudioError> {
    let max_samples = MAX_AUDIO_SECS * MONO_16K_RATE as usize;
    tokio::task::spawn_blocking(move || decode_mono_16k(&path, Some(max_samples), Some(&cancel)))
        .await
        .map_err(|e| AudioError::Kind(LyricsAlignErrorKind::Failed, e.to_string()))?
        .map_err(|err| match err {
            DecodeMonoError::Cancelled => AudioError::Cancelled,
            DecodeMonoError::TooLong => {
                AudioError::Kind(LyricsAlignErrorKind::TrackTooLong, err.to_string())
            }
            DecodeMonoError::Decode(msg) => {
                AudioError::Kind(LyricsAlignErrorKind::UnsupportedAudio, msg)
            }
            DecodeMonoError::Read { message, .. } => {
                AudioError::Kind(LyricsAlignErrorKind::AudioUnavailable, message)
            }
        })
}
