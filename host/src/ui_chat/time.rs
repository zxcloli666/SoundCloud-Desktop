use chrono::{DateTime, Datelike, Duration as ChronoDuration, Local, LocalResult, TimeZone};
use sc_chat::{DEVICE_AGE_RULE_MS, Millis};

use super::types_actions::{
    ChatCountdownView, ChatDeviceErrorCode, ChatErrorCode, ChatRelativeTime, ChatRowTimeKind,
    ChatSoonTimeView, ChatSpanPart, ChatSpanUnit,
};

pub(crate) const MINUTE_MS: i64 = 60_000;
pub(crate) const HOUR_MS: i64 = 60 * MINUTE_MS;
pub(crate) const DAY_MS: i64 = 24 * HOUR_MS;
const WEEKDAY_WINDOW_MS: i64 = 6 * DAY_MS;

fn local_dt(ms: Millis) -> Option<DateTime<Local>> {
    Local.timestamp_millis_opt(ms).single()
}

fn same_local_day(a: Millis, b: Millis) -> bool {
    match (local_dt(a), local_dt(b)) {
        (Some(da), Some(db)) => da.date_naive() == db.date_naive(),
        _ => a / DAY_MS == b / DAY_MS,
    }
}

pub(crate) fn row_time_kind(ts: Millis, now: Millis) -> ChatRowTimeKind {
    if same_local_day(ts, now) {
        return ChatRowTimeKind::Clock;
    }
    if now.saturating_sub(ts) < WEEKDAY_WINDOW_MS {
        return ChatRowTimeKind::Weekday;
    }
    match (local_dt(ts), local_dt(now)) {
        (Some(dt), Some(dn)) if dt.year() == dn.year() => ChatRowTimeKind::Day,
        _ => ChatRowTimeKind::Date,
    }
}

pub(crate) fn next_local_midnight(now: Millis) -> Millis {
    let Some(dn) = local_dt(now) else {
        return ((now / DAY_MS) + 1) * DAY_MS;
    };
    let Some(next_date) = dn.date_naive().succ_opt() else {
        return now.saturating_add(DAY_MS);
    };
    let Some(naive) = next_date.and_hms_opt(0, 0, 0) else {
        return now.saturating_add(DAY_MS);
    };
    match Local.from_local_datetime(&naive) {
        LocalResult::Single(dt) | LocalResult::Ambiguous(dt, _) => {
            dt.timestamp_millis().max(now.saturating_add(1000))
        }
        LocalResult::None => (dn + ChronoDuration::days(1)).timestamp_millis(),
    }
}

pub(crate) fn next_row_time_change(
    ts: Millis,
    kind: ChatRowTimeKind,
    now: Millis,
) -> Option<Millis> {
    match kind {
        ChatRowTimeKind::Clock => Some(next_local_midnight(now)),
        ChatRowTimeKind::Weekday => Some(ts.saturating_add(WEEKDAY_WINDOW_MS).max(now + 1000)),
        ChatRowTimeKind::Day => Some(next_local_midnight(now)),
        ChatRowTimeKind::Date => None,
    }
}

pub(crate) fn soon_time(at: Millis, now: Millis) -> ChatSoonTimeView {
    if same_local_day(at, now) {
        return ChatSoonTimeView::Clock { at };
    }
    if same_local_day(at, now.saturating_add(DAY_MS)) {
        return ChatSoonTimeView::TomorrowClock { at };
    }
    ChatSoonTimeView::DateTime { at }
}

pub(crate) fn seen_time(at: Millis, now: Millis, is_current: bool) -> ChatRelativeTime {
    if is_current {
        return ChatRelativeTime::Now;
    }
    let ago = now.saturating_sub(at);
    if ago < 2 * MINUTE_MS {
        return ChatRelativeTime::Now;
    }
    if ago < HOUR_MS {
        return ChatRelativeTime::Minutes {
            count: (ago / MINUTE_MS) as i32,
        };
    }
    if ago < DAY_MS {
        return ChatRelativeTime::Hours {
            count: (ago / HOUR_MS) as i32,
        };
    }
    if ago < 30 * DAY_MS {
        return ChatRelativeTime::Days {
            count: (ago / DAY_MS) as i32,
        };
    }
    ChatRelativeTime::Date { at }
}

pub(crate) fn added_time(at: Millis, now: Millis) -> ChatRelativeTime {
    let ago = now.saturating_sub(at).max(0);
    if ago < HOUR_MS {
        return ChatRelativeTime::Minutes {
            count: (ago / MINUTE_MS) as i32,
        };
    }
    if same_local_day(at, now) {
        return ChatRelativeTime::TodayClock { at };
    }
    ChatRelativeTime::DateTime { at }
}

pub(crate) fn ring_progress_milli(created_at: Millis, now: Millis) -> u16 {
    let elapsed = now.saturating_sub(created_at).clamp(0, DEVICE_AGE_RULE_MS);
    ((elapsed.saturating_mul(1000)) / DEVICE_AGE_RULE_MS.max(1)) as u16
}

fn span_parts(remaining_ms: i64) -> Vec<ChatSpanPart> {
    let left = remaining_ms.max(MINUTE_MS);
    let all = [
        ChatSpanPart {
            unit: ChatSpanUnit::Day,
            count: (left / DAY_MS) as u32,
        },
        ChatSpanPart {
            unit: ChatSpanUnit::Hour,
            count: ((left % DAY_MS) / HOUR_MS) as u32,
        },
        ChatSpanPart {
            unit: ChatSpanUnit::Minute,
            count: ((left % HOUR_MS) / MINUTE_MS).max(1) as u32,
        },
    ];
    let first = all.iter().position(|p| p.count > 0).unwrap_or(2);
    all[first..(first + 2).min(all.len())]
        .iter()
        .copied()
        .filter(|p| p.count > 0)
        .collect()
}

pub(crate) fn countdown(target_at: Millis, total_ms: i64, now: Millis) -> ChatCountdownView {
    let remaining = target_at.saturating_sub(now);
    let expired = remaining <= 0;
    let clamped = remaining.clamp(0, total_ms.max(1));
    let elapsed = total_ms.saturating_sub(clamped).max(0);
    let progress_milli = ((elapsed.saturating_mul(1000)) / total_ms.max(1)) as u16;
    let parts = span_parts(remaining.max(0));
    let short = parts.first().copied().unwrap_or(ChatSpanPart {
        unit: ChatSpanUnit::Minute,
        count: 1,
    });
    ChatCountdownView {
        target_at,
        expired,
        progress_milli,
        parts,
        short,
    }
}

pub(crate) fn classify_chat_error(raw: &str) -> ChatErrorCode {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("unavailable") {
        ChatErrorCode::Unavailable
    } else if lower.contains("request_limit") {
        ChatErrorCode::RequestLimit
    } else if lower.contains("too_young") {
        ChatErrorCode::TooYoung
    } else if lower.contains("send_limited") {
        ChatErrorCode::SendLimited
    } else if lower.contains("slow_mode") {
        ChatErrorCode::SlowMode
    } else if lower.contains("busy") {
        ChatErrorCode::Busy
    } else if lower.contains("offline") {
        ChatErrorCode::Offline
    } else if lower.contains("disabled") {
        ChatErrorCode::Disabled
    } else if lower.contains("send_paused") {
        ChatErrorCode::SendPaused
    } else if lower.contains("muted") {
        ChatErrorCode::Muted
    } else if lower.contains("not_member") {
        ChatErrorCode::NotMember
    } else {
        ChatErrorCode::Generic
    }
}

pub(crate) fn classify_device_error(raw: &str) -> ChatDeviceErrorCode {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("too_young") {
        ChatDeviceErrorCode::TooYoung
    } else if lower.contains("not_found") {
        ChatDeviceErrorCode::NotFound
    } else if lower.contains("offline") {
        ChatDeviceErrorCode::Offline
    } else if lower.contains("busy") {
        ChatDeviceErrorCode::Busy
    } else if lower.contains("device_revoked") || lower.contains("revoked") {
        ChatDeviceErrorCode::Revoked
    } else if lower.contains("disabled") {
        ChatDeviceErrorCode::Disabled
    } else {
        ChatDeviceErrorCode::Generic
    }
}

#[cfg(test)]
mod tests {
    use chrono::Local;

    use super::*;

    fn sample_now() -> Millis {
        Local
            .with_ymd_and_hms(2026, 6, 15, 14, 30, 0)
            .single()
            .unwrap()
            .timestamp_millis()
    }

    #[test]
    fn row_time_kind_boundaries() {
        let n = sample_now();
        assert_eq!(row_time_kind(n - 60_000, n), ChatRowTimeKind::Clock);
        assert_eq!(row_time_kind(n - DAY_MS, n), ChatRowTimeKind::Weekday);
        assert_eq!(row_time_kind(n - 5 * DAY_MS, n), ChatRowTimeKind::Weekday);
        assert_eq!(row_time_kind(n - 7 * DAY_MS, n), ChatRowTimeKind::Day);
        assert_eq!(row_time_kind(n - 365 * DAY_MS, n), ChatRowTimeKind::Date);
        let mid = next_local_midnight(n);
        assert!(mid > n);
        assert_eq!(
            next_row_time_change(n - 60_000, ChatRowTimeKind::Clock, n),
            Some(mid)
        );
        assert_eq!(
            next_row_time_change(n - 365 * DAY_MS, ChatRowTimeKind::Date, n),
            None
        );
    }

    #[test]
    fn countdown_relative_and_error_rules() {
        let n = sample_now();
        let active = countdown(n + 2 * DAY_MS + 3 * HOUR_MS, DEVICE_AGE_RULE_MS, n);
        assert!(!active.expired && active.parts.len() == 2);
        assert_eq!(active.short.unit, ChatSpanUnit::Day);
        assert_eq!(active.short.count, 2);
        let done = countdown(n - 1000, DEVICE_AGE_RULE_MS, n);
        assert!(done.expired && done.progress_milli == 1000);
        assert_eq!(seen_time(n - 30_000, n, false), ChatRelativeTime::Now);
        assert_eq!(
            seen_time(n - 5 * MINUTE_MS, n, false),
            ChatRelativeTime::Minutes { count: 5 }
        );
        assert_eq!(
            seen_time(n - 40 * DAY_MS, n, false),
            ChatRelativeTime::Date {
                at: n - 40 * DAY_MS
            }
        );
        assert_eq!(
            added_time(n - 10 * MINUTE_MS, n),
            ChatRelativeTime::Minutes { count: 10 }
        );
        assert_eq!(
            soon_time(n + HOUR_MS, n),
            ChatSoonTimeView::Clock { at: n + HOUR_MS }
        );
        assert_eq!(
            soon_time(n + DAY_MS, n),
            ChatSoonTimeView::TomorrowClock { at: n + DAY_MS }
        );
        assert_eq!(
            classify_chat_error("send_limited"),
            ChatErrorCode::SendLimited
        );
        assert_eq!(classify_chat_error("offline"), ChatErrorCode::Offline);
        assert_eq!(classify_chat_error("other"), ChatErrorCode::Generic);
        assert_eq!(
            classify_device_error("device_revoked"),
            ChatDeviceErrorCode::Revoked
        );
        assert_eq!(
            classify_device_error("not_found"),
            ChatDeviceErrorCode::NotFound
        );
    }
}
