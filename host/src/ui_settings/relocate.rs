use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Slice};
use sc_rpc::RpcError;
use scd_storage::{StorageHandle, StoragePickResult, StorageRelocateProgress};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::watch;
use ts_rs::TS;

pub const UI_SETTINGS_RELOCATE_KEY: &str = "ui.settings_relocate";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum StorageRelocatePhase {
    #[default]
    Idle,
    Confirm,
    Moving,
    Restarting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum StorageRelocateErrorKind {
    Busy,
    Missing,
    Same,
    Nested,
    NotWritable,
    NoSpace,
    Sandboxed,
    Failed,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StorageRelocateProgressView {
    pub files: usize,
    pub total_files: usize,
    #[ts(type = "number")]
    pub bytes: u64,
    #[ts(type = "number")]
    pub total_bytes: u64,
    pub ratio: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StorageRelocateView {
    pub open: bool,
    pub phase: StorageRelocatePhase,
    pub from_path: String,
    pub target: Option<String>,
    pub display_target: String,
    pub busy: bool,
    pub progress: Option<StorageRelocateProgressView>,
    pub error: Option<StorageRelocateErrorKind>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StorageRelocateConfirmArgs {
    pub move_files: bool,
}

#[derive(Clone)]
pub(crate) struct RelocateController {
    state: Arc<Mutex<StorageRelocateView>>,
    slice: Slice<StorageRelocateView>,
    drawing: watch::Receiver<bool>,
}

impl RelocateController {
    fn new(slice: Slice<StorageRelocateView>, drawing: watch::Receiver<bool>) -> Self {
        Self {
            state: Arc::new(Mutex::new(StorageRelocateView::default())),
            slice,
            drawing,
        }
    }

    fn edit(&self, f: impl FnOnce(&mut StorageRelocateView)) {
        let next = {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            f(&mut g);
            g.clone()
        };
        if *self.drawing.borrow() {
            self.slice.set_if_changed(next);
        }
    }

    pub(crate) fn on_progress(&self, raw: StorageRelocateProgress) {
        let view = progress_view(raw);
        self.edit(|s| {
            s.progress = Some(view);
        });
    }

    pub(crate) fn on_location_change(&self, app: &App) {
        let info = app.state::<StorageHandle>().info();
        if !info.relocating {
            self.edit(|s| {
                if s.phase != StorageRelocatePhase::Moving {
                    s.progress = None;
                }
            });
        }
    }

    pub(crate) fn on_show(&self, app: &App) {
        let info = app.state::<StorageHandle>().info();
        let next = {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if info.relocating {
                g.progress = info.progress.map(progress_view);
            } else if g.phase != StorageRelocatePhase::Moving {
                g.progress = None;
            }
            g.clone()
        };
        self.slice.set_if_changed(next);
    }

    pub(crate) fn close_if_open(&self) -> bool {
        let mut closed = false;
        self.edit(|s| {
            if s.open && !s.busy {
                *s = StorageRelocateView::default();
                closed = true;
            }
        });
        closed
    }

    fn is_busy(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .busy
    }
}

pub(crate) fn register(app: &mut Builder) {
    let slice = app.slice(UI_SETTINGS_RELOCATE_KEY, StorageRelocateView::default());
    let controller = RelocateController::new(slice, app.watch_drawing());
    app.provide(controller);
    app.method("ui.settings_storage_pick", pick);
    app.method("ui.settings_storage_reset", reset);
    app.method("ui.settings_storage_cancel", cancel);
    app.method("ui.settings_storage_confirm", confirm);
}

async fn pick(app: App, _: ()) -> Result<bool, RpcError> {
    let ctl = app.state::<RelocateController>().clone();
    let loc = app.state::<StorageHandle>().info();
    if ctl.is_busy() || loc.relocating {
        return Ok(false);
    }
    let raw = app.dispatch("storage.pick_folder", Value::Null).await?;
    let picked: Option<StoragePickResult> =
        serde_json::from_value(raw).map_err(|err| RpcError::internal(err.to_string()))?;
    let Some(folder) = picked else {
        return Ok(false);
    };
    let loc = app.state::<StorageHandle>().info();
    ctl.edit(|s| {
        s.open = true;
        s.phase = StorageRelocatePhase::Confirm;
        s.from_path = loc.path;
        s.target = Some(folder.picked);
        s.display_target = folder.target_path;
        s.busy = false;
        s.progress = None;
        s.error = None;
    });
    let _ = app
        .dispatch("ui.settings_storage_refresh", Value::Null)
        .await;
    Ok(true)
}

async fn reset(app: App, _: ()) -> Result<bool, RpcError> {
    let ctl = app.state::<RelocateController>().clone();
    let loc = app.state::<StorageHandle>().info();
    if ctl.is_busy() || loc.relocating || loc.is_default {
        return Ok(false);
    }
    ctl.edit(|s| {
        s.open = true;
        s.phase = StorageRelocatePhase::Confirm;
        s.from_path = loc.path;
        s.target = None;
        s.display_target = loc.default_path;
        s.busy = false;
        s.progress = None;
        s.error = None;
    });
    let _ = app
        .dispatch("ui.settings_storage_refresh", Value::Null)
        .await;
    Ok(true)
}

async fn cancel(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<RelocateController>().close_if_open();
    Ok(())
}

async fn confirm(app: App, args: StorageRelocateConfirmArgs) -> Result<bool, RpcError> {
    let ctl = app.state::<RelocateController>().clone();
    let target = {
        let mut g = ctl.state.lock().unwrap_or_else(PoisonError::into_inner);
        if !g.open || g.busy || g.phase != StorageRelocatePhase::Confirm {
            return Ok(false);
        }
        g.phase = if args.move_files {
            StorageRelocatePhase::Moving
        } else {
            StorageRelocatePhase::Restarting
        };
        g.busy = true;
        g.progress = None;
        g.error = None;
        let snap = g.clone();
        drop(g);
        if *ctl.drawing.borrow() {
            ctl.slice.set_if_changed(snap);
        }
        ctl.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .target
            .clone()
    };

    let res = app
        .dispatch(
            "storage.relocate",
            json!({ "target": target, "moveFiles": args.move_files }),
        )
        .await;
    match res {
        Ok(_) => {
            ctl.edit(|s| {
                s.phase = StorageRelocatePhase::Restarting;
                s.busy = true;
                s.error = None;
            });
            let _ = app.dispatch("app.restart", Value::Null).await;
            Ok(true)
        }
        Err(err) => {
            let kind = map_error_code(&err.code, &err.message);
            ctl.edit(|s| {
                s.phase = StorageRelocatePhase::Confirm;
                s.busy = false;
                s.progress = None;
                s.error = Some(kind);
            });
            Ok(false)
        }
    }
}

fn progress_view(p: StorageRelocateProgress) -> StorageRelocateProgressView {
    let ratio = if p.total_bytes > 0 {
        (p.bytes as f64 / p.total_bytes as f64).clamp(0.0, 1.0)
    } else if p.total_files > 0 {
        (p.files as f64 / p.total_files as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };
    StorageRelocateProgressView {
        files: p.files,
        total_files: p.total_files,
        bytes: p.bytes,
        total_bytes: p.total_bytes,
        ratio,
    }
}

fn map_error_code(code: &str, message: &str) -> StorageRelocateErrorKind {
    for candidate in [code, message] {
        match candidate {
            "busy" => return StorageRelocateErrorKind::Busy,
            "missing" => return StorageRelocateErrorKind::Missing,
            "same" => return StorageRelocateErrorKind::Same,
            "nested" => return StorageRelocateErrorKind::Nested,
            "not_writable" => return StorageRelocateErrorKind::NotWritable,
            "no_space" => return StorageRelocateErrorKind::NoSpace,
            "sandboxed" => return StorageRelocateErrorKind::Sandboxed,
            _ => {}
        }
    }
    StorageRelocateErrorKind::Failed
}
