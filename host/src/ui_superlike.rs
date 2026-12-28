use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Slice, Store};
use sc_library::{COUNTS_KEY, Library, LibraryNotice, ListKey, NOTICE_EVENT};
use sc_rpc::RpcError;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;
use ts_rs::TS;

use crate::ui_collection::helpers::set_if_changed;
use crate::ui_gate::{Batch, run_projection};
use crate::ui_library::display::read_track_item;
use crate::ui_library::layout::{AuthSnap, CountsSnap, read_list, read_slice};
use crate::ui_shell::{ToastTone, push_toast};

pub const UI_SUPERLIKE_LIMIT_KEY: &str = "ui.superlike_limit";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(optional_fields = nullable)]
pub struct SuperlikeSlotItem {
    pub urn: String,
    pub title: String,
    pub cover_raw: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(optional_fields = nullable)]
pub struct SuperlikeLimitView {
    pub open: bool,
    pub wanted_urn: Option<String>,
    pub limit: u32,
    pub used: u32,
    pub to_free: u32,
    pub loading: bool,
    pub busy_urn: Option<String>,
    pub slots: Vec<SuperlikeSlotItem>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct SuperlikeLimitPickArgs {
    pub from_urn: String,
}

#[derive(Default)]
struct LimitState {
    wanted_urn: Option<String>,
    busy_urn: Option<String>,
    list_open: bool,
    slice: Option<Slice<SuperlikeLimitView>>,
}

#[derive(Clone, Default)]
pub(crate) struct SuperlikeLimitController {
    inner: Arc<Mutex<LimitState>>,
    publish_mu: Arc<Mutex<()>>,
}

impl SuperlikeLimitController {
    fn lock_state(&self) -> std::sync::MutexGuard<'_, LimitState> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn attach(&self, slice: Slice<SuperlikeLimitView>) {
        self.lock_state().slice = Some(slice);
    }

    pub(crate) fn open(&self, app: &App, urn: String) {
        {
            let mut st = self.lock_state();
            st.wanted_urn = Some(urn);
            st.busy_urn = None;
            if !std::mem::replace(&mut st.list_open, true) {
                app.state::<Library>().open(ListKey::Superlikes);
            }
        }
        if *app.watch_drawing().borrow() {
            self.publish(app);
        }
    }

    pub(crate) fn close_if_open(&self, app: &App) -> bool {
        let was_open = {
            let mut st = self.lock_state();
            st.busy_urn = None;
            let was_open = st.wanted_urn.take().is_some();
            if std::mem::take(&mut st.list_open) {
                app.state::<Library>().close(&ListKey::Superlikes);
            }
            was_open
        };
        if was_open && *app.watch_drawing().borrow() {
            self.publish(app);
        }
        was_open
    }

    fn is_open(&self) -> bool {
        self.lock_state().wanted_urn.is_some()
    }

    fn publish(&self, app: &App) {
        let _guard = self
            .publish_mu
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let (wanted, busy, slice) = {
            let st = self.lock_state();
            (st.wanted_urn.clone(), st.busy_urn.clone(), st.slice.clone())
        };
        let Some(slice) = slice else { return };
        let auth = read_slice::<AuthSnap>(app.store(), sc_auth::SLICE_KEY);
        if wanted.is_some() && (!auth.logged_in || auth.premium) {
            drop(_guard);
            self.close_if_open(app);
            return;
        }
        set_if_changed(&slice, build_view(app.store(), wanted, busy));
    }

    fn begin_pick(&self, app: &App, from_urn: &str) -> Option<(String, u32)> {
        let (_, _, to_free) = quota_state(app.store())?;
        let wanted = {
            let mut st = self.lock_state();
            if st.busy_urn.is_some() {
                return None;
            }
            let wanted = st.wanted_urn.clone()?;
            st.busy_urn = Some(from_urn.to_owned());
            wanted
        };
        if *app.watch_drawing().borrow() {
            self.publish(app);
        }
        Some((wanted, to_free))
    }

    fn clear_busy(&self, app: &App) {
        self.lock_state().busy_urn = None;
        if *app.watch_drawing().borrow() {
            self.publish(app);
        }
    }
}

pub(crate) fn register(app: &mut Builder) -> Slice<SuperlikeLimitView> {
    let slice = app.slice(UI_SUPERLIKE_LIMIT_KEY, SuperlikeLimitView::default());
    app.provide(SuperlikeLimitController::default());
    app.method("ui.superlike_limit_close", close_limit)
        .method("ui.superlike_limit_pick", pick_slot);
    slice
}

pub(crate) fn bind(app: &App, slice: Slice<SuperlikeLimitView>) -> Vec<AbortHandle> {
    let controller = app.state::<SuperlikeLimitController>().clone();
    controller.attach(slice);
    if *app.watch_drawing().borrow() {
        controller.publish(app);
    }

    let app_proj = app.clone();
    let ctrl_proj = controller.clone();
    let drawing = app.watch_drawing();
    let proj_handle = app
        .runtime()
        .spawn(async move {
            let store = app_proj.store().clone();
            let superlikes_key = ListKey::Superlikes.family_key();
            run_projection(store, drawing, move |batch| {
                let hit = match &batch {
                    Batch::All => true,
                    Batch::Keys(keys) => {
                        ctrl_proj.is_open()
                            && keys.iter().any(|k| {
                                k == COUNTS_KEY
                                    || k == sc_auth::SLICE_KEY
                                    || k == &superlikes_key
                                    || k.starts_with("track:")
                            })
                    }
                };
                if hit {
                    ctrl_proj.publish(&app_proj);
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
                    Ok(event) if event.name.as_ref() == NOTICE_EVENT => {
                        if let Ok(LibraryNotice::SuperlikeLimit { urn }) =
                            serde_json::from_value::<LibraryNotice>((*event.payload).clone())
                        {
                            controller.open(&app_ev, urn);
                        }
                    }
                    Ok(_) | Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => return,
                }
            }
        })
        .abort_handle();

    vec![proj_handle, ev_handle]
}

fn quota_state(store: &Store) -> Option<(u32, u32, u32)> {
    let quota = read_slice::<CountsSnap>(store, COUNTS_KEY).superlikes?;
    let limit = quota.limit?;
    let to_free = quota.used.saturating_sub(limit).saturating_add(1).max(1);
    Some((limit, quota.used, to_free))
}

fn build_view(
    store: &Store,
    wanted_urn: Option<String>,
    busy_urn: Option<String>,
) -> SuperlikeLimitView {
    let Some(wanted) = wanted_urn else {
        return SuperlikeLimitView::default();
    };
    let quota = quota_state(store);
    let (limit, used, to_free) = quota.unwrap_or((0, 0, 0));
    let list = read_list(store, &ListKey::Superlikes);
    let slots = list
        .items
        .iter()
        .map(|urn| {
            let item = read_track_item(store, urn, false);
            SuperlikeSlotItem {
                urn: urn.clone(),
                title: item.title,
                cover_raw: item.cover_raw,
            }
        })
        .collect();
    SuperlikeLimitView {
        open: true,
        wanted_urn: Some(wanted),
        limit,
        used,
        to_free,
        loading: quota.is_none() || list.loading,
        busy_urn,
        slots,
    }
}

async fn close_limit(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<SuperlikeLimitController>().close_if_open(&app);
    Ok(())
}

async fn pick_slot(app: App, args: SuperlikeLimitPickArgs) -> Result<bool, RpcError> {
    let controller = app.state::<SuperlikeLimitController>().clone();
    let Some((wanted_urn, to_free)) = controller.begin_pick(&app, &args.from_urn) else {
        return Ok(false);
    };
    let library = app.state::<Library>().clone();
    if to_free > 1 {
        let removed = library.superlike(&args.from_urn, false).await;
        controller.clear_busy(&app);
        if !removed {
            push_toast(&app, ToastTone::Bad, "superlike.remove_failed", None);
        }
        return Ok(removed);
    }
    let moved = library.move_superlike(&args.from_urn, &wanted_urn).await;
    if moved {
        crate::track_download::TrackDownloader::from_app(&app).after_like(&wanted_urn, true);
        controller.close_if_open(&app);
        push_toast(&app, ToastTone::Ok, "superlike.moved", None);
    } else {
        controller.clear_busy(&app);
        push_toast(&app, ToastTone::Bad, "superlike.move_failed", None);
    }
    Ok(moved)
}
