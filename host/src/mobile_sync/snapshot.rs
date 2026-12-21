use std::collections::BTreeMap;

use sc_api::{Api, Call};
use sc_library::{OWNED_KEY, SYNC_KEY};
use sc_link::Link;
use scd_mobile_sync::SyncSnapshot;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::Trigger;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
struct SyncBucketIn {
    #[serde(default)]
    kind: String,
    #[serde(default)]
    pending_count: u32,
    #[serde(default)]
    failed_count: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
struct SyncStatusIn {
    #[serde(default)]
    pending_count: u32,
    #[serde(default)]
    failed_count: u32,
    #[serde(default)]
    actions: Vec<SyncBucketIn>,
    #[serde(default)]
    pending_by_action: BTreeMap<String, u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
struct SyncViewIn {
    #[serde(default)]
    status: Option<SyncStatusIn>,
}

async fn ensure_mobile_linked(link: &Link, api: &Api) -> bool {
    let view = link.mobile().view();
    if !view.loaded && api.session().is_some() {
        link.mobile().refresh(false).await;
    }
    let view = link.mobile().view();
    view.linked && !view.relink_required
}

pub(super) async fn build_snapshot(
    store: &sc_app::Store,
    api: &Api,
    link: &Link,
    trigger: Trigger,
) -> Option<SyncSnapshot> {
    let force_fetch = !matches!(trigger, Trigger::Slice);
    let is_like = matches!(trigger, Trigger::Like);

    let sync = store
        .get(SYNC_KEY)
        .and_then(|msg| serde_json::from_value::<SyncViewIn>(msg.value.as_ref().clone()).ok());
    let status = sync.and_then(|s| s.status);
    let (pending_total, inline_by_action, fallback_by_action) = match status.as_ref() {
        Some(s) => {
            let total = s.pending_count.saturating_add(s.failed_count);
            (total, s.pending_by_action.clone(), fallback_actions(s))
        }
        None => (0, BTreeMap::new(), Value::Object(Map::new())),
    };

    let mobile_linked = if force_fetch || pending_total > 0 {
        ensure_mobile_linked(link, api).await
    } else {
        let view = link.mobile().view();
        view.linked && !view.relink_required
    };

    if !mobile_linked || (!force_fetch && pending_total == 0) {
        return Some(SyncSnapshot {
            mobile_linked,
            pending_total: 0,
            pending_by_action: Value::Object(Map::new()),
            last_run_at: None,
        });
    }

    if !force_fetch && !inline_by_action.is_empty() {
        let map = inline_by_action
            .into_iter()
            .map(|(k, v)| (k, Value::from(v)))
            .collect();
        return Some(SyncSnapshot {
            mobile_linked,
            pending_total,
            pending_by_action: Value::Object(map),
            last_run_at: None,
        });
    }

    let (mut total, mut by_action) = match api
        .call::<SyncStatusIn>(Call::get("/me/sync").quiet())
        .await
    {
        Ok(raw) if !raw.pending_by_action.is_empty() => {
            let map = raw
                .pending_by_action
                .into_iter()
                .map(|(k, v)| (k, Value::from(v)))
                .collect();
            (
                raw.pending_count.saturating_add(raw.failed_count),
                Value::Object(map),
            )
        }
        Ok(raw) => (
            raw.pending_count.saturating_add(raw.failed_count),
            fallback_actions(&raw),
        ),
        Err(_) => (pending_total, fallback_by_action),
    };

    if is_like
        && by_action
            .get("like_track")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            == 0
        && by_action
            .get("unlike_track")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            == 0
    {
        total = total.max(1);
        let mut map = by_action.as_object().cloned().unwrap_or_default();
        map.insert("like_track".to_owned(), Value::from(1));
        by_action = Value::Object(map);
    }

    Some(SyncSnapshot {
        mobile_linked,
        pending_total: total,
        pending_by_action: by_action,
        last_run_at: None,
    })
}

pub(super) fn read_owned_epoch(store: &sc_app::Store) -> Option<u64> {
    store
        .get(OWNED_KEY)
        .and_then(|msg| msg.value.get("epoch").and_then(Value::as_u64))
}

pub(super) fn owned_epoch_bumped(prev: Option<u64>, next: Option<u64>) -> bool {
    match (prev, next) {
        (Some(prev), Some(next)) => next > prev,
        (None, Some(next)) => next > 0,
        _ => false,
    }
}

fn fallback_actions(status: &SyncStatusIn) -> Value {
    let mut map = Map::new();
    for bucket in &status.actions {
        let count = bucket.pending_count.saturating_add(bucket.failed_count);
        if count > 0 && bucket.kind == "likes" {
            map.insert("like_track".to_owned(), Value::from(count));
        }
    }
    Value::Object(map)
}
