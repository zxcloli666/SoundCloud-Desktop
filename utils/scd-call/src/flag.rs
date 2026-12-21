use std::path::Path;

use sc_store::{Doc, Error as StoreError, Migrations, Store};
use serde::{Deserialize, Serialize};

const DOC_NAME: &str = "call";
const DOC_VERSION: u32 = 1;
const LEGACY_FILE: &str = "call_enabled.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "snake_case")]
pub(crate) struct CallFlag {
    pub enabled: bool,
}

impl Default for CallFlag {
    fn default() -> Self {
        Self { enabled: true }
    }
}

#[derive(Deserialize)]
struct LegacyFlag {
    enabled: bool,
}

pub(crate) fn open(store: &Store, data_dir: &Path) -> Result<Doc<CallFlag>, StoreError> {
    let doc_path = store.root().join(format!("{DOC_NAME}.json"));
    let existed = doc_path.exists();
    let doc = store.doc_with::<CallFlag>(DOC_NAME, Migrations::new(DOC_VERSION))?;
    if !existed && let Some(enabled) = read_legacy(&data_dir.join(LEGACY_FILE)) {
        doc.set(CallFlag { enabled });
    }
    Ok(doc)
}

fn read_legacy(path: &Path) -> Option<bool> {
    let bytes = std::fs::read(path).ok()?;
    serde_json::from_slice::<LegacyFlag>(&bytes)
        .ok()
        .map(|flag| flag.enabled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_default_to_enabled() {
        let flag: CallFlag = serde_json::from_slice(b"{}").unwrap();
        assert!(flag.enabled);
    }

    #[test]
    fn flag_round_trips_in_json() {
        let bytes = serde_json::to_vec(&CallFlag { enabled: false }).unwrap();
        assert_eq!(bytes, br#"{"enabled":false}"#);
    }
}
