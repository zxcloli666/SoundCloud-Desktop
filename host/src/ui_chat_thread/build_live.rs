use chrono::{Datelike, Duration as ChronoDuration, Local, TimeZone};
use sc_app::Store;
use sc_chat::Millis;
use sc_chat_app::{
    CONFIG_KEY, CONV_FAMILY, ChatPublic, ChatPublicGate, LIST_KEY, MEMBERS_FAMILY, MSG_FAMILY,
    PUBLIC_KEY, THREAD_FAMILY,
};
use sc_rooms::{CHAT_KEY as ROOM_CHAT_KEY, RoomPhase, RoomState, STATE_KEY as ROOM_STATE_KEY};
use serde_json::Value;

use crate::ui_chat::build::read_slice;
use crate::ui_chat::time::soon_time;

use super::state::RoomWatch;
use super::types::{ChatRoomPreviewView, ChatThreadClockView};

const MUTE_RING_FALLBACK_MS: i64 = 3_600_000;

pub(crate) fn scan_expiring_msgs(store: &Store) -> bool {
    let snap = store.snapshot(&[MSG_FAMILY.to_owned()]);
    snap.slices
        .iter()
        .any(|s| s.value.get("expires_at").is_some_and(|v| !v.is_null()))
}

fn ceil_secs(ms: i64) -> u32 {
    (ms.max(0) as u64).div_ceil(1000) as u32
}

pub(crate) fn keys_have_expiring(store: &Store, keys: &[String]) -> bool {
    keys.iter().any(|k| {
        k.starts_with(MSG_FAMILY)
            && store
                .get(k)
                .is_some_and(|s| s.value.get("expires_at").is_some_and(|v| !v.is_null()))
    })
}

pub(crate) fn initial_clock(now: Millis) -> ChatThreadClockView {
    let dt = Local
        .timestamp_millis_opt(now)
        .single()
        .unwrap_or_else(Local::now);
    ChatThreadClockView {
        today_key: dt.format("%Y-%m-%d").to_string(),
        yesterday_key: (dt - ChronoDuration::days(1))
            .format("%Y-%m-%d")
            .to_string(),
        this_year: dt.year(),
        ..ChatThreadClockView::default()
    }
}

pub(crate) fn build_clock(store: &Store, now: Millis, has_expiring: bool) -> ChatThreadClockView {
    let mut base = initial_clock(now);

    let public = read_slice::<ChatPublic>(store, PUBLIC_KEY).unwrap_or_default();
    let slow_left_s = public
        .next_send_at
        .map_or(0, |at| ceil_secs(at.saturating_sub(now)));
    let mute_left_ms = public
        .muted_until
        .map_or(0, |at| at.saturating_sub(now).max(0));
    let mute_left_s = ceil_secs(mute_left_ms);
    let mute_progress_milli = if mute_left_ms > 0 {
        let clamped = mute_left_ms.clamp(0, MUTE_RING_FALLBACK_MS);
        ((clamped.saturating_mul(1000)) / MUTE_RING_FALLBACK_MS) as u16
    } else {
        0
    };
    let gate_until = match &public.gate {
        Some(ChatPublicGate::Muted { until }) => *until,
        _ => None,
    };
    let gate_left_s = gate_until.map_or(0, |at| ceil_secs(at.saturating_sub(now)));
    let newcomer_left_s = public
        .newcomer_until
        .map_or(0, |at| ceil_secs(at.saturating_sub(now)));
    let expiry_now_ms = if has_expiring {
        (now / 30_000) * 30_000
    } else {
        0
    };

    base.public_slow_left_s = slow_left_s;
    base.public_slow_total_s = public.slow_mode_s;
    base.public_mute_left_s = mute_left_s;
    base.public_mute_progress_milli = mute_progress_milli;
    base.public_mute_until = public.muted_until.map(|u| soon_time(u, now));
    base.public_gate_left_s = gate_left_s;
    base.public_gate_until = gate_until.map(|u| soon_time(u, now));
    base.public_newcomer_left_s = newcomer_left_s;
    base.expiry_now_ms = expiry_now_ms;
    base
}

pub(crate) fn build_room_preview(
    store: &Store,
    code: &str,
    watch: &RoomWatch,
) -> ChatRoomPreviewView {
    let here = read_slice::<RoomState>(store, ROOM_STATE_KEY).is_some_and(|r| {
        matches!(r.phase, RoomPhase::Live | RoomPhase::Reconnecting)
            && r.code
                .as_deref()
                .is_some_and(|c| c.eq_ignore_ascii_case(code))
    });
    if watch.closed {
        return ChatRoomPreviewView {
            code: code.to_owned(),
            live: false,
            here,
            ..ChatRoomPreviewView::default()
        };
    }
    match &watch.preview {
        Some(p) => ChatRoomPreviewView {
            code: code.to_owned(),
            live: p.alive,
            full: p.alive && p.capacity > 0 && p.listeners >= p.capacity,
            here,
            loading: false,
            joining: watch.joining,
            title: p.title.clone(),
            host: Some(p.host.name.clone()),
            host_star: p.star_host,
            listeners: p.listeners,
            capacity: p.capacity,
            track_title: p.track.as_ref().map(|t| t.title.clone()),
            track_artist: p.track.as_ref().and_then(|t| t.artist.clone()),
            track_art: p.track.as_ref().and_then(|t| t.artwork_url.clone()),
            cover_url: p.cover.as_ref().map(|c| c.url.clone()),
        },
        None => ChatRoomPreviewView {
            code: code.to_owned(),
            live: true,
            here,
            loading: watch.loading,
            joining: watch.joining,
            ..ChatRoomPreviewView::default()
        },
    }
}

pub(crate) fn has_open_thread_key(keys: &[String]) -> bool {
    keys.iter().any(|k| {
        k.starts_with(THREAD_FAMILY)
            || k.starts_with(MSG_FAMILY)
            || k == PUBLIC_KEY
            || k == LIST_KEY
            || k.starts_with(CONV_FAMILY)
            || k.starts_with(MEMBERS_FAMILY)
            || k == ROOM_STATE_KEY
            || k == ROOM_CHAT_KEY
            || k == CONFIG_KEY
            || k.starts_with("list:followings")
            || k.starts_with("list:searchStrip")
            || k.starts_with("user:")
    })
}

pub(crate) fn non_empty(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}
