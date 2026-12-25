mod build;
mod inputs;
mod types;

use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Slice};
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, run_projection};
use crate::ui_import::UI_UPLOAD_DIALOG_KEY;
pub use build::build_activity;
pub use types::{
    ActivityItem, ActivityKind, ActivityStatus, ActivityTone, ActivityView, UI_ACTIVITY_KEY,
};

fn item_structurally_equal(a: &ActivityItem, b: &ActivityItem) -> bool {
    a.kind == b.kind
        && a.status == b.status
        && a.tone == b.tone
        && a.title == b.title
        && a.subtitle == b.subtitle
        && a.badge == b.badge
        && a.id == b.id
        && a.total == b.total
        && a.pending == b.pending
        && a.online_count == b.online_count
        && a.indeterminate == b.indeterminate
        && a.can_cancel == b.can_cancel
        && a.can_retry == b.can_retry
        && a.sleep_kind == b.sleep_kind
        && a.sleep_ends_at == b.sleep_ends_at
}

pub fn should_publish(prev: &ActivityView, next: &ActivityView) -> bool {
    if prev == next {
        return false;
    }
    if prev.items.len() != next.items.len()
        || prev.has_error != next.has_error
        || prev.lead_kind != next.lead_kind
    {
        return true;
    }
    for (a, b) in prev.items.iter().zip(&next.items) {
        if !item_structurally_equal(a, b) {
            return true;
        }
        if a.done != b.done && (b.done == 0 || b.total == Some(b.done)) {
            return true;
        }
        if (a.failed == 0) != (b.failed == 0) || (a.skipped == 0) != (b.skipped == 0) {
            return true;
        }
        if a.pct != b.pct {
            return true;
        }
        if b.total.is_none() && (a.done != b.done || a.failed != b.failed || a.skipped != b.skipped)
        {
            return true;
        }
    }
    false
}

fn is_activity_key(key: &str) -> bool {
    matches!(
        key,
        sc_cache::BULK_KEY
            | sc_library::SYNC_KEY
            | sc_import::STATE_KEY
            | sc_import::SYNC_KEY
            | sc_library::UPLOADS_KEY
            | UI_UPLOAD_DIALOG_KEY
            | sc_library::EXPORT_KEY
            | sc_local::IMPORT_KEY
            | scd_storage::SLICE_KEY
            | scd_updater::SLICE_KEY
            | scd_lyrics_align::MODEL_KEY
            | scd_lyrics_align::JOBS_KEY
            | sc_rooms::STATE_KEY
            | sc_player::SLEEP_KEY
    ) || key.starts_with(sc_library::UPLOAD_FAMILY)
}

pub fn register(builder: &mut Builder) -> Slice<ActivityView> {
    let slice = builder.slice(UI_ACTIVITY_KEY, ActivityView::default());
    builder.provide(slice.clone());
    slice
}

pub fn refresh(app: &App) {
    let next = build_activity(app.store());
    app.state::<Slice<ActivityView>>().set_if_changed(next);
}

pub fn bind(app: &App, slice: Slice<ActivityView>) -> AbortHandle {
    let store = app.store().clone();
    let drawing = app.watch_drawing();
    let last = Arc::new(Mutex::new(ActivityView::default()));
    let initial = build_activity(&store);
    if *drawing.borrow() {
        slice.set_if_changed(initial.clone());
        *last.lock().unwrap_or_else(PoisonError::into_inner) = initial;
    }
    app.runtime()
        .spawn(async move {
            let store_for_batch = store.clone();
            run_projection(store, drawing, move |batch| {
                let force = match &batch {
                    Batch::All => true,
                    Batch::Keys(keys) => {
                        if !keys.iter().any(|k| is_activity_key(k)) {
                            return;
                        }
                        false
                    }
                };
                let next = build_activity(&store_for_batch);
                let mut guard = last.lock().unwrap_or_else(PoisonError::into_inner);
                if (force || should_publish(&guard, &next)) && *guard != next {
                    slice.set_if_changed(next.clone());
                    *guard = next;
                }
            })
            .await;
        })
        .abort_handle()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_item(kind: ActivityKind, done: u64, total: Option<u64>) -> ActivityItem {
        let (ratio, pct) = match total {
            Some(t) if t > 0 => (
                Some((done as f64 / t as f64).clamp(0.0, 1.0)),
                Some(((done * 100) / t).min(100) as u32),
            ),
            _ => (Some(0.0), None),
        };
        ActivityItem {
            kind,
            status: ActivityStatus::Active,
            tone: ActivityTone::Info,
            title: None,
            subtitle: None,
            badge: None,
            id: None,
            done,
            total,
            failed: 0,
            skipped: 0,
            pending: 0,
            online_count: 0,
            ratio,
            pct,
            indeterminate: total.is_none(),
            can_cancel: true,
            can_retry: false,
            sleep_kind: None,
            sleep_ends_at: None,
        }
    }

    fn view_of(items: Vec<ActivityItem>) -> ActivityView {
        let lead = items.first();
        ActivityView {
            lead_kind: lead.map(|i| i.kind),
            lead_ratio: lead.and_then(|i| i.ratio),
            lead_pct: lead.and_then(|i| i.pct),
            has_error: items.iter().any(|i| i.status == ActivityStatus::Error),
            total_count: items.len(),
            items,
        }
    }

    #[test]
    fn coalesces_sub_percent_ticks_and_keeps_transitions() {
        let mk = |done| make_item(ActivityKind::Export, done, Some(2000));
        let start = view_of(vec![mk(0)]);
        let tick_1 = view_of(vec![mk(1)]);
        let tick_19 = view_of(vec![mk(19)]);
        let tick_20 = view_of(vec![mk(20)]);
        let tick_21 = view_of(vec![mk(21)]);
        let finish = view_of(vec![mk(2000)]);

        assert!(!should_publish(&start, &start));
        assert!(!should_publish(&start, &tick_1));
        assert!(!should_publish(&tick_1, &tick_19));
        assert!(should_publish(&tick_19, &tick_20));
        assert!(!should_publish(&tick_20, &tick_21));
        assert!(should_publish(&tick_21, &finish));

        let mut first_fail = tick_21.clone();
        first_fail.items[0].failed = 1;
        assert!(should_publish(&tick_21, &first_fail));
        let mut more_fail = first_fail.clone();
        more_fail.items[0].failed = 2;
        assert!(!should_publish(&first_fail, &more_fail));

        let mut first_skip = tick_21.clone();
        first_skip.items[0].skipped = 1;
        assert!(should_publish(&tick_21, &first_skip));

        let mut stopping = tick_21.clone();
        stopping.items[0].status = ActivityStatus::Stopping;
        stopping.items[0].can_cancel = false;
        assert!(should_publish(&tick_21, &stopping));

        let sleep = || make_item(ActivityKind::Sleep, 0, None);
        assert!(!should_publish(
            &view_of(vec![mk(1), sleep()]),
            &view_of(vec![mk(19), sleep()]),
        ));
        assert!(should_publish(
            &view_of(vec![mk(19), sleep()]),
            &view_of(vec![mk(20), sleep()]),
        ));
    }

    #[test]
    fn sync_phases_map_to_calm_waiting_or_error_items() {
        let parse = |val: serde_json::Value| {
            let view: inputs::SyncViewIn = serde_json::from_value(val).unwrap();
            build::build_sync_item(view)
        };

        let (delayed, delayed_err) = parse(serde_json::json!({
            "phase": "delayed",
            "cooling": false,
            "failed_only": 0,
            "status": { "pending_count": 27, "delayed_count": 27, "dead_count": 0 }
        }))
        .unwrap();
        assert!(!delayed_err);
        assert_eq!(delayed.status, ActivityStatus::Waiting);
        assert_eq!(delayed.tone, ActivityTone::Warn);
        assert_eq!(delayed.pending, 27);
        assert!(!delayed.can_retry);
        assert_eq!(delayed.ratio, None);

        let (failed, failed_err) = parse(serde_json::json!({
            "phase": "failed",
            "cooling": false,
            "failed_only": 3,
            "status": { "pending_count": 0, "delayed_count": 0, "dead_count": 0 }
        }))
        .unwrap();
        assert!(!failed_err);
        assert_eq!(failed.status, ActivityStatus::Waiting);
        assert_eq!(failed.pending, 3);
        assert!(!failed.can_retry);
        assert!(failed.indeterminate);

        let (dead, dead_err) = parse(serde_json::json!({
            "phase": "dead",
            "cooling": false,
            "failed_only": 0,
            "status": { "pending_count": 0, "delayed_count": 0, "dead_count": 2 }
        }))
        .unwrap();
        assert!(dead_err);
        assert_eq!(dead.status, ActivityStatus::Error);
        assert_eq!(dead.tone, ActivityTone::Danger);
        assert_eq!(dead.pending, 2);
        assert!(dead.can_retry);

        let (relogin, relogin_err) = parse(serde_json::json!({
            "phase": "relogin",
            "cooling": false,
            "failed_only": 0,
            "status": { "pending_count": 0, "delayed_count": 0, "dead_count": 0 }
        }))
        .unwrap();
        assert!(relogin_err);
        assert_eq!(relogin.status, ActivityStatus::Error);
        assert_eq!(relogin.tone, ActivityTone::Warn);
        assert!(!relogin.can_retry);

        let synced = parse(serde_json::json!({
            "phase": "synced",
            "cooling": false,
            "failed_only": 0,
            "status": { "pending_count": 0, "delayed_count": 0, "dead_count": 0 }
        }));
        assert!(synced.is_none());
    }
}
