use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Slice, Store};
use sc_library::{ACTION_HISTORY_KEY, ActionHistoryItem, ActionHistoryState};
use serde::Serialize;
use tokio::task::AbortHandle;
use ts_rs::TS;

use crate::ui_gate::{Batch, run_projection};
use crate::ui_library::layout::{AuthSnap, read_slice};

pub const UI_ACTION_HISTORY_KEY: &str = "ui.action_history";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(optional_fields = nullable)]
pub struct ActionHistoryView {
    pub signed_in: bool,
    pub items: Vec<ActionHistoryItem>,
    pub has_more: bool,
    pub loading: bool,
    pub loading_more: bool,
    pub loaded: bool,
    pub error: Option<String>,
}

fn is_watched_key(key: &str) -> bool {
    matches!(key, ACTION_HISTORY_KEY | sc_auth::SLICE_KEY)
}

pub fn build_action_history(store: &Store) -> ActionHistoryView {
    let auth = read_slice::<AuthSnap>(store, sc_auth::SLICE_KEY);
    if !auth.logged_in {
        return ActionHistoryView::default();
    }
    let state = read_slice::<ActionHistoryState>(store, ACTION_HISTORY_KEY);
    ActionHistoryView {
        signed_in: true,
        has_more: state.next_cursor.is_some(),
        items: state.items,
        loading: state.loading,
        loading_more: state.loading_more,
        loaded: state.loaded,
        error: state.error,
    }
}

pub fn register(builder: &mut Builder) -> Slice<ActionHistoryView> {
    let slice = builder.slice(UI_ACTION_HISTORY_KEY, ActionHistoryView::default());
    builder.provide(slice.clone());
    slice
}

pub fn bind(app: &App, slice: Slice<ActionHistoryView>) -> AbortHandle {
    let store = app.store().clone();
    let drawing = app.watch_drawing();
    let last = Arc::new(Mutex::new(ActionHistoryView::default()));
    let initial = build_action_history(&store);
    if *drawing.borrow() {
        slice.set_if_changed(initial.clone());
        *last.lock().unwrap_or_else(PoisonError::into_inner) = initial;
    }
    app.runtime()
        .spawn(async move {
            let store_for_batch = store.clone();
            run_projection(store, drawing, move |batch| {
                let relevant = match &batch {
                    Batch::All => true,
                    Batch::Keys(keys) => keys.iter().any(|k| is_watched_key(k)),
                };
                if !relevant {
                    return;
                }
                let next = build_action_history(&store_for_batch);
                let mut guard = last.lock().unwrap_or_else(PoisonError::into_inner);
                if *guard != next {
                    slice.set_if_changed(next.clone());
                    *guard = next;
                }
            })
            .await;
        })
        .abort_handle()
}
