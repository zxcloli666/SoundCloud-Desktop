use std::path::Path;
use std::sync::Arc;

use sc_app::{Event, Slice};
use scd_opener::OpenerHandle;
use tokio::sync::watch;

use crate::StorageLocation;
use crate::types::{StorageLocationInfo, StorageRelocateProgress};

#[derive(Clone)]
pub struct StorageHandle {
    location: Arc<StorageLocation>,
    opener: OpenerHandle,
    slice: Slice<StorageLocationInfo>,
    progress: Event<StorageRelocateProgress>,
    drawing: watch::Receiver<bool>,
}

impl StorageHandle {
    pub(crate) fn new(
        location: Arc<StorageLocation>,
        opener: OpenerHandle,
        slice: Slice<StorageLocationInfo>,
        progress: Event<StorageRelocateProgress>,
        drawing: watch::Receiver<bool>,
    ) -> Self {
        Self {
            location,
            opener,
            slice,
            progress,
            drawing,
        }
    }

    pub fn location(&self) -> &Arc<StorageLocation> {
        &self.location
    }

    pub fn active_root(&self) -> &Path {
        self.location.active_root()
    }

    pub fn info(&self) -> StorageLocationInfo {
        self.location.info()
    }

    pub fn slice(&self) -> &Slice<StorageLocationInfo> {
        &self.slice
    }

    pub(crate) fn opener(&self) -> &OpenerHandle {
        &self.opener
    }

    pub(crate) fn try_begin_relocate(&self) -> Option<RelocateGuard> {
        if !self.location.begin_relocate() {
            return None;
        }
        self.publish();
        Some(RelocateGuard {
            handle: self.clone(),
        })
    }

    pub(crate) fn report_progress(&self, progress: StorageRelocateProgress) {
        if !self.location.set_progress(Some(progress)) {
            return;
        }
        if *self.drawing.borrow() {
            self.publish();
            self.progress.emit(&progress);
        }
    }

    pub(crate) fn sync_on_show(&self) {
        self.slice.set_if_changed(self.location.info());
    }

    pub(crate) fn watch_show(&self, runtime: &tokio::runtime::Handle) {
        let mut drawing = self.drawing.clone();
        let watcher = self.clone();
        runtime.spawn(async move {
            let mut was_drawing = *drawing.borrow();
            while drawing.changed().await.is_ok() {
                let now = *drawing.borrow_and_update();
                if now && !was_drawing {
                    watcher.sync_on_show();
                }
                was_drawing = now;
            }
        });
    }

    fn publish(&self) {
        if *self.drawing.borrow() {
            self.slice.set_if_changed(self.location.info());
        }
    }
}

pub(crate) struct RelocateGuard {
    handle: StorageHandle,
}

impl Drop for RelocateGuard {
    fn drop(&mut self) {
        self.handle.location.finish_relocate();
        self.handle.publish();
    }
}
