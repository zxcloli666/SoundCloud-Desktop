use std::path::{Path, PathBuf};

use sc_import::{Import, ImportPrefill, ImportTab};
use sc_local::Local;

use crate::host::Host;

const LIST_EXTENSIONS: [&str; 3] = ["txt", "csv", "tsv"];

impl Host {
    pub fn drag_enter(&self, paths: &[PathBuf]) {
        self.app().state::<Local>().drop_enter(paths);
    }

    pub fn drag_leave(&self) {
        self.app().state::<Local>().drop_leave();
    }

    pub fn drop_paths(&self, paths: Vec<PathBuf>) {
        if let Some(list) = paths.iter().find(|path| is_list_file(path)) {
            let import = self.app().state::<Import>().clone();
            let list = list.clone();
            self.app().runtime().spawn(async move {
                match import.read_list_path(&list).await {
                    Ok(loaded) => import.open_dialog(Some(ImportPrefill {
                        tab: ImportTab::Text,
                        value: loaded.text,
                    })),
                    Err(code) => tracing::warn!(?code, "dropped list file was not read"),
                }
            });
        }
        let local = self.app().state::<Local>().clone();
        self.app().runtime().spawn(async move {
            if let Some(result) = local.drop_paths(paths).await {
                tracing::debug!(outcome = ?result.outcome, added = result.added_ids.len(), "dropped files imported");
            }
        });
    }
}

fn is_list_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            LIST_EXTENSIONS
                .iter()
                .any(|list| ext.eq_ignore_ascii_case(list))
        })
}
