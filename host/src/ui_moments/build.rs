use sc_app::Store;
use sc_cache::Ask;
use sc_library::{ListKey, TRACK_FAMILY, moment_window};
use serde_json::Value;

use super::types::{
    MomentCardView, MomentPeekView, MomentRailDot, MomentRailState, MomentsStatus, MomentsView,
};
use crate::track_ask::value_ask;
use crate::ui_collection::helpers::{non_empty, track_artist_route};
use crate::ui_library::layout::read_list;

const RAIL_SPAN: usize = 3;
pub(crate) const MOMENT_BARS: usize = 72;

#[derive(Clone)]
pub(crate) struct RawMoment {
    pub urn: String,
    pub title: String,
    pub artist: String,
    pub artist_urn: Option<String>,
    pub artist_route: Option<String>,
    pub cover_raw: Option<String>,
    pub waveform_url: Option<String>,
    pub duration_ms: u64,
    pub start_ms: u64,
    pub length_ms: u64,
    pub has_video: bool,
    pub first_video_url: Option<String>,
    pub ask: Ask,
}

pub(crate) fn collect_moments(store: &Store, key: &ListKey) -> (bool, bool, bool, Vec<RawMoment>) {
    let present = store.get(&key.family_key()).is_some();
    let list = read_list(store, key);
    let mut items = Vec::with_capacity(list.items.len());
    for urn in &list.items {
        if let Some(m) = read_raw_moment(store, urn) {
            items.push(m);
        }
    }
    let loaded = present && !list.loading && !list.fetching;
    (list.loading, loaded, list.error.is_some(), items)
}

pub(crate) fn read_raw_moment(store: &Store, urn: &str) -> Option<RawMoment> {
    let v = store.get(&format!("{TRACK_FAMILY}{urn}"))?.value;
    let title = non_empty(v.pointer("/display/title").and_then(Value::as_str))
        .or_else(|| non_empty(v.get("title").and_then(Value::as_str)))
        .unwrap_or_default();
    let artist = non_empty(v.pointer("/display/artist_line").and_then(Value::as_str))
        .or_else(|| non_empty(v.pointer("/user/username").and_then(Value::as_str)))
        .unwrap_or_default();
    let artist_urn = non_empty(v.pointer("/user/urn").and_then(Value::as_str));
    let artist_route = track_artist_route(&v);
    let cover_raw = non_empty(v.get("artwork_url").and_then(Value::as_str))
        .or_else(|| non_empty(v.pointer("/user/avatar_url").and_then(Value::as_str)));
    let waveform_url = non_empty(v.get("waveform_url").and_then(Value::as_str));
    let duration_ms = v.get("duration").and_then(Value::as_u64).unwrap_or(0);
    let hl = v
        .pointer("/highlight/start_ms")
        .and_then(Value::as_u64)
        .zip(v.pointer("/highlight/length_ms").and_then(Value::as_u64));
    let win = moment_window(duration_ms, hl, None);
    let videos = v.get("videos").and_then(Value::as_array);
    let first_video_url = videos.and_then(|arr| {
        arr.iter()
            .find_map(|item| item.get("url").and_then(Value::as_str).map(str::to_owned))
    });
    let has_video = first_video_url.is_some();
    Some(RawMoment {
        urn: urn.to_owned(),
        title,
        artist,
        artist_urn,
        artist_route,
        cover_raw,
        waveform_url,
        duration_ms,
        start_ms: win.start_ms,
        length_ms: win.length_ms,
        has_video,
        first_video_url,
        ask: value_ask(&v),
    })
}

pub(crate) struct BuildInput<'a> {
    pub key: &'a ListKey,
    pub index: usize,
    pub direction: i8,
    pub loading_urn: Option<&'a str>,
    pub handed_urn: Option<&'a str>,
    pub failed_urn: Option<&'a str>,
    pub waveform_for: Option<&'a str>,
    pub waveform_bars: &'a [f32],
}

pub(crate) fn build_view(store: &Store, input: &BuildInput<'_>) -> (MomentsView, Vec<RawMoment>) {
    let logged_in = store
        .get(sc_auth::SLICE_KEY)
        .and_then(|s| s.value.get("logged_in").and_then(Value::as_bool))
        .unwrap_or(true);
    if !logged_in {
        return (
            MomentsView {
                status: MomentsStatus::LoggedOut,
                ..MomentsView::default()
            },
            Vec::new(),
        );
    }
    let (loading, loaded, error, items) = collect_moments(store, input.key);
    let status = if !items.is_empty() {
        MomentsStatus::Ready
    } else if error {
        MomentsStatus::Error
    } else if loading || !loaded {
        MomentsStatus::Loading
    } else {
        MomentsStatus::Empty
    };
    let total = items.len();
    let clamped = if total == 0 {
        0
    } else {
        input.index.min(total - 1)
    };
    let current = items.get(clamped).map(|m| {
        let bars = if input.waveform_for == Some(m.urn.as_str()) && !input.waveform_bars.is_empty()
        {
            slice_bars(input.waveform_bars, m.duration_ms, m.start_ms, m.length_ms)
        } else {
            flat_bars(MOMENT_BARS)
        };
        MomentCardView {
            urn: m.urn.clone(),
            title: m.title.clone(),
            artist: m.artist.clone(),
            artist_urn: m.artist_urn.clone(),
            artist_route: m.artist_route.clone(),
            cover_raw: m.cover_raw.clone(),
            duration_ms: m.duration_ms,
            start_ms: m.start_ms,
            length_ms: m.length_ms,
            has_video: m.has_video,
            waveform_bars: bars,
            loading: input.loading_urn == Some(m.urn.as_str()),
            handed: input.handed_urn == Some(m.urn.as_str()),
            failed: input.failed_urn == Some(m.urn.as_str()),
        }
    });
    let next = items.get(clamped + 1).map(|m| MomentPeekView {
        urn: m.urn.clone(),
        title: m.title.clone(),
        cover_raw: m.cover_raw.clone(),
    });
    let from = clamped.saturating_sub(RAIL_SPAN);
    let to = (clamped + RAIL_SPAN + 1).min(total);
    let rail = items[from..to]
        .iter()
        .enumerate()
        .map(|(offset, m)| {
            let idx = from + offset;
            let state = if idx < clamped {
                MomentRailState::Past
            } else if idx == clamped {
                MomentRailState::Current
            } else {
                MomentRailState::Future
            };
            MomentRailDot {
                urn: m.urn.clone(),
                index: idx,
                state,
            }
        })
        .collect();

    let view = MomentsView {
        status,
        index: clamped,
        total,
        direction: input.direction,
        current,
        next,
        rail,
        can_prev: clamped > 0,
        can_next: total > 0 && clamped + 1 < total,
    };
    (view, items)
}

fn slice_bars(full: &[f32], duration_ms: u64, start_ms: u64, length_ms: u64) -> Vec<f32> {
    if full.is_empty() || duration_ms == 0 {
        return flat_bars(MOMENT_BARS);
    }
    let n = full.len();
    let from = ((n as u64 * start_ms) / duration_ms) as usize;
    let to = (n as u64 * (start_ms + length_ms)).div_ceil(duration_ms) as usize;
    let start = from.min(n - 1);
    let end = to.max(start + 1).min(n);
    let window = &full[start..end];
    downsample(window, MOMENT_BARS)
}

fn downsample(values: &[f32], count: usize) -> Vec<f32> {
    if values.is_empty() || count == 0 {
        return flat_bars(count);
    }
    let mut out = Vec::with_capacity(count);
    let step = values.len() as f64 / count as f64;
    for i in 0..count {
        let lo = (i as f64 * step).floor() as usize;
        let hi = (((i + 1) as f64 * step).ceil() as usize)
            .max(lo + 1)
            .min(values.len());
        let peak = values[lo..hi]
            .iter()
            .copied()
            .fold(0.0f32, f32::max)
            .clamp(0.12, 1.0);
        out.push(peak);
    }
    out
}

fn flat_bars(count: usize) -> Vec<f32> {
    (0..count)
        .map(|i| 0.3 + 0.12 * ((i as f32) * 0.7).sin())
        .collect()
}
