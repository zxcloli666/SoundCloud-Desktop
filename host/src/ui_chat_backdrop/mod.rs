mod args;
mod build;
mod build_dialog;
mod build_layer;
mod clock;
mod errors;
mod luminance;
mod presets;
mod rpc;
mod rpc_extra;
mod state;
mod types;

use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Family, Slice};
use sc_chat::Millis;
use sc_chat_app::{ChatList, LIST_KEY};
use tokio::sync::Notify;
use tokio::task::AbortHandle;

use crate::ui_chat::build::read_slice;
use crate::ui_chat::build_devices::now_ms;
use crate::ui_collection::helpers::set_if_changed;
use crate::ui_gate::{Batch, run_projection};

use self::build::room_conv_id;
use self::build_dialog::build_dialog;
use self::build_layer::{build_layer, build_stored};
use self::clock::{
    current_dialog_media_id, handle_keys, maybe_load_peer_ready, maybe_measure_luminance, run_clock,
};
use self::state::BackdropLocalState;

pub use self::args::{
    BackdropConvArgs, BackdropHideArgs, BackdropImgFailedArgs, BackdropOpenArgs,
    BackdropReportSendArgs, BackdropSetArgs, BackdropStoredPickArgs,
};
pub use self::luminance::measure_bytes;
pub use self::presets::{BackdropLuminance, BackdropPresetView, BackdropTone};
pub use self::types::{
    BackdropAccess, BackdropDialogKind, BackdropFace, BackdropFix, BackdropInfoRowView,
    BackdropLock, BackdropMenuView, BackdropPhotoStateView, BackdropProblemView,
    BackdropReportPhase, BackdropScene, BackdropShownView, BackdropUploadChipView,
    ChatBackdropDialogView, ChatBackdropLayerView, ChatBackdropStoredItemView,
    ChatBackdropStoredView, UI_CHAT_BACKDROP_DIALOG_KEY, UI_CHAT_BACKDROP_FAMILY,
    UI_CHAT_BACKDROP_STORED_KEY,
};

#[derive(Clone)]
pub struct ChatBackdropUiController {
    pub(crate) local: Arc<Mutex<BackdropLocalState>>,
    pub(crate) layer_family: Family<ChatBackdropLayerView>,
    pub(crate) dialog_slice: Slice<ChatBackdropDialogView>,
    pub(crate) stored_slice: Slice<ChatBackdropStoredView>,
    pub(crate) clock_wake: Arc<Notify>,
}

pub struct ChatBackdropUiSlices {
    controller: ChatBackdropUiController,
}

impl ChatBackdropUiController {
    pub(crate) fn wake_clock(&self) {
        self.clock_wake.notify_one();
    }

    pub(crate) fn dialog_conv(&self, app: &App) -> Option<String> {
        let scope = self
            .local
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .scope
            .clone();
        scope.or_else(|| room_conv_id(app.store()))
    }

    pub(crate) fn close_overlay_if_open(&self, app: &App) -> bool {
        let (closed, close_storage) = {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            if local.stored_open {
                local.stored_open = false;
                (true, true)
            } else if local.dialog.is_some() {
                local.dialog = None;
                local.scope = None;
                local.problem = None;
                local.report_media_id = None;
                local.report_phase = BackdropReportPhase::Edit;
                local.report_error = None;
                (true, false)
            } else {
                (false, false)
            }
        };
        if close_storage {
            let app_clone = app.clone();
            app.runtime().spawn(async move {
                let _ = app_clone
                    .dispatch("chat.storage_close", serde_json::Value::Null)
                    .await;
            });
        }
        if closed && app.drawing() {
            self.sync_all(app);
        }
        closed
    }

    pub(crate) fn ensure_tracked(&self, _app: &App, conv_id: &str) {
        let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.tracked_convs.insert(conv_id.to_owned());
    }

    pub(crate) fn sync_layer(&self, app: &App, conv_id: &str) {
        maybe_measure_luminance(app, self, conv_id);
        maybe_load_peer_ready(app, self, conv_id);
        let view = {
            let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            build_layer(app.store(), &local, conv_id, now_ms())
        };
        let changed = self
            .layer_family
            .read(conv_id, |cur| *cur != view)
            .unwrap_or(true);
        if changed {
            self.layer_family.set(conv_id, view);
        }
    }

    pub(crate) fn sync_all_layers(&self, app: &App) {
        let mut ids: Vec<String> = {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(list) = read_slice::<ChatList>(app.store(), LIST_KEY) {
                for id in list.ids {
                    local.tracked_convs.insert(id.to_string());
                }
                if let Some(pub_id) = list.public_id {
                    local.tracked_convs.insert(pub_id.to_string());
                }
            }
            if let Some(rc) = room_conv_id(app.store()) {
                local.tracked_convs.insert(rc);
            }
            local.tracked_convs.iter().cloned().collect()
        };
        ids.sort();
        for id in ids {
            self.sync_layer(app, &id);
        }
    }

    pub(crate) fn sync_dialog(&self, app: &App) {
        let view = {
            let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            build_dialog(app.store(), &local, now_ms())
        };
        set_if_changed(&self.dialog_slice, view);
    }

    pub(crate) fn sync_stored(&self, app: &App) {
        let current = current_dialog_media_id(app, self);
        let view = {
            let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            build_stored(app.store(), &local, current)
        };
        set_if_changed(&self.stored_slice, view);
    }

    pub(crate) fn sync_all(&self, app: &App) {
        self.sync_all_layers(app);
        self.sync_dialog(app);
        self.sync_stored(app);
    }

    pub(crate) fn expire_timers(&self, now: Millis) -> Vec<String> {
        let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.pending.retain(|_, p| p.until > now);
        local.limited.retain(|_, u| *u > now);
        let mut retry_convs = Vec::new();
        local.failed_imgs.retain(|conv, f| {
            if f.retry_at <= now {
                retry_convs.push(conv.clone());
                false
            } else {
                true
            }
        });
        retry_convs
    }

    pub(crate) fn reset_on_account_switch(&self, app: &App) {
        let prev = {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            let account = local.last_account.clone();
            let tracked = std::mem::take(&mut local.tracked_convs);
            *local = BackdropLocalState {
                last_account: account,
                ..BackdropLocalState::default()
            };
            tracked
        };
        for conv in prev {
            self.layer_family.remove(&conv);
        }
        if app.drawing() {
            self.sync_all(app);
        }
    }
}

pub fn register(app: &mut Builder) -> ChatBackdropUiSlices {
    let controller = ChatBackdropUiController {
        local: Arc::new(Mutex::new(BackdropLocalState::default())),
        layer_family: app.family(UI_CHAT_BACKDROP_FAMILY),
        dialog_slice: app.slice(
            UI_CHAT_BACKDROP_DIALOG_KEY,
            ChatBackdropDialogView::default(),
        ),
        stored_slice: app.slice(
            UI_CHAT_BACKDROP_STORED_KEY,
            ChatBackdropStoredView::default(),
        ),
        clock_wake: Arc::new(Notify::new()),
    };
    app.provide(controller.clone());
    rpc::register_methods(app);
    ChatBackdropUiSlices { controller }
}

pub fn bind(app: &App, slices: ChatBackdropUiSlices) -> Vec<AbortHandle> {
    let ctrl = slices.controller;
    if *app.watch_drawing().borrow() {
        ctrl.sync_all(app);
    }
    let proj_app = app.clone();
    let proj_store = app.store().clone();
    let proj_drawing = app.watch_drawing();
    let proj_ctrl = ctrl.clone();
    let proj = app.runtime().spawn(async move {
        run_projection(proj_store, proj_drawing, move |batch| match batch {
            Batch::All => proj_ctrl.sync_all(&proj_app),
            Batch::Keys(keys) => handle_keys(&proj_ctrl, &proj_app, &keys),
        })
        .await;
    });

    let clock_app = app.clone();
    let clock_ctrl = ctrl.clone();
    let clock_drawing = app.watch_drawing();
    let clock = app.runtime().spawn(async move {
        run_clock(clock_app, clock_ctrl, clock_drawing).await;
    });

    vec![proj.abort_handle(), clock.abort_handle()]
}
