use std::path::PathBuf;

use sc_import::Import;
use sc_local::Local;

use crate::host::Host;

impl Host {
    pub fn drag_enter(&self, paths: &[PathBuf]) {
        self.app().state::<Import>().drag_enter(paths);
        self.app().state::<Local>().drop_enter(paths);
    }

    pub fn drag_leave(&self) {
        self.app().state::<Import>().drag_leave();
        self.app().state::<Local>().drop_leave();
    }

    pub fn drop_paths(&self, paths: Vec<PathBuf>) {
        let import = self.app().state::<Import>().clone();
        let local = self.app().state::<Local>().clone();
        self.app().runtime().spawn(async move {
            import.drop_list(&paths).await;
            if let Some(result) = local.drop_paths(paths).await {
                tracing::debug!(outcome = ?result.outcome, added = result.added_ids.len(), "dropped files imported");
            }
        });
    }
}
