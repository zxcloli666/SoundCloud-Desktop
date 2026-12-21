use std::collections::BTreeMap;

use sc_app::Store;
use sc_library::{ListKey, MOMENTS_FAMILY, Moment, ReactionValue};
use serde_json::Value;

use super::types::{MomentEmojiCount, MomentMarkView, TrackWaveformView, WaveVoiceDotView};
use crate::ui_collection::helpers::non_empty;
use crate::ui_library::layout::read_list;

const MOMENT_SLOTS: u32 = 26;
const VOICE_SLOTS: u32 = 46;

pub fn build_waveform(
    store: &Store,
    urn: &str,
    bars: &[f32],
    bars_loading: bool,
    reaction_values: &[ReactionValue],
) -> TrackWaveformView {
    let duration_ms = track_full_duration_ms(store, urn);
    let duration_sec = (duration_ms as f64) / 1000.0;
    let mobile_buttons = mobile_available(store);
    let floating_comments = store
        .get(sc_settings::SLICE_KEY)
        .and_then(|s| s.value.get("floating_comments").and_then(Value::as_bool))
        .unwrap_or(true);

    let moment_marks = bucket_moments(store, urn, duration_sec);
    let voice_dots = if floating_comments {
        bucket_voices(store, urn, duration_ms)
    } else {
        Vec::new()
    };

    TrackWaveformView {
        urn: Some(urn.to_owned()),
        bars: bars.to_vec(),
        loading: bars_loading && bars.is_empty(),
        duration_ms,
        moment_marks,
        voice_dots,
        reaction_values: reaction_values.to_vec(),
        mobile_buttons,
        floating_comments,
    }
}

pub fn mobile_available(store: &Store) -> bool {
    store
        .get(sc_link::MOBILE_KEY)
        .and_then(|s| s.value.get("available").and_then(Value::as_bool))
        .unwrap_or(false)
}

pub fn track_full_duration_ms(store: &Store, urn: &str) -> u64 {
    let Some(slice) = store.get(&format!("track:{urn}")) else {
        return 0;
    };
    slice
        .value
        .get("full_duration")
        .and_then(Value::as_u64)
        .filter(|&d| d > 0)
        .or_else(|| slice.value.get("duration").and_then(Value::as_u64))
        .unwrap_or(0)
}

fn bucket_moments(store: &Store, urn: &str, duration_sec: f64) -> Vec<MomentMarkView> {
    if duration_sec <= 0.0 {
        return Vec::new();
    }
    let Some(slice) = store.get(&format!("{MOMENTS_FAMILY}{urn}")) else {
        return Vec::new();
    };
    let moments: Vec<Moment> = slice
        .value
        .get("moments")
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default();
    if moments.is_empty() {
        return Vec::new();
    }

    struct Bucket {
        second: u32,
        total: u32,
        own: bool,
        by_urn: BTreeMap<String, (String, u32)>,
        best_second_total: u32,
    }

    let mut buckets: BTreeMap<u32, Bucket> = BTreeMap::new();
    for m in moments {
        if m.total == 0 && m.own.is_none() {
            continue;
        }
        let ratio = (f64::from(m.second) / duration_sec).clamp(0.0, 0.9999);
        let slot = ((ratio * f64::from(MOMENT_SLOTS)) as u32).min(MOMENT_SLOTS - 1);
        let entry = buckets.entry(slot).or_insert_with(|| Bucket {
            second: m.second,
            total: 0,
            own: false,
            by_urn: BTreeMap::new(),
            best_second_total: 0,
        });
        entry.total = entry.total.saturating_add(m.total);
        if m.own.is_some() {
            entry.own = true;
            entry.second = m.second;
            entry.best_second_total = u32::MAX;
        } else if m.total > entry.best_second_total {
            entry.best_second_total = m.total;
            entry.second = m.second;
        }
        for c in m.counts {
            let slot_c = entry
                .by_urn
                .entry(c.value_urn)
                .or_insert_with(|| (c.emoji, 0));
            slot_c.1 = slot_c.1.saturating_add(c.count);
        }
    }

    buckets
        .into_iter()
        .filter_map(|(slot, b)| {
            let mut breakdown: Vec<MomentEmojiCount> = b
                .by_urn
                .into_iter()
                .filter(|(_, (_, count))| *count > 0)
                .map(|(value_urn, (emoji, count))| MomentEmojiCount {
                    value_urn,
                    emoji,
                    count,
                })
                .collect();
            breakdown.sort_by(|a, b| {
                b.count
                    .cmp(&a.count)
                    .then_with(|| a.value_urn.cmp(&b.value_urn))
            });
            let top = breakdown.first()?;
            let pct = ((f64::from(b.second) / duration_sec) * 100.0).clamp(2.0, 98.0);
            Some(MomentMarkView {
                slot,
                second: b.second,
                pct,
                emoji: top.emoji.clone(),
                total: b.total,
                own: b.own,
                breakdown,
            })
        })
        .collect()
}

fn bucket_voices(store: &Store, urn: &str, duration_ms: u64) -> Vec<WaveVoiceDotView> {
    if duration_ms == 0 {
        return Vec::new();
    }
    let timed = read_list(
        store,
        &ListKey::TimedComments {
            urn: urn.to_owned(),
        },
    );
    let source = if !timed.items.is_empty() {
        timed.items
    } else {
        read_list(
            store,
            &ListKey::Comments {
                urn: urn.to_owned(),
            },
        )
        .items
    };

    let mut buckets: BTreeMap<u32, WaveVoiceDotView> = BTreeMap::new();
    for comment_urn in &source {
        let Some(slice) = store.get(&format!("comment:{comment_urn}")) else {
            continue;
        };
        let v = &slice.value;
        let Some(ts) = v.get("timestamp").and_then(Value::as_u64) else {
            continue;
        };
        if ts > duration_ms {
            continue;
        }
        let body = v
            .get("body")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or_default();
        if body.is_empty() {
            continue;
        }
        let ratio = ((ts as f64) / (duration_ms as f64)).clamp(0.0, 0.9999);
        let slot = ((ratio * f64::from(VOICE_SLOTS)) as u32).min(VOICE_SLOTS - 1);
        if let Some(existing) = buckets.get_mut(&slot) {
            existing.count = existing.count.saturating_add(1);
            continue;
        }
        let pct = (ratio * 100.0).clamp(1.0, 99.0);
        let username =
            non_empty(v.pointer("/user/username").and_then(Value::as_str)).unwrap_or_default();
        let avatar_url = non_empty(v.pointer("/user/avatar_url").and_then(Value::as_str));
        buckets.insert(
            slot,
            WaveVoiceDotView {
                slot,
                timestamp_ms: ts.min(u64::from(u32::MAX)) as u32,
                pct,
                avatar_url,
                username,
                body: body.to_owned(),
                count: 1,
            },
        );
    }

    buckets.into_values().collect()
}
