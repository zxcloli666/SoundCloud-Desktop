use std::path::PathBuf;

use sc_local::Local;

use crate::host::Host;

impl Host {
    pub fn drag_enter(&self, paths: &[PathBuf]) {
        self.app().state::<Local>().drop_enter(paths);
    }

    pub fn drag_leave(&self) {
        self.app().state::<Local>().drop_leave();
    }

    pub fn drop_paths(&self, paths: Vec<PathBuf>) {
        let local = self.app().state::<Local>().clone();
        self.app().runtime().spawn(async move {
            if let Some(result) = local.drop_paths(paths).await {
                tracing::debug!(outcome = ?result.outcome, added = result.added_ids.len(), "dropped files imported");
            }
        });
    }
}
