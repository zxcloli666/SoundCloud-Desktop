use sc_app::Store;
use sc_i18n::Lang;
use serde_json::Value;

use crate::i18n::text;
use crate::model::{AbLoop, MiniTrack, QualityBadge, RepeatMode, UpNextTrack};
use crate::slots::WAVEFORM_BAR_COUNT;
use crate::store::{RuntimeOverrides, fallback_waveform_bars};

pub(crate) fn read_track(
    store: &Store,
    lang: Lang,
    now_ms: u64,
    rt: &RuntimeOverrides,
) -> Option<MiniTrack> {
    let now = store.get("player.now")?;
    let urn = now.value.get("track")?.as_str()?.to_owned();
    let playing = now
        .value
        .get("playing")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let rate = now
        .value
        .get("rate")
        .and_then(Value::as_f64)
        .filter(|r| r.is_finite() && *r > 0.0)
        .unwrap_or(1.0);
    let quality_str = now.value.get("quality").and_then(Value::as_str);
    let source = now.value.get("source").and_then(Value::as_str);
    let ab_loop = now.value.get("ab_loop").and_then(|ab| {
        let a = ab.get("a")?.as_f64()?;
        let b = ab.get("b").and_then(Value::as_f64);
        Some(AbLoop { a, b })
    });
    let is_local = sc_local::is_local_urn(&urn);

    let deck = store.get("player.deck");
    let loading = deck
        .as_ref()
        .and_then(|d| d.value.get("loading")?.as_bool())
        .unwrap_or(false);
    let deck_dur = deck
        .as_ref()
        .and_then(|d| d.value.get("duration")?.as_f64())
        .filter(|d| *d > 0.0);

    let (title, artist, cover_url, fallback_dur) = resolve_track(store, &urn);
    let duration_sec = deck_dur.unwrap_or(fallback_dur);
    let position_sec = read_clock_pos(store, now_ms, duration_sec);

    let (liked, superliked, disliked) = if is_local {
        (false, false, false)
    } else {
        store
            .get(&format!("reaction:{urn}"))
            .map(|r| {
                (
                    r.value
                        .get("liked")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    r.value
                        .get("superliked")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    r.value
                        .get("disliked")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                )
            })
            .unwrap_or((false, false, false))
    };

    let quality = if is_local {
        Some(QualityBadge::Offline(text(lang, "cache")))
    } else if quality_str == Some("uq") {
        Some(QualityBadge::Accent("UQ".to_owned()))
    } else if quality_str == Some("hq") {
        Some(QualityBadge::Accent("HQ".to_owned()))
    } else if quality_str == Some("sq") {
        Some(QualityBadge::Neutral("SQ".to_owned()))
    } else if source == Some("storage") {
        Some(QualityBadge::Offline(text(lang, "cache")))
    } else {
        None
    };

    let waveform_bars =
        if rt.waveform_urn.as_deref() == Some(urn.as_str()) && !rt.waveform_bars.is_empty() {
            normalize_bars(&rt.waveform_bars, WAVEFORM_BAR_COUNT)
        } else {
            fallback_waveform_bars(&urn, WAVEFORM_BAR_COUNT)
        };

    Some(MiniTrack {
        urn,
        title,
        artist,
        cover_url,
        is_local,
        playing,
        loading,
        liked,
        superliked,
        disliked,
        position_sec,
        duration_sec,
        rate,
        ab_loop,
        quality,
        waveform_bars,
    })
}

pub(crate) fn read_queue(
    store: &Store,
    up_next_offset: usize,
) -> (bool, RepeatMode, Option<UpNextTrack>, usize) {
    let Some(queue) = store.get("player.queue") else {
        return (false, RepeatMode::Off, None, 0);
    };
    let shuffle = queue
        .value
        .get("shuffle")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let repeat = match queue.value.get("repeat").and_then(Value::as_str) {
        Some("one") => RepeatMode::One,
        Some("all") => RepeatMode::All,
        _ => RepeatMode::Off,
    };
    let tracks = queue
        .value
        .get("tracks")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let index = queue
        .value
        .get("index")
        .and_then(Value::as_u64)
        .map(|i| i as usize);
    let (target, upcoming_count) = match index {
        Some(idx) if !tracks.is_empty() => match repeat {
            RepeatMode::One => (
                tracks
                    .get(idx)
                    .and_then(Value::as_str)
                    .map(|u| (u, true, Some(idx))),
                1,
            ),
            RepeatMode::Off => {
                let remaining = tracks.len().saturating_sub(idx + 1);
                if remaining == 0 {
                    (None, 0)
                } else {
                    let step = up_next_offset.min(remaining - 1);
                    let target_idx = idx + 1 + step;
                    (
                        tracks
                            .get(target_idx)
                            .and_then(Value::as_str)
                            .map(|u| (u, false, Some(target_idx))),
                        remaining,
                    )
                }
            }
            RepeatMode::All => {
                let total = tracks.len();
                let step = up_next_offset % total;
                let target_idx = (idx + 1 + step) % total;
                (
                    tracks
                        .get(target_idx)
                        .and_then(Value::as_str)
                        .map(|u| (u, false, Some(target_idx))),
                    total,
                )
            }
        },
        _ => (None, 0),
    };
    let up_next = target.map(|(urn, is_loop, queue_index)| {
        let (title, artist, cover_url, _) = resolve_track(store, urn);
        UpNextTrack {
            urn: urn.to_owned(),
            title,
            artist,
            cover_url,
            is_loop,
            queue_index,
        }
    });
    (shuffle, repeat, up_next, upcoming_count)
}

pub(crate) fn read_clock_pos(store: &Store, now_ms: u64, duration_sec: f64) -> f64 {
    let Some(clock) = store.get("player.clock") else {
        return 0.0;
    };
    let pos = clock
        .value
        .get("pos")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let at = clock.value.get("at").and_then(Value::as_u64).unwrap_or(0);
    let rate = clock
        .value
        .get("rate")
        .and_then(Value::as_f64)
        .unwrap_or(1.0);
    let running = clock
        .value
        .get("playing")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let raw = if running && at > 0 && now_ms > at {
        pos + ((now_ms - at) as f64 / 1000.0) * rate
    } else {
        pos
    };
    if duration_sec > 0.0 {
        raw.clamp(0.0, duration_sec)
    } else {
        raw.max(0.0)
    }
}

fn resolve_track(store: &Store, urn: &str) -> (String, String, Option<String>, f64) {
    if let Some(slice) = store.get(&format!("track:{urn}")) {
        let v = &slice.value;
        let title = v
            .pointer("/display/title")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| {
                v.get("title")?
                    .as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
            })
            .unwrap_or(urn)
            .to_owned();
        let artist = v
            .pointer("/display/artist_line")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| v.pointer("/user/username")?.as_str().map(str::trim))
            .unwrap_or("")
            .to_owned();
        let cover = v
            .get("artwork_url")
            .and_then(Value::as_str)
            .or_else(|| v.pointer("/user/avatar_url")?.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
        let dur_ms = v.get("duration").and_then(Value::as_f64).unwrap_or(0.0);
        return (
            title,
            artist,
            cover,
            if dur_ms > 0.0 { dur_ms / 1000.0 } else { 0.0 },
        );
    }
    if let Some(slice) = store.get(&format!("local_track:{urn}")) {
        let v = &slice.value;
        let track = v.get("track");
        let title = track
            .and_then(|t| t.get("title")?.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| {
                v.get("file_name")?
                    .as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
            })
            .unwrap_or(urn)
            .to_owned();
        let artist = v
            .get("artist")
            .and_then(Value::as_str)
            .or_else(|| track?.pointer("/user/username")?.as_str())
            .map(str::trim)
            .unwrap_or("")
            .to_owned();
        let cover = track
            .and_then(|t| t.get("artwork_url")?.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
        let ms = v
            .get("duration_ms")
            .and_then(Value::as_f64)
            .or_else(|| track?.get("duration")?.as_f64())
            .unwrap_or(0.0);
        return (
            title,
            artist,
            cover,
            if ms > 0.0 { ms / 1000.0 } else { 0.0 },
        );
    }
    (urn.to_owned(), String::new(), None, 0.0)
}

fn normalize_bars(src: &[f32], target: usize) -> Vec<f32> {
    if src.len() == target {
        return src.iter().map(|v| v.clamp(0.08, 1.0)).collect();
    }
    (0..target)
        .map(|idx| {
            src.get((idx * src.len()) / target)
                .copied()
                .unwrap_or(0.3)
                .clamp(0.08, 1.0)
        })
        .collect()
}
