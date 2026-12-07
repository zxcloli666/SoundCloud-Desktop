mod args;
mod build_live;
mod build_open;
mod rpc;
mod types;

use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Slice};
use sc_chat_app::{BACKDROP_FAMILY, STATUS_KEY as CHAT_STATUS_KEY};
use sc_link::{LinkIntent, OPEN_EVENT as LINK_OPEN_EVENT};
use sc_news::{NAVIGATE_EVENT as NEWS_NAVIGATE_EVENT, NewsNavigate};
use sc_rooms::rules::normalize_code;
use sc_rooms::{CHAT_KEY, OPEN_KEY, Rooms, STATE_KEY, SYNC_KEY};
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

use crate::ui_collection::helpers::set_if_changed;
use crate::ui_gate::{Batch, run_projection};

use self::build_live::{build_live, build_members, build_sync, build_track, in_room};
pub(crate) use self::build_live::{cover_accent_index, resolve_track_cover, valid_cover};
use self::build_open::{LocalState, build_backdrop, build_open, build_shell};

pub use self::args::{
    TogetherBackdropOpenArgs, TogetherJoinInputArgs, TogetherOpenArgs, TogetherOpenFilterArgs,
    TogetherViewArgs,
};
pub use self::types::{
    TogetherBackdropKind, TogetherBackdropLock, TogetherBackdropView, TogetherLiveView,
    TogetherMemberItem, TogetherMembersView, TogetherOpenRoomItem, TogetherOpenView,
    TogetherShellView, TogetherSyncView, TogetherTrackView, TogetherView, UI_TOGETHER_BACKDROP_KEY,
    UI_TOGETHER_LIVE_KEY, UI_TOGETHER_MEMBERS_KEY, UI_TOGETHER_OPEN_KEY, UI_TOGETHER_SHELL_KEY,
    UI_TOGETHER_SYNC_KEY, UI_TOGETHER_TRACK_KEY,
};

#[derive(Clone)]
pub struct TogetherUiController {
    pub(crate) local: Arc<Mutex<LocalState>>,
    pub(crate) shell_slice: Slice<TogetherShellView>,
    live_slice: Slice<TogetherLiveView>,
    track_slice: Slice<TogetherTrackView>,
    members_slice: Slice<TogetherMembersView>,
    sync_slice: Slice<TogetherSyncView>,
    pub(crate) open_slice: Slice<TogetherOpenView>,
    pub(crate) backdrop_slice: Slice<TogetherBackdropView>,
}

pub struct TogetherUiSlices {
    controller: TogetherUiController,
}

impl TogetherUiController {
    pub(crate) fn close_overlay_if_open(&self, app: &App) -> bool {
        let changed = {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            if local.report_open {
                local.report_open = false;
                true
            } else if local.backdrop_open {
                local.backdrop_open = false;
                true
            } else if local.open {
                local.open = false;
                true
            } else {
                false
            }
        };
        if !changed {
            return false;
        }
        self.sync_shell(app);
        self.sync_backdrop(app);
        self.sync_open_watch(app);
        true
    }

    pub(crate) fn sync_shell(&self, app: &App) {
        let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
        let view = build_shell(app.store(), &local);
        drop(local);
        set_if_changed(&self.shell_slice, view);
    }

    fn sync_live(&self, app: &App) {
        set_if_changed(&self.live_slice, build_live(app.store()));
    }

    fn sync_track(&self, app: &App) {
        set_if_changed(&self.track_slice, build_track(app.store()));
    }

    fn sync_members(&self, app: &App) {
        set_if_changed(&self.members_slice, build_members(app.store()));
    }

    fn sync_badge(&self, app: &App) {
        let stats = app.state::<Rooms>().sync_stats();
        set_if_changed(&self.sync_slice, build_sync(app.store(), stats));
    }

    pub(crate) fn sync_open(&self, app: &App) {
        let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
        let view = build_open(app.store(), &local);
        drop(local);
        set_if_changed(&self.open_slice, view);
    }

    pub(crate) fn sync_backdrop(&self, app: &App) {
        let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
        let live = in_room(app.state::<Rooms>().state().phase);
        if !live {
            local.backdrop_open = false;
            local.report_open = false;
        }
        let view = build_backdrop(app.store(), &local);
        drop(local);
        set_if_changed(&self.backdrop_slice, view);
    }

    pub(crate) fn sync_open_watch(&self, app: &App) {
        let drawing = app.drawing();
        let state = app.state::<Rooms>().state();
        let should_watch = {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            let want = drawing
                && local.open
                && !in_room(state.phase)
                && local.browse_view == TogetherView::OpenRooms;
            if local.watching_open == want {
                return;
            }
            local.watching_open = want;
            want
        };
        app.state::<Rooms>().set_open_watch(should_watch);
    }

    fn sync_all(&self, app: &App) {
        self.sync_shell(app);
        self.sync_live(app);
        self.sync_track(app);
        self.sync_members(app);
        self.sync_badge(app);
        self.sync_open(app);
        self.sync_backdrop(app);
        self.sync_open_watch(app);
    }

    fn open_for_view(&self, app: &App, view: TogetherView) {
        let docked = app.state::<Rooms>().chat_state().shows_thread;
        if docked && view == TogetherView::Live {
            return;
        }
        {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            local.open = true;
            if view != TogetherView::Live {
                local.browse_view = view;
            }
        }
        if app.drawing() {
            self.sync_shell(app);
            self.sync_open(app);
        }
        self.sync_open_watch(app);
    }
}

pub fn register(app: &mut Builder) -> TogetherUiSlices {
    let controller = TogetherUiController {
        local: Arc::new(Mutex::new(LocalState::default())),
        shell_slice: app.slice(UI_TOGETHER_SHELL_KEY, TogetherShellView::default()),
        live_slice: app.slice(UI_TOGETHER_LIVE_KEY, TogetherLiveView::default()),
        track_slice: app.slice(UI_TOGETHER_TRACK_KEY, TogetherTrackView::default()),
        members_slice: app.slice(UI_TOGETHER_MEMBERS_KEY, TogetherMembersView::default()),
        sync_slice: app.slice(UI_TOGETHER_SYNC_KEY, TogetherSyncView::default()),
        open_slice: app.slice(UI_TOGETHER_OPEN_KEY, TogetherOpenView::default()),
        backdrop_slice: app.slice(UI_TOGETHER_BACKDROP_KEY, TogetherBackdropView::default()),
    };
    app.provide(controller.clone());
    rpc::register_methods(app);
    TogetherUiSlices { controller }
}

pub fn bind(app: &App, slices: TogetherUiSlices) -> Vec<AbortHandle> {
    let controller = slices.controller;
    if *app.watch_drawing().borrow() {
        controller.sync_all(app);
    }
    let proj_app = app.clone();
    let proj_store = app.store().clone();
    let proj_drawing = app.watch_drawing();
    let proj_ctrl = controller.clone();
    let proj = app.runtime().spawn(async move {
        run_projection(proj_store, proj_drawing, move |batch| match batch {
            Batch::All => proj_ctrl.sync_all(&proj_app),
            Batch::Keys(keys) => handle_keys(&proj_ctrl, &proj_app, &keys),
        })
        .await;
    });

    let watch_app = app.clone();
    let mut watch_drawing = app.watch_drawing();
    let watch_ctrl = controller.clone();
    let watch = app.runtime().spawn(async move {
        while watch_drawing.changed().await.is_ok() {
            if !*watch_drawing.borrow_and_update() {
                watch_ctrl.sync_open_watch(&watch_app);
            }
        }
    });

    let ev_app = app.clone();
    let mut events = app.store().bus().subscribe_events();
    let ev = app.runtime().spawn(async move {
        loop {
            match events.recv().await {
                Ok(event) if &*event.name == LINK_OPEN_EVENT => {
                    if let Ok(LinkIntent::Invite { token }) =
                        serde_json::from_value::<LinkIntent>((*event.payload).clone())
                        && normalize_code(&token).is_some()
                    {
                        controller.open_for_view(&ev_app, TogetherView::Live);
                    }
                }
                Ok(event) if &*event.name == NEWS_NAVIGATE_EVENT => {
                    if let Ok(nav) =
                        serde_json::from_value::<NewsNavigate>((*event.payload).clone())
                    {
                        match nav {
                            NewsNavigate::Room => {
                                controller.open_for_view(&ev_app, TogetherView::Live);
                            }
                            NewsNavigate::RoomsOpen => {
                                controller.open_for_view(&ev_app, TogetherView::OpenRooms);
                            }
                            _ => {}
                        }
                    }
                }
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return,
            }
        }
    });

    vec![proj.abort_handle(), watch.abort_handle(), ev.abort_handle()]
}

fn handle_keys(ctrl: &TogetherUiController, app: &App, keys: &[String]) {
    let has = |target: &str| keys.iter().any(|k| k == target);
    let has_state = has(STATE_KEY);
    let has_sync = has(SYNC_KEY);
    let has_open = has(OPEN_KEY);
    let has_chat = has(CHAT_KEY) || has(CHAT_STATUS_KEY);
    let has_settings = has(sc_settings::SLICE_KEY);
    let has_backdrop = keys.iter().any(|k| k.starts_with(BACKDROP_FAMILY));

    if has_state || has_sync || has_open || has_chat || has_settings {
        ctrl.sync_shell(app);
    }
    if has_state || has_chat || has_settings || has_backdrop {
        ctrl.sync_live(app);
    }
    if has_state {
        ctrl.sync_track(app);
    }
    if has_state || has_chat {
        ctrl.sync_members(app);
    }
    if has_sync || has_state {
        ctrl.sync_badge(app);
    }
    if has_open {
        ctrl.sync_open(app);
    }
    if has_state || has_chat || has_backdrop {
        ctrl.sync_backdrop(app);
    }
    if has_state {
        ctrl.sync_open_watch(app);
    }
}
