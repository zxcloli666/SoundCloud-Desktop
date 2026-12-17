mod args;
mod build_overlays;
mod build_storage;
mod build_uploads;
mod clock;
mod controller;
mod conv_look;
mod rpc_media;
mod rpc_storage;
mod rpc_storage_all;
mod rpc_storage_delete;
mod rpc_storage_pick;
mod rpc_uploads;
mod rpc_viewer;
mod state;
mod types;
mod types_storage;

use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Family, Slice};
use sc_chat::ChatError;
use sc_chat_app::{ChatState, STATUS_KEY};
use tokio::sync::Notify;
use tokio::task::AbortHandle;

use crate::ui_chat::build::read_slice;
use crate::ui_chat::build_devices::now_ms;
use crate::ui_collection::helpers::set_if_changed;
use crate::ui_gate::{Batch, run_projection};
use crate::ui_shell::{ToastTone, push_toast};

use self::build_overlays::build_overlays;
use self::build_storage::{build_storage_items, build_storage_meter, build_storage_summary};
use self::build_uploads::build_upload_index;
use self::clock::{handle_keys, run_clock, run_drop_events};
use self::state::MediaLocalState;

pub use self::args::{
    ChatGateOpenArg, ChatMediaConvArg, ChatStorageOrderArg, ChatStorageOriginArg,
    ChatStoragePickArg, ChatStoragePickBatchArg, ChatUploadIdArg, ChatUploadIdsArg,
    ChatViewerOpenBubbleArg, ChatViewerOpenGalleryArg, ChatViewerOpenStorageArg,
    ChatViewerSelectArg, ChatViewerStepArg, ChatViewerZoomArg,
};
pub use self::types::{
    ChatAlbumUndoView, ChatAvatarWorkView, ChatGateNoteView, ChatMediaOverlaysView,
    ChatPendingAlbumView, ChatRingTone, ChatStagedGroupView, ChatStorageConvRowView,
    ChatStorageDeleteAllView, ChatStorageDeleteConfirmView, ChatStorageErrorCode,
    ChatStorageItemsView, ChatStorageMeterView, ChatStorageMode, ChatStorageOriginView,
    ChatStorageOutcomeView, ChatStorageSummaryView, ChatStorageThumbView, ChatStorageUndoView,
    ChatTrayMetaView, ChatUploadIndexView, ChatViewerItem, ChatViewerView,
    UI_CHAT_MEDIA_OVERLAYS_KEY, UI_CHAT_STORAGE_ITEMS_KEY, UI_CHAT_STORAGE_METER_KEY,
    UI_CHAT_STORAGE_PICK_FAMILY, UI_CHAT_STORAGE_SUMMARY_KEY, UI_CHAT_UPLOAD_INDEX_KEY,
};

fn avatar_error_toast_key(error: &ChatError) -> &'static str {
    match error {
        ChatError::QuotaExceeded { .. } => "chat.media.error.quota_exceeded",
        ChatError::MediaStarRequired => "chat.media.error.media_star_required",
        ChatError::RoomStarRequired => "chat.media.error.room_star_required",
        ChatError::MediaUploadsPaused => "chat.media.error.media_uploads_paused",
        ChatError::MediaMissing { .. } => "chat.media.error.media_missing",
        ChatError::SendLimited => "chat.media.error.send_limited",
        ChatError::NotMember => "chat.media.error.not_member",
        ChatError::Unavailable => "chat.media.error.unavailable",
        ChatError::Invalid => "chat.media.error.invalid",
        ChatError::Offline => "chat.media.error.offline",
        ChatError::Busy { .. } => "chat.media.error.busy",
        ChatError::NotReady => "chat.media.error.not_ready",
        ChatError::Crypto => "chat.media.error.crypto",
        ChatError::Store => "chat.media.error.store",
        ChatError::RequestLimit => "chat.media.error.request_limit",
        ChatError::ReadLimited => "chat.media.error.read_limited",
        ChatError::Disabled => "chat.media.error.disabled",
        ChatError::BackdropCooldown { .. } => "chat.media.error.backdrop_cooldown",
        ChatError::SendPaused => "chat.media.error.send_paused",
        ChatError::Muted { .. } => "chat.media.error.muted",
        ChatError::SlowMode { .. } => "chat.media.error.slow_mode",
        _ => "chat.media.error.generic",
    }
}

#[derive(Clone)]
pub struct ChatMediaUiController {
    pub(crate) local: Arc<Mutex<MediaLocalState>>,
    sync_lock: Arc<Mutex<()>>,
    upload_index_slice: Slice<ChatUploadIndexView>,
    overlays_slice: Slice<ChatMediaOverlaysView>,
    meter_slice: Slice<ChatStorageMeterView>,
    summary_slice: Slice<ChatStorageSummaryView>,
    items_slice: Slice<ChatStorageItemsView>,
    pub(crate) pick_family: Family<bool>,
    pub(crate) clock_wake: Arc<Notify>,
    pub(crate) storage_gate: Arc<tokio::sync::Mutex<()>>,
}

pub struct ChatMediaUiSlices {
    controller: ChatMediaUiController,
}

impl ChatMediaUiController {
    pub(crate) fn wake_clock(&self) {
        self.clock_wake.notify_one();
    }

    pub(crate) fn storage_mounted(&self) -> bool {
        self.local
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .storage_mounted
    }

    pub(crate) fn sync_uploads(&self, app: &App) {
        let failed_avatars = {
            let _sync = self
                .sync_lock
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let (view, failed_avatars) = {
                let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
                build_upload_index(app.store(), &mut local, now_ms())
            };
            set_if_changed(&self.upload_index_slice, view);
            failed_avatars
        };
        for (_, error) in failed_avatars {
            push_toast(app, ToastTone::Bad, avatar_error_toast_key(&error), None);
        }
    }

    pub(crate) fn sync_overlays(&self, _app: &App) {
        let _sync = self
            .sync_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let view = {
            let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            build_overlays(&local, now_ms())
        };
        set_if_changed(&self.overlays_slice, view);
    }

    pub(crate) fn sync_storage_meter(&self, app: &App) {
        let _sync = self
            .sync_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        set_if_changed(&self.meter_slice, build_storage_meter(app.store()));
    }

    pub(crate) fn sync_storage_summary(&self, app: &App) {
        {
            let _sync = self
                .sync_lock
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let view = {
                let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
                build_storage_summary(app.store(), &mut local, now_ms())
            };
            set_if_changed(&self.summary_slice, view);
        }
        self.ask_looks(app);
    }

    pub(crate) fn sync_storage_items(&self, app: &App) {
        let _sync = self
            .sync_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        set_if_changed(&self.items_slice, build_storage_items(app.store()));
    }

    pub(crate) fn sync_all(&self, app: &App) {
        {
            let user = read_slice::<ChatState>(app.store(), STATUS_KEY).and_then(|s| s.user);
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            local.last_account = user;
        }
        self.prune_picks(app);
        self.sync_uploads(app);
        self.sync_overlays(app);
        self.sync_storage_meter(app);
        self.sync_storage_items(app);
        self.sync_storage_summary(app);
        self.refresh_viewer_if_open(app);
        self.wake_clock();
    }
}

pub(crate) fn register(app: &mut Builder) -> ChatMediaUiSlices {
    let controller = ChatMediaUiController {
        local: Arc::new(Mutex::new(MediaLocalState::default())),
        sync_lock: Arc::new(Mutex::new(())),
        upload_index_slice: app.slice(UI_CHAT_UPLOAD_INDEX_KEY, ChatUploadIndexView::default()),
        overlays_slice: app.slice(UI_CHAT_MEDIA_OVERLAYS_KEY, ChatMediaOverlaysView::default()),
        meter_slice: app.slice(UI_CHAT_STORAGE_METER_KEY, ChatStorageMeterView::default()),
        summary_slice: app.slice(
            UI_CHAT_STORAGE_SUMMARY_KEY,
            ChatStorageSummaryView::default(),
        ),
        items_slice: app.slice(UI_CHAT_STORAGE_ITEMS_KEY, ChatStorageItemsView::default()),
        pick_family: app.family(UI_CHAT_STORAGE_PICK_FAMILY),
        clock_wake: Arc::new(Notify::new()),
        storage_gate: Arc::new(tokio::sync::Mutex::new(())),
    };
    app.provide(controller.clone());
    rpc_viewer::register_methods(app);
    rpc_media::register_methods(app);
    rpc_uploads::register_methods(app);
    rpc_storage::register_methods(app);
    rpc_storage_pick::register_methods(app);
    rpc_storage_delete::register_methods(app);
    rpc_storage_all::register_methods(app);
    ChatMediaUiSlices { controller }
}

pub(crate) fn bind(app: &App, slices: ChatMediaUiSlices) -> Vec<AbortHandle> {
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
    let drops = app
        .runtime()
        .spawn(run_drop_events(app.clone(), controller));
    vec![
        proj.abort_handle(),
        clk.abort_handle(),
        drops.abort_handle(),
    ]
}
