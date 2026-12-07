use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Slice, Store};
use sc_library::{Library, ListKey, RELEASES_EVENT};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;
use ts_rs::TS;

use crate::ui_collection::helpers::set_if_changed;
use crate::ui_gate::{Batch, run_projection};
use crate::ui_library::layout::{AuthSnap, read_list, read_slice};

pub const UI_LIBRARY_BADGE_KEY: &str = "ui.library_badge";

const MAX_BADGE: usize = 99;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct LibraryBadgeView {
    #[ts(type = "number")]
    pub count: usize,
    pub label: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReleaseAnnouncement {
    #[serde(default)]
    urns: Vec<String>,
}

#[derive(Default)]
struct BadgeState {
    list_open: bool,
    pending_urns: HashSet<String>,
    slice: Option<Slice<LibraryBadgeView>>,
}

#[derive(Clone, Default)]
struct BadgeController {
    inner: Arc<Mutex<BadgeState>>,
    publish_mu: Arc<Mutex<()>>,
}

impl BadgeController {
    fn attach(&self, slice: Slice<LibraryBadgeView>) {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .slice = Some(slice);
    }

    fn sync_and_publish(&self, app: &App) {
        let _pub_guard = self
            .publish_mu
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let auth = read_slice::<AuthSnap>(app.store(), sc_auth::SLICE_KEY);
        let enabled = auth.logged_in && auth.premium;
        self.sync_open(app, enabled);
        let slice = {
            self.inner
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .slice
                .clone()
        };
        let Some(slice) = slice else {
            return;
        };
        let view = if enabled {
            self.compute_view(app.store())
        } else {
            self.inner
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .pending_urns
                .clear();
            LibraryBadgeView::default()
        };
        set_if_changed(&slice, view);
    }

    fn sync_open(&self, app: &App, enabled: bool) {
        let action = {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            match (enabled, guard.list_open) {
                (true, false) => {
                    guard.list_open = true;
                    Some(true)
                }
                (false, true) => {
                    guard.list_open = false;
                    Some(false)
                }
                _ => None,
            }
        };
        match action {
            Some(true) => {
                app.state::<Library>().open(ListKey::Releases);
            }
            Some(false) => {
                app.state::<Library>().close(&ListKey::Releases);
            }
            None => {}
        }
    }

    fn compute_view(&self, store: &Store) -> LibraryBadgeView {
        let list = read_list(store, &ListKey::Releases);
        let heard_vec = list.releases_heard();
        let heard: HashSet<&str> = heard_vec.iter().map(String::as_str).collect();
        let in_list: HashSet<&str> = list.items.iter().map(String::as_str).collect();

        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        guard
            .pending_urns
            .retain(|u| !in_list.contains(u.as_str()) && !heard.contains(u.as_str()));
        let pending_count = guard.pending_urns.len();
        drop(guard);

        let list_unheard = list
            .items
            .iter()
            .filter(|u| !heard.contains(u.as_str()))
            .count();
        let count = list_unheard + pending_count;
        LibraryBadgeView {
            count,
            label: format_badge(count),
        }
    }

    fn on_releases_arrived(&self, app: &App, urns: Vec<String>) {
        let auth = read_slice::<AuthSnap>(app.store(), sc_auth::SLICE_KEY);
        if !auth.logged_in || !auth.premium {
            return;
        }
        {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            for urn in urns {
                if !urn.is_empty() {
                    guard.pending_urns.insert(urn);
                }
            }
        }
        self.sync_open(app, true);
        app.state::<Library>().refresh(&ListKey::Releases);
        if *app.watch_drawing().borrow() {
            self.sync_and_publish(app);
        }
    }
}

fn format_badge(count: usize) -> Option<String> {
    if count == 0 {
        None
    } else if count > MAX_BADGE {
        Some(format!("{MAX_BADGE}+"))
    } else {
        Some(count.to_string())
    }
}

pub(crate) fn register(app: &mut Builder) -> Slice<LibraryBadgeView> {
    app.slice(UI_LIBRARY_BADGE_KEY, LibraryBadgeView::default())
}

pub(crate) fn bind(app: &App, slice: Slice<LibraryBadgeView>) -> Vec<AbortHandle> {
    let controller = BadgeController::default();
    controller.attach(slice);
    if *app.watch_drawing().borrow() {
        controller.sync_and_publish(app);
    }

    let app_proj = app.clone();
    let ctrl_proj = controller.clone();
    let drawing = app.watch_drawing();
    let proj_handle = app
        .runtime()
        .spawn(async move {
            let store = app_proj.store().clone();
            let releases_key = ListKey::Releases.family_key();
            run_projection(store, drawing, move |batch| {
                let hit = match &batch {
                    Batch::All => true,
                    Batch::Keys(keys) => keys
                        .iter()
                        .any(|k| k == sc_auth::SLICE_KEY || k == &releases_key),
                };
                if hit {
                    ctrl_proj.sync_and_publish(&app_proj);
                }
            })
            .await;
        })
        .abort_handle();

    let app_ev = app.clone();
    let mut events = app.store().bus().subscribe_events();
    let ev_handle = app
        .runtime()
        .spawn(async move {
            loop {
                match events.recv().await {
                    Ok(event) if event.name.as_ref() == RELEASES_EVENT => {
                        if let Ok(summary) =
                            serde_json::from_value::<ReleaseAnnouncement>((*event.payload).clone())
                        {
                            controller.on_releases_arrived(&app_ev, summary.urns);
                        }
                    }
                    Ok(_) => {}
                    Err(RecvError::Closed) => return,
                    Err(RecvError::Lagged(_)) => {}
                }
            }
        })
        .abort_handle();

    vec![proj_handle, ev_handle]
}
