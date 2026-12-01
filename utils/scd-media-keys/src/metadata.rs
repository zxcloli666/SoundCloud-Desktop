use std::time::Duration;

use sc_app::Store;
use sc_model::Track;
use sc_model::display::{artist_display, track_display};

use crate::types::TrackMetadata;

const ARTWORK_FROM: &str = "-large";
const ARTWORK_TO: &str = "-t500x500";

pub fn metadata_of(track: &Track, deck_duration: Option<f64>) -> TrackMetadata {
    let display = track_display(track);
    let title = if display.title.is_empty() {
        track.title.clone()
    } else {
        display.title
    };
    let artist = artist_display(track).primary;
    let album = track
        .enrichment
        .as_ref()
        .and_then(|enrichment| enrichment.album.as_ref())
        .map(|album| album.title.trim())
        .filter(|title| !title.is_empty())
        .map(str::to_owned);
    let cover_url = cover_url_of(track);
    let duration = duration_of(track, deck_duration);
    TrackMetadata {
        title,
        artist,
        album,
        cover_url,
        duration,
    }
}

pub fn cover_url_of(track: &Track) -> Option<String> {
    normalize_cover_url(track.artwork_url.as_deref())
        .or_else(|| normalize_cover_url(track.user.avatar_url.as_deref()))
}

pub fn duration_of(track: &Track, deck_duration: Option<f64>) -> Option<Duration> {
    if let Some(secs) = deck_duration.filter(|secs| secs.is_finite() && *secs > 0.0) {
        return Some(secs_to_duration(secs));
    }
    if track.duration > 0 {
        return Some(Duration::from_millis(u64::from(track.duration)));
    }
    track
        .full_duration
        .filter(|ms| *ms > 0)
        .map(|ms| Duration::from_millis(u64::from(ms)))
}

pub fn secs_to_duration(secs: f64) -> Duration {
    if !secs.is_finite() || secs <= 0.0 {
        return Duration::ZERO;
    }
    Duration::try_from_secs_f64(secs).unwrap_or(Duration::ZERO)
}

pub(crate) fn deck_duration_of(store: &Store, urn: &str) -> Option<f64> {
    let slice = store.get(sc_player::DECK_KEY)?;
    let file = slice.value.get("file")?.as_str()?;
    if file != urn {
        return None;
    }
    slice
        .value
        .get("duration")?
        .as_f64()
        .filter(|secs| secs.is_finite() && *secs > 0.0)
}

fn normalize_cover_url(raw: Option<&str>) -> Option<String> {
    let url = raw?.trim();
    if !url.starts_with("https://") {
        return None;
    }
    Some(url.replace(ARTWORK_FROM, ARTWORK_TO))
}
