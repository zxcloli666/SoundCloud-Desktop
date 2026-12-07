mod args;
pub(crate) mod build;
pub(crate) mod build_devices;
mod clock;
mod rpc;
mod rpc_actions;
mod rpc_devices;
mod rpc_gate;
mod rpc_new;
mod rpc_requests;
mod state;
pub(crate) mod time;
mod types;
mod types_actions;

use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Event, Family, Slice};
use sc_chat::ConvId;
use sc_chat_app::{Chat, ChatOpened};
use sc_link::{LinkIntent, OPEN_EVENT as LINK_OPEN_EVENT};
use sc_rooms::rules::normalize_code;
use scd_chat::DockHandle;
use tokio::sync::Notify;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

use crate::ui_collection::helpers::set_if_changed;
use crate::ui_gate::{Batch, run_projection};

use self::build::{
    build_badge, build_dock, build_list, build_modals, build_relogin, build_shell, build_toasts,
};
use self::build_devices::{build_devices, build_people, now_ms};
use self::clock::{handle_keys, run_clock, sync_all_times};
use self::state::LocalState;

pub use self::args::{
    ChatAlertActArg, ChatDeleteConfirmArg, ChatDeviceActArg, ChatDirectArg, ChatMountArg,
    ChatMuteHoursArg, ChatNewCreateArg, ChatNewToggleArg, ChatNewsActArg, ChatPeopleQueryArg,
    ChatQuickReplyArg, ChatReportOpenArg, ChatReportSubmitArg, ChatRequestActArg,
};
pub use self::types::{
    ChatAlertActionKind, ChatAlertOutcome, ChatBadgeUiView, ChatConfirmerView, ChatCountdownView,
    ChatDeleteTargetView, ChatDesktopOs, ChatDeviceActionKind, ChatDeviceAlertView,
    ChatDeviceErrorCode, ChatDeviceHint, ChatDeviceRowView, ChatDevicesUiView, ChatDockUiView,
    ChatErrorCode, ChatHistoryBannerView, ChatKeychainUiView, ChatListUiView, ChatModalsUiView,
    ChatNewChatUiView, ChatPeopleUiView, ChatRelativeTime, ChatReloginUiView, ChatReportPhase,
    ChatReportTargetView, ChatRequestAction, ChatRowTimeKind, ChatRowTimeView, ChatShellUiView,
    ChatSoonTimeView, ChatSpanPart, ChatSpanUnit, ChatToastsUiView, UI_CHAT_BADGE_KEY,
    UI_CHAT_DEVICES_KEY, UI_CHAT_DOCK_KEY, UI_CHAT_LIST_KEY, UI_CHAT_MODALS_KEY,
    UI_CHAT_OPEN_EVENT, UI_CHAT_PEOPLE_KEY, UI_CHAT_RELOGIN_KEY, UI_CHAT_SHELL_KEY,
    UI_CHAT_TIME_FAMILY, UI_CHAT_TOASTS_KEY,
};

#[derive(Clone)]
pub struct ChatUiController {
    pub(crate) local: Arc<Mutex<LocalState>>,
    pub(crate) shell_slice: Slice<ChatShellUiView>,
    badge_slice: Slice<ChatBadgeUiView>,
    dock_slice: Slice<ChatDockUiView>,
    list_slice: Slice<ChatListUiView>,
    relogin_slice: Slice<ChatReloginUiView>,
    pub(crate) devices_slice: Slice<ChatDevicesUiView>,
    people_slice: Slice<ChatPeopleUiView>,
    modals_slice: Slice<ChatModalsUiView>,
    toasts_slice: Slice<ChatToastsUiView>,
    pub(crate) time_family: Family<ChatRowTimeView>,
    open_event: Event<ChatOpened>,
    pub(crate) clock_wake: Arc<Notify>,
}

pub struct ChatUiSlices {
    controller: ChatUiController,
}

impl ChatUiController {
    pub(crate) fn emit_open(&self, conv: Option<ConvId>) {
        self.open_event.emit(&ChatOpened { conv });
    }

    pub(crate) fn wake_clock(&self) {
        self.clock_wake.notify_one();
    }

    pub(crate) fn close_modal_if_open(&self, app: &App) -> bool {
        let mut sync_modals = false;
        let mut sync_relogin = false;
        let mut closed_new = false;
        let closed = {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            if local.keychain.reset_open && !local.keychain.reset_busy {
                local.keychain.reset_open = false;
                local.keychain.reset_failed = false;
                sync_relogin = true;
                true
            } else if local.report_target.is_some() {
                if let Some(h) = local.report_close.take() {
                    h.abort();
                }
                local.report_target = None;
                sync_modals = true;
                true
            } else if local.delete_conv.is_some() && !local.delete_busy {
                local.delete_conv = None;
                local.delete_error = None;
                sync_modals = true;
                true
            } else if local.new_chat_open && !local.new_chat_busy {
                local.new_chat_open = false;
                local.new_chat_picked.clear();
                local.new_chat_error = None;
                sync_modals = true;
                closed_new = true;
                true
            } else {
                false
            }
        };
        if closed_new {
            self.close_people_list(app);
        }
        if closed {
            if app.drawing() {
                if sync_modals {
                    self.sync_modals(app);
                }
                if sync_relogin {
                    self.sync_relogin(app);
                }
            }
            return true;
        }
        false
    }

    pub(crate) fn close_dock_if_open(&self, app: &App) -> bool {
        let dock = app.state::<DockHandle>();
        if dock.get().dock_open {
            dock.update(|d| d.dock_open = false);
            return true;
        }
        false
    }

    pub(crate) fn sync_shell(&self, app: &App) {
        let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
        let view = build_shell(app.store(), &local);
        drop(local);
        set_if_changed(&self.shell_slice, view);
    }

    pub(crate) fn sync_badge(&self, app: &App) {
        set_if_changed(&self.badge_slice, build_badge(app.store()));
    }

    pub(crate) fn sync_dock(&self, app: &App) {
        set_if_changed(&self.dock_slice, build_dock(app.store()));
    }

    pub(crate) fn sync_list(&self, app: &App) {
        let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
        let view = build_list(app.store(), &local);
        drop(local);
        set_if_changed(&self.list_slice, view);
    }

    pub(crate) fn sync_relogin(&self, app: &App) {
        let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
        let view = build_relogin(app, &local);
        drop(local);
        set_if_changed(&self.relogin_slice, view);
    }

    pub(crate) fn sync_devices(&self, app: &App) {
        let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
        let view = build_devices(app.store(), &local, now_ms());
        drop(local);
        set_if_changed(&self.devices_slice, view);
    }

    pub(crate) fn sync_people(&self, app: &App) {
        let query = {
            let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            local.people_query.clone()
        };
        set_if_changed(&self.people_slice, build_people(app.store(), &query));
    }

    pub(crate) fn sync_modals(&self, app: &App) {
        let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
        let view = build_modals(app.store(), &local);
        drop(local);
        set_if_changed(&self.modals_slice, view);
    }

    pub(crate) fn sync_toasts(&self, app: &App) {
        let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
        let view = build_toasts(app.store(), &local);
        drop(local);
        set_if_changed(&self.toasts_slice, view);
    }

    fn sync_all(&self, app: &App) {
        let now = now_ms();
        self.sync_shell(app);
        self.sync_badge(app);
        self.sync_dock(app);
        self.sync_list(app);
        self.sync_relogin(app);
        self.sync_devices(app);
        self.sync_people(app);
        self.sync_modals(app);
        self.sync_toasts(app);
        sync_all_times(app, &self.time_family, now);
    }
}

pub fn register(app: &mut Builder) -> ChatUiSlices {
    let controller = ChatUiController {
        local: Arc::new(Mutex::new(LocalState::default())),
        shell_slice: app.slice(UI_CHAT_SHELL_KEY, ChatShellUiView::default()),
        badge_slice: app.slice(UI_CHAT_BADGE_KEY, ChatBadgeUiView::default()),
        dock_slice: app.slice(UI_CHAT_DOCK_KEY, ChatDockUiView::default()),
        list_slice: app.slice(UI_CHAT_LIST_KEY, ChatListUiView::default()),
        relogin_slice: app.slice(UI_CHAT_RELOGIN_KEY, ChatReloginUiView::default()),
        devices_slice: app.slice(UI_CHAT_DEVICES_KEY, ChatDevicesUiView::default()),
        people_slice: app.slice(UI_CHAT_PEOPLE_KEY, ChatPeopleUiView::default()),
        modals_slice: app.slice(UI_CHAT_MODALS_KEY, ChatModalsUiView::default()),
        toasts_slice: app.slice(UI_CHAT_TOASTS_KEY, ChatToastsUiView::default()),
        time_family: app.family(UI_CHAT_TIME_FAMILY),
        open_event: app.event(UI_CHAT_OPEN_EVENT),
        clock_wake: Arc::new(Notify::new()),
    };
    app.provide(controller.clone());
    rpc::register_methods(app);
    ChatUiSlices { controller }
}

pub fn bind(app: &App, slices: ChatUiSlices) -> Vec<AbortHandle> {
    let controller = slices.controller;
    if *app.watch_drawing().borrow() {
        controller.sync_all(app);
    }
    let proj_app = app.clone();
    let store = app.store().clone();
    let drawing = app.watch_drawing();
    let proj_ctrl = controller.clone();
    let proj = app.runtime().spawn(async move {
        run_projection(store, drawing, move |batch| match batch {
            Batch::All => proj_ctrl.sync_all(&proj_app),
            Batch::Keys(keys) => handle_keys(&proj_ctrl, &proj_app, &keys),
        })
        .await;
    });

    let clk = app.runtime().spawn(run_clock(
        app.clone(),
        controller.clone(),
        app.watch_drawing(),
    ));

    let ev_app = app.clone();
    let mut events = app.store().bus().subscribe_events();
    let ev = app.runtime().spawn(async move {
        loop {
            match events.recv().await {
                Ok(event) if &*event.name == LINK_OPEN_EVENT => {
                    if let Ok(LinkIntent::Invite { token }) =
                        serde_json::from_value::<LinkIntent>((*event.payload).clone())
                        && normalize_code(&token).is_none()
                    {
                        let chat = ev_app.state::<Chat>().clone();
                        let open_ctrl = controller.clone();
                        tokio::spawn(async move {
                            if let Ok(joined) = chat.runtime().invite_join(&token).await {
                                open_ctrl.emit_open(Some(joined.id));
                            }
                        });
                    }
                }
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return,
            }
        }
    });

    vec![proj.abort_handle(), clk.abort_handle(), ev.abort_handle()]
}
