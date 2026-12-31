mod actions;
mod lists;
mod types;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Family, Slice, Store};
use serde_json::Value;
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, run_projection};
use crate::ui_voice::UI_ROUTE_KEY;

pub(crate) use self::lists::read_track_entity;
pub use self::types::{
    GLOBAL_SELECTION_LIST, SelectionBarView, SelectionClickArgs, SelectionExportArgs,
    SelectionListView, SelectionMode, UI_SELECTION_FAMILY, UI_SELECTION_KEY, selection_slice_key,
};

#[derive(Clone)]
pub struct SelectionSlices {
    pub(crate) bar: Slice<SelectionBarView>,
    pub(crate) lists: Family<SelectionListView>,
}

#[derive(Clone)]
pub(crate) struct SelectionController {
    inner: Arc<Mutex<SelectionState>>,
}

#[derive(Default)]
struct SelectionState {
    active_list: Option<String>,
    order: Vec<String>,
    picked: BTreeMap<String, bool>,
    anchor: Option<String>,
    last_route: String,
    slices: Option<SelectionSlices>,
}

impl SelectionController {
    fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(SelectionState::default())),
        }
    }

    fn attach(&self, slices: SelectionSlices) {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .slices = Some(slices);
    }

    pub(crate) fn is_picked(&self, urn: &str) -> bool {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .picked
            .contains_key(urn)
    }

    pub(crate) fn toggle_urn(&self, store: &Store, key: Option<&str>, urn: &str) -> bool {
        let list_id = key
            .map(lists::list_id_from_key)
            .filter(|s| !s.is_empty())
            .unwrap_or(GLOBAL_SELECTION_LIST);
        self.click(store, list_id, urn, SelectionMode::Toggle)
    }

    pub(crate) fn clear_if_active(&self) -> bool {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if guard.order.is_empty() {
            return false;
        }
        let prev = guard.active_list.take();
        guard.order.clear();
        guard.picked.clear();
        guard.anchor = None;
        let slices = guard.slices.clone();
        drop(guard);
        if let Some(slices) = slices {
            if let Some(list_id) = prev {
                slices.lists.remove(&list_id);
            }
            slices.bar.set_if_changed(SelectionBarView::default());
        }
        true
    }

    pub(crate) fn click(
        &self,
        store: &Store,
        list_id: &str,
        urn: &str,
        mode: SelectionMode,
    ) -> bool {
        if urn.is_empty() {
            return false;
        }
        let ordered = if mode == SelectionMode::Range {
            lists::ordered_urns_for_list(store, list_id)
        } else {
            Vec::new()
        };

        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if mode == SelectionMode::Click && guard.order.is_empty() {
            return false;
        }
        let switched_from = if guard.active_list.as_deref() != Some(list_id) {
            let prev = guard.active_list.replace(list_id.to_owned());
            guard.order.clear();
            guard.picked.clear();
            guard.anchor = None;
            prev
        } else {
            None
        };

        match mode {
            SelectionMode::Toggle | SelectionMode::Click => {
                if guard.picked.remove(urn).is_some() {
                    guard.order.retain(|u| u != urn);
                } else {
                    guard.picked.insert(urn.to_owned(), true);
                    guard.order.push(urn.to_owned());
                    guard.anchor = Some(urn.to_owned());
                }
            }
            SelectionMode::Range => {
                let anchor = guard.anchor.clone();
                if let Some(anchor_urn) = anchor
                    && let Some(a_idx) = ordered.iter().position(|u| u == &anchor_urn)
                    && let Some(b_idx) = ordered.iter().position(|u| u == urn)
                {
                    let (lo, hi) = if a_idx <= b_idx {
                        (a_idx, b_idx)
                    } else {
                        (b_idx, a_idx)
                    };
                    for item in &ordered[lo..=hi] {
                        if !guard.picked.contains_key(item) {
                            guard.picked.insert(item.clone(), true);
                            guard.order.push(item.clone());
                        }
                    }
                } else if !guard.picked.contains_key(urn) {
                    guard.picked.insert(urn.to_owned(), true);
                    guard.order.push(urn.to_owned());
                    guard.anchor = Some(urn.to_owned());
                }
            }
        }

        if guard.order.is_empty() {
            guard.active_list = None;
            guard.anchor = None;
        }

        let list_view = SelectionListView {
            picked: guard.picked.clone(),
            count: guard.order.len(),
            anchor: guard.anchor.clone(),
        };
        let count = guard.order.len();
        let can_add_playlist = guard.order.iter().any(|u| !sc_local::is_local_urn(u));
        let bar_view = if count > 0 {
            SelectionBarView {
                active_key: Some(selection_slice_key(list_id)),
                count,
                can_shuffle: true,
                can_queue: true,
                can_add_playlist,
                can_export: true,
            }
        } else {
            SelectionBarView::default()
        };
        let slices = guard.slices.clone();
        drop(guard);

        if let Some(slices) = slices {
            if let Some(prev) = switched_from {
                slices.lists.remove(&prev);
            }
            if count > 0 {
                slices.lists.set(list_id, list_view);
            } else {
                slices.lists.remove(list_id);
            }
            slices.bar.set_if_changed(bar_view);
        }
        true
    }

    pub(crate) fn peek_urns(&self) -> Vec<String> {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .order
            .clone()
    }

    pub(crate) fn take_urns(&self) -> Vec<String> {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let urns = std::mem::take(&mut guard.order);
        let prev = guard.active_list.take();
        guard.picked.clear();
        guard.anchor = None;
        let slices = guard.slices.clone();
        drop(guard);
        if let Some(slices) = slices {
            if let Some(list_id) = prev {
                slices.lists.remove(&list_id);
            }
            slices.bar.set_if_changed(SelectionBarView::default());
        }
        urns
    }

    fn on_route(&self, store: &Store) {
        let route = read_route(store);
        let changed = {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            if guard.last_route == route {
                false
            } else {
                guard.last_route = route;
                true
            }
        };
        if changed {
            self.clear_if_active();
        }
    }
}

pub(crate) fn register(app: &mut Builder) -> SelectionSlices {
    let slices = SelectionSlices {
        bar: app.slice(UI_SELECTION_KEY, SelectionBarView::default()),
        lists: app.family(UI_SELECTION_FAMILY),
    };
    app.provide(SelectionController::new());
    app.method("ui.selection_click", actions::selection_click);
    app.method("ui.selection_clear", actions::selection_clear);
    app.method("ui.selection_shuffle", actions::selection_shuffle);
    app.method("ui.selection_queue_next", actions::selection_queue_next);
    app.method("ui.selection_queue_end", actions::selection_queue_end);
    app.method("ui.selection_open_picker", actions::selection_open_picker);
    app.method("ui.selection_export", actions::selection_export);
    slices
}

pub(crate) fn bind(app: &App, slices: SelectionSlices) -> AbortHandle {
    let store = app.store().clone();
    let controller = app.state::<SelectionController>().clone();
    controller.attach(slices);
    let drawing = app.watch_drawing();

    app.runtime()
        .spawn(async move {
            run_projection(store.clone(), drawing, move |batch| {
                let hit = match &batch {
                    Batch::All => true,
                    Batch::Keys(keys) => keys.iter().any(|k| k == UI_ROUTE_KEY),
                };
                if hit {
                    controller.on_route(&store);
                }
            })
            .await;
        })
        .abort_handle()
}

fn read_route(store: &Store) -> String {
    store
        .get(UI_ROUTE_KEY)
        .and_then(|s| {
            s.value
                .get("pathname")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
        .unwrap_or_default()
}
