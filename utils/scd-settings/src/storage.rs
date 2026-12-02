use std::path::Path;

use sc_store::{Doc, Error as StoreError, Migrations, Store};
use scd_keychain::KeychainHandle;

use crate::import;
use crate::secret::{self, WALLHAVEN_API_KEY};
use crate::types::DesktopSettings;

const DOC_NAME: &str = "desktop-settings";
const DOC_VERSION: u32 = 2;

pub fn open(
    store: &Store,
    keychain: &KeychainHandle,
    legacy_path: Option<&Path>,
) -> Result<Doc<DesktopSettings>, StoreError> {
    let doc_path = store.root().join(format!("{DOC_NAME}.json"));
    let existed = doc_path.exists();
    if existed {
        return open_existing(store, keychain, &doc_path);
    }
    let migrations = Migrations::new(DOC_VERSION).step(DOC_VERSION, |value| {
        secret::strip_wallhaven_field(value, false)
    });
    let doc = store.doc_with::<DesktopSettings>(DOC_NAME, migrations)?;
    if let Some(path) = legacy_path
        && let Some((mut imported, plain_key)) = import::import_legacy(path)
    {
        if let Some(key) = plain_key {
            match keychain.set_secret(WALLHAVEN_API_KEY, key.as_bytes()) {
                Ok(()) => imported.wallhaven_api_key_set = true,
                Err(error) => {
                    tracing::warn!(%error, "failed to move legacy wallhaven api key to keychain");
                }
            }
        }
        doc.set(imported);
    }
    Ok(doc)
}

fn open_existing(
    store: &Store,
    keychain: &KeychainHandle,
    doc_path: &Path,
) -> Result<Doc<DesktopSettings>, StoreError> {
    let inspection = secret::inspect_doc(doc_path);
    let mut moved = false;
    let mut keep_v1 = false;
    let mut rewrite_v2 = false;
    if let Some(info) = inspection {
        match info.plain {
            Some(secret::PlainKey::Value(key)) => {
                match keychain.set_secret(WALLHAVEN_API_KEY, key.as_bytes()) {
                    Ok(()) => {
                        moved = true;
                        rewrite_v2 = info.version >= DOC_VERSION;
                    }
                    Err(error) => {
                        tracing::warn!(%error, "failed to move wallhaven api key to keychain");
                        keep_v1 = info.version < DOC_VERSION;
                    }
                }
            }
            Some(secret::PlainKey::Empty) => {
                rewrite_v2 = info.version >= DOC_VERSION;
            }
            None => {}
        }
    }
    let migrations = if keep_v1 {
        Migrations::new(1)
    } else {
        Migrations::new(DOC_VERSION).step(DOC_VERSION, move |value| {
            secret::strip_wallhaven_field(value, moved)
        })
    };
    let doc = store.doc_with::<DesktopSettings>(DOC_NAME, migrations)?;
    if rewrite_v2 {
        let mut current = doc.get();
        if moved {
            current.wallhaven_api_key_set = true;
        }
        doc.set(current);
    }
    Ok(doc)
}
