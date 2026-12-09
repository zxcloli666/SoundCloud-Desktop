mod args;
mod build;
mod build_live;
mod clock;
mod embed_snapshot;
mod rpc;
mod rpc_dialogs;
mod rpc_embeds;
mod rpc_info;
mod rpc_public;
mod rpc_public_log;
mod rpc_share;
mod state;
mod types;

use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Family, Slice};
use sc_chat::ConvId;
use sc_chat_app::ChatConvArg;
use tokio::sync::Notify;
use tokio::task::AbortHandle;

use crate::ui_chat::build_devices::now_ms;
use crate::ui_collection::helpers::set_if_changed;
use crate::ui_gate::{Batch, run_projection};

use self::build::{build_modals, build_public_log, build_share, default_modals};
use self::build_live::{build_clock, build_room_preview, initial_clock, scan_expiring_msgs};
use self::clock::{handle_keys, run_clock, run_room_poll};
use self::state::ThreadLocalState;

pub use self::args::{
    ChatAddMembersOpenArg, ChatAddMembersToggleArg, ChatConvIdArg, ChatEmbedCodeArg,
    ChatEmbedPlayPlaylistArg, ChatEmbedPlayTrackArg, ChatEmbedQueueTrackArg, ChatEmbedUrnArg,
    ChatEmbedWatchRoomArg, ChatInfoOpenArg, ChatInfoTabArg, ChatInviteCopyDoneArg,
    ChatInviteJoinLinkArg, ChatInviteRevokeUiArg, ChatLinkOpenArg, ChatMemberRemoveUiArg,
    ChatMemberRoleUiArg, ChatMsgDeleteConfirmArg, ChatMsgPinUiArg, ChatMsgReactUiArg,
    ChatMsgTargetArg, ChatPublicLogLiftArg, ChatPublicQuickModArg, ChatQueryArg,
    ChatSanctionOpenArg, ChatSanctionSubmitArg, ChatShareOpenEmbedArg, ChatShareOpenUrnArg,
    ChatShareSendArg, ChatThreadTtlArg,
};
pub use self::types::{
    ChatAddMembersMode, ChatAddMembersView, ChatDeleteMsgView, ChatForwardView, ChatInfoTab,
    ChatInfoView, ChatLinkConfirmView, ChatPublicLogRowView, ChatPublicLogView,
    ChatRoomPreviewView, ChatSanctionKind, ChatSanctionView, ChatShareTargetView, ChatShareUiView,
    ChatThreadClockView, ChatThreadModalsView, UI_CHAT_PUBLIC_LOG_KEY, UI_CHAT_ROOM_PREVIEW_FAMILY,
    UI_CHAT_SHARE_KEY, UI_CHAT_THREAD_CLOCK_KEY, UI_CHAT_THREAD_MODALS_KEY,
};

#[derive(Clone)]
pub struct ChatThreadUiController {
    pub(crate) local: Arc<Mutex<ThreadLocalState>>,
    modals_slice: Slice<ChatThreadModalsView>,
    share_slice: Slice<ChatShareUiView>,
    public_log_slice: Slice<ChatPublicLogView>,
    pub(crate) clock_slice: Slice<ChatThreadClockView>,
    room_preview_family: Family<ChatRoomPreviewView>,
    pub(crate) clock_wake: Arc<Notify>,
    pub(crate) rooms_wake: Arc<Notify>,
}

pub struct ChatThreadUiSlices {
    controller: ChatThreadUiController,
}

impl ChatThreadUiController {
    pub(crate) fn wake_clock(&self) {
        self.clock_wake.notify_one();
    }

    pub(crate) fn wake_rooms(&self) {
        self.rooms_wake.notify_one();
    }

    pub(crate) fn close_overlay_if_open(&self, app: &App) -> bool {
        let mut sync_modals = false;
        let mut sync_share = false;
        let mut closed_info_conv: Option<String> = None;
        let closed = {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            if local.link_confirm.is_some() {
                local.link_confirm = None;
                sync_modals = true;
                true
            } else if local.sanction.as_ref().is_some_and(|s| !s.busy) {
                local.sanction = None;
                sync_modals = true;
                true
            } else if local.delete_msg.as_ref().is_some_and(|d| !d.busy) {
                local.delete_msg = None;
                sync_modals = true;
                true
            } else if local.forward.as_ref().is_some_and(|f| !f.busy) {
                local.forward = None;
                sync_modals = true;
                true
            } else if local.add_members.as_ref().is_some_and(|a| !a.busy) {
                local.add_members = None;
                sync_modals = true;
                true
            } else if local.share.open && !local.share.busy {
                local.share.open = false;
                local.share.embed = None;
                local.share.selected.clear();
                local.share.error = None;
                sync_share = true;
                true
            } else if let Some(info) = local.info.take() {
                local.public_log.open = false;
                closed_info_conv = Some(info.conv_id);
                sync_modals = true;
                true
            } else {
                false
            }
        };
        if let Some(conv) = closed_info_conv.and_then(|s| s.parse::<ConvId>().ok()) {
            let task_app = app.clone();
            app.runtime().spawn(async move {
                let _ = task_app
                    .dispatch_args("chat.embeds_close", ChatConvArg { conv })
                    .await;
                let _ = task_app
                    .dispatch_args("chat.gallery_close", ChatConvArg { conv })
                    .await;
            });
        }
        if closed && app.drawing() {
            if sync_modals {
                self.sync_modals(app);
                self.sync_public_log(app);
            }
            if sync_share {
                self.sync_share(app);
            }
        }
        closed
    }

    pub(crate) fn sync_modals(&self, app: &App) {
        let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
        let view = build_modals(app.store(), &local);
        drop(local);
        set_if_changed(&self.modals_slice, view);
    }

    pub(crate) fn sync_share(&self, app: &App) {
        let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
        let view = build_share(app.store(), &local);
        drop(local);
        set_if_changed(&self.share_slice, view);
    }

    pub(crate) fn sync_public_log(&self, app: &App) {
        let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
        let view = build_public_log(app.store(), &local);
        drop(local);
        set_if_changed(&self.public_log_slice, view);
    }

    pub(crate) fn sync_clock(&self, app: &App) {
        let has_expiring = self
            .local
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .has_expiring;
        let view = build_clock(app.store(), now_ms(), has_expiring);
        set_if_changed(&self.clock_slice, view);
    }

    pub(crate) fn sync_room_preview(&self, app: &App, code: &str) {
        let view = {
            let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            local
                .rooms
                .get(code)
                .map(|w| build_room_preview(app.store(), code, w))
        };
        match view {
            Some(view) => {
                if self
                    .room_preview_family
                    .read(code, |cur| *cur != view)
                    .unwrap_or(true)
                {
                    self.room_preview_family.set(code, view);
                }
            }
            None => {
                self.room_preview_family.remove(code);
            }
        }
    }

    pub(crate) fn sync_all_room_previews(&self, app: &App) {
        let codes: Vec<String> = {
            let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            local.rooms.keys().cloned().collect()
        };
        for code in codes {
            self.sync_room_preview(app, &code);
        }
    }

    fn sync_all(&self, app: &App) {
        {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            local.has_expiring = scan_expiring_msgs(app.store());
        }
        self.sync_modals(app);
        self.sync_share(app);
        self.sync_public_log(app);
        self.sync_clock(app);
        self.sync_all_room_previews(app);
    }
}

pub(crate) fn register(app: &mut Builder) -> ChatThreadUiSlices {
    let controller = ChatThreadUiController {
        local: Arc::new(Mutex::new(ThreadLocalState::default())),
        modals_slice: app.slice(UI_CHAT_THREAD_MODALS_KEY, default_modals()),
        share_slice: app.slice(UI_CHAT_SHARE_KEY, ChatShareUiView::default()),
        public_log_slice: app.slice(UI_CHAT_PUBLIC_LOG_KEY, ChatPublicLogView::default()),
        clock_slice: app.slice(UI_CHAT_THREAD_CLOCK_KEY, initial_clock(now_ms())),
        room_preview_family: app.family(UI_CHAT_ROOM_PREVIEW_FAMILY),
        clock_wake: Arc::new(Notify::new()),
        rooms_wake: Arc::new(Notify::new()),
    };
    app.provide(controller.clone());
    rpc::register_methods(app);
    rpc_dialogs::register_methods(app);
    rpc_info::register_methods(app);
    rpc_public::register_methods(app);
    rpc_public_log::register_methods(app);
    rpc_share::register_methods(app);
    rpc_embeds::register_methods(app);
    ChatThreadUiSlices { controller }
}

pub(crate) fn bind(app: &App, slices: ChatThreadUiSlices) -> Vec<AbortHandle> {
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
    let poll = app
        .runtime()
        .spawn(run_room_poll(app.clone(), controller, app.watch_drawing()));
    vec![proj.abort_handle(), clk.abort_handle(), poll.abort_handle()]
}
