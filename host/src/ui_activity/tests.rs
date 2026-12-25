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
