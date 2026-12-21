use std::path::Path;

use sc_store::{Doc, Error as StoreError, Migrations, Store};
use serde::{Deserialize, Serialize};

const DOC_NAME: &str = "autostart";
const DOC_VERSION: u32 = 1;
const LEGACY_FILE: &str = "autostart.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "snake_case")]
pub(crate) struct Flag {
    #[serde(alias = "startMinimized")]
    pub start_minimized: bool,
    #[serde(alias = "portalEnabled")]
    pub portal_enabled: bool,
}

impl Default for Flag {
    fn default() -> Self {
        Self {
            start_minimized: true,
            portal_enabled: false,
        }
    }
}

pub(crate) fn open(store: &Store, data_dir: &Path) -> Result<Doc<Flag>, StoreError> {
    let doc_path = store.root().join(format!("{DOC_NAME}.json"));
    let existed = doc_path.exists();
    let doc = store.doc_with::<Flag>(DOC_NAME, Migrations::new(DOC_VERSION))?;
    if !existed && let Some(imported) = read_legacy(&data_dir.join(LEGACY_FILE)) {
        doc.set(imported);
    }
    Ok(doc)
}

fn read_legacy(path: &Path) -> Option<Flag> {
    let bytes = std::fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_flag_defaults_to_minimized() {
        let flag: Flag = serde_json::from_slice(b"{}").unwrap();
        assert!(flag.start_minimized);
        assert!(!flag.portal_enabled);
    }

    #[test]
    fn flag_round_trips_in_snake_case() {
        let bytes = serde_json::to_vec(&Flag {
            start_minimized: false,
            portal_enabled: true,
        })
        .unwrap();
        assert_eq!(bytes, br#"{"start_minimized":false,"portal_enabled":true}"#);
        let legacy: Flag =
            serde_json::from_slice(br#"{"startMinimized":false,"portalEnabled":true}"#).unwrap();
        assert!(!legacy.start_minimized);
        assert!(legacy.portal_enabled);
    }
}
