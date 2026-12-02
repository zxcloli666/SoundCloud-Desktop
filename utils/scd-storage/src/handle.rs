use std::path::Path;
use std::sync::Arc;

use sc_app::{Event, Slice};
use scd_opener::OpenerHandle;

use crate::StorageLocation;
use crate::types::{StorageLocationInfo, StorageRelocateProgress};

#[derive(Clone)]
pub struct StorageHandle {
    location: Arc<StorageLocation>,
    opener: OpenerHandle,
    slice: Slice<StorageLocationInfo>,
    progress: Event<StorageRelocateProgress>,
}

impl StorageHandle {
    pub(crate) fn new(
        location: Arc<StorageLocation>,
        opener: OpenerHandle,
        slice: Slice<StorageLocationInfo>,
        progress: Event<StorageRelocateProgress>,
    ) -> Self {
        Self {
            location,
            opener,
            slice,
            progress,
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
        self.location.set_progress(Some(progress));
        self.publish();
        self.progress.emit(&progress);
    }

    fn publish(&self) {
        self.slice.set(self.location.info());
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
