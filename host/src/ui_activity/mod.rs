mod build;
mod inputs;
mod types;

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
    if *drawing.borrow() {
        slice.set_if_changed(build_activity(&store));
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
                if force || slice.read(|current| should_publish(current, &next)) {
                    slice.set_if_changed(next);
                }
            })
            .await;
        })
        .abort_handle()
}

#[cfg(test)]
mod tests;
