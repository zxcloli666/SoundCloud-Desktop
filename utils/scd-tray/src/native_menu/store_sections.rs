use sc_app::Store;
use sc_i18n::Lang;
use scd_native_ui::{ProgressTone, format_short_date, t, t_args};
use serde_json::Value;

use crate::native_menu::actions::{
    MenuActivityItem, MenuActivityKind, MenuRoom, MenuSleep, MenuStar,
};

pub(crate) fn read_activity(
    store: &Store,
    lang: Lang,
    now_ms: u64,
) -> (Vec<MenuActivityItem>, Option<MenuRoom>, Option<MenuSleep>) {
    let Some(slice) = store.get("ui.activity") else {
        return (Vec::new(), None, None);
    };
    let Some(items) = slice.value.get("items").and_then(Value::as_array) else {
        return (Vec::new(), None, None);
    };
    let mut bars = Vec::new();
    let mut room = None;
    let mut sleep = None;

    for raw in items {
        let kind = raw.get("kind").and_then(Value::as_str).unwrap_or("");
        if kind == "relocate" {
            continue;
        }
        if kind == "room" {
            if room.is_none() {
                let title = raw
                    .get("title")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .unwrap_or_else(|| t(lang, "tray.activity_room"));
                let online_count = raw.get("online_count").and_then(Value::as_u64).unwrap_or(0);
                room = Some(MenuRoom {
                    title,
                    online_count,
                });
            }
            continue;
        }
        if kind == "sleep" {
            if sleep.is_none()
                && let Some(sk) = raw.get("sleep_kind").and_then(Value::as_str)
            {
                let ends_at_ms = raw.get("sleep_ends_at").and_then(Value::as_u64);
                let end_of_track = sk == "track";
                let remaining_secs = ends_at_ms
                    .map(|e| e.saturating_sub(now_ms) / 1000)
                    .unwrap_or(0);
                sleep = Some(MenuSleep {
                    end_of_track,
                    ends_at_ms,
                    remaining_secs,
                });
            }
            continue;
        }
        if bars.len() < 3
            && let Some(bar) = parse_activity_bar(raw, kind, lang)
        {
            bars.push(bar);
        }
    }
    (bars, room, sleep)
}

fn parse_activity_bar(raw: &Value, kind_str: &str, lang: Lang) -> Option<MenuActivityItem> {
    let kind = match kind_str {
        "bulk" => MenuActivityKind::Bulk,
        "sync" => MenuActivityKind::Sync,
        "import" => MenuActivityKind::Import,
        "auto_sync" => MenuActivityKind::AutoSync,
        "upload" => MenuActivityKind::Upload,
        "export" => MenuActivityKind::Export,
        "scan" => MenuActivityKind::Scan,
        "update" => MenuActivityKind::Update,
        _ => return None,
    };
    let status = raw
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("active");
    let tone = match raw.get("tone").and_then(Value::as_str) {
        Some("danger") => ProgressTone::Bad,
        Some("accent") => ProgressTone::Accent,
        _ => ProgressTone::Info,
    };
    let title_raw = raw
        .get("title")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let title = match kind {
        MenuActivityKind::Bulk => t(lang, "tray.activity_downloads"),
        MenuActivityKind::Sync => {
            if status == "error" {
                t(lang, "tray.activity_sync_error")
            } else {
                t(lang, "tray.activity_sync")
            }
        }
        MenuActivityKind::Import => t(lang, "tray.activity_import"),
        MenuActivityKind::AutoSync => title_raw
            .map(str::to_owned)
            .unwrap_or_else(|| t(lang, "tray.activity_auto_sync")),
        MenuActivityKind::Upload => title_raw
            .map(str::to_owned)
            .unwrap_or_else(|| t(lang, "tray.activity_upload")),
        MenuActivityKind::Export => match status {
            "stopping" => t(lang, "tray.activity_export_stopping"),
            "preparing" => t(lang, "tray.activity_export_preparing"),
            _ => t(lang, "tray.activity_export_progress"),
        },
        MenuActivityKind::Scan => t(lang, "tray.activity_scan"),
        MenuActivityKind::Update => t(lang, "tray.activity_update"),
    };
    let done = raw.get("done").and_then(Value::as_u64).unwrap_or(0);
    let total = raw.get("total").and_then(Value::as_u64).filter(|n| *n > 0);
    let pending = raw.get("pending").and_then(Value::as_u64).unwrap_or(0);
    let pct = raw.get("pct").and_then(Value::as_u64);
    let value_text = match kind {
        MenuActivityKind::Bulk | MenuActivityKind::Scan | MenuActivityKind::Import => {
            total.map(|tot| format!("{done} / {tot}"))
        }
        MenuActivityKind::Export => (status != "preparing")
            .then(|| total.map(|tot| format!("{done} / {tot}")))
            .flatten(),
        MenuActivityKind::Sync => {
            if status != "error" && pending > 0 {
                let c = pending.to_string();
                Some(t_args(lang, "tray.activity_sync_left", &[("count", &c)]))
            } else {
                None
            }
        }
        MenuActivityKind::Upload | MenuActivityKind::Update => pct.map(|p| format!("{p}%")),
        MenuActivityKind::AutoSync => None,
    };
    let ratio = raw.get("ratio").and_then(Value::as_f64).map(|r| r as f32);
    let indeterminate = raw
        .get("indeterminate")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let can_cancel = raw
        .get("can_cancel")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let can_retry = raw
        .get("can_retry")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let id = raw.get("id").and_then(Value::as_str).map(str::to_owned);
    Some(MenuActivityItem {
        kind,
        id,
        title,
        value_text,
        ratio,
        indeterminate,
        tone,
        error: status == "error",
        clickable: matches!(kind, MenuActivityKind::Bulk | MenuActivityKind::Import),
        can_cancel,
        can_retry,
    })
}

pub(crate) fn read_star(store: &Store, lang: Lang, now_ms: u64) -> MenuStar {
    let Some(slice) = store.get("pay.subscription") else {
        return MenuStar::Free { trial_days: None };
    };
    let v = &slice.value;
    let premium = v.get("premium").and_then(Value::as_bool).unwrap_or(false);
    let until_sec = v.get("premium_until").and_then(Value::as_i64).unwrap_or(0);
    if !premium {
        let ended = v.get("last_ended_at").and_then(Value::as_i64).is_some()
            || (until_sec > 0 && (until_sec as u64).saturating_mul(1000) <= now_ms);
        if ended {
            return MenuStar::Expired;
        }
        let trial_days = v
            .get("trial")
            .filter(|tr| {
                tr.get("available")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
            })
            .and_then(|tr| tr.get("days")?.as_i64())
            .filter(|d| *d > 0);
        return MenuStar::Free { trial_days };
    }
    let period_days = v
        .get("renewal")
        .and_then(|r| r.get("period_days")?.as_i64())
        .unwrap_or(30)
        .max(1);
    let issue = v
        .get("status")
        .and_then(|st| st.get("kind")?.as_str())
        .filter(|k| matches!(*k, "relink" | "confirm"));
    let diff_ms = if until_sec > 0 {
        until_sec.saturating_mul(1000) - now_ms as i64
    } else {
        0
    };
    let days_left = if until_sec > 0 && diff_ms > 0 {
        ((diff_ms + 86_399_999) / 86_400_000) as u64
    } else {
        0
    };
    let ratio = if until_sec > 0 {
        (days_left as f32 / period_days as f32).clamp(0.06, 1.0)
    } else {
        1.0
    };
    let urgent = issue.is_some() || (until_sec > 0 && days_left <= 3);
    let subtitle = match issue {
        Some("relink") => t(lang, "tray.star_relink"),
        Some("confirm") => t(lang, "tray.star_confirm"),
        _ if until_sec > 0 => {
            let date = format_short_date(lang, (until_sec as u64).saturating_mul(1000));
            t_args(lang, "tray.star_active_until", &[("date", &date)])
        }
        _ => t(lang, "tray.star"),
    };
    let days_short = if until_sec > 0 {
        let d = days_left.to_string();
        Some(t_args(lang, "tray.star_days_short", &[("days", &d)]))
    } else {
        None
    };
    MenuStar::Active {
        subtitle,
        days_short,
        ratio,
        urgent,
    }
}
