use std::path::Path;

use sc_store::{Doc, Error as StoreError, Migrations, Store};
use scd_hotkeys::{DEFAULT_MINI_PLAYER_CLICK_THROUGH, LEGACY_MINI_PLAYER_CLICK_THROUGH};
use scd_keychain::KeychainHandle;
use serde_json::Value;

use crate::import;
use crate::secret::{self, WALLHAVEN_API_KEY};
use crate::types::DesktopSettings;

const DOC_NAME: &str = "desktop-settings";
const WALLHAVEN_VERSION: u32 = 2;
const DOC_VERSION: u32 = 3;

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
    let migrations = Migrations::new(DOC_VERSION)
        .step(WALLHAVEN_VERSION, |value| {
            secret::strip_wallhaven_field(value, false)
        })
        .step(DOC_VERSION, migrate_click_through_hotkey);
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
    let mut rewrite_secret = false;
    if let Some(info) = inspection {
        match info.plain {
            Some(secret::PlainKey::Value(key)) => {
                match keychain.set_secret(WALLHAVEN_API_KEY, key.as_bytes()) {
                    Ok(()) => {
                        moved = true;
                        rewrite_secret = info.version >= WALLHAVEN_VERSION;
                    }
                    Err(error) => {
                        tracing::warn!(%error, "failed to move wallhaven api key to keychain");
                        keep_v1 = info.version < WALLHAVEN_VERSION;
                    }
                }
            }
            Some(secret::PlainKey::Empty) => {
                rewrite_secret = info.version >= WALLHAVEN_VERSION;
            }
            None => {}
        }
    }
    let migrations = if keep_v1 {
        Migrations::new(1)
    } else {
        Migrations::new(DOC_VERSION)
            .step(WALLHAVEN_VERSION, move |value| {
                secret::strip_wallhaven_field(value, moved)
            })
            .step(DOC_VERSION, migrate_click_through_hotkey)
    };
    let doc = store.doc_with::<DesktopSettings>(DOC_NAME, migrations)?;
    if rewrite_secret {
        let mut current = doc.get();
        if moved {
            current.wallhaven_api_key_set = true;
        }
        doc.set(current);
    }
    Ok(doc)
}

fn migrate_click_through_hotkey(mut value: Value) -> Result<Value, String> {
    let key = if value.get("global_hotkeys").is_some() {
        "global_hotkeys"
    } else {
        "globalHotkeys"
    };
    let Some(hotkeys) = value.get_mut(key).and_then(Value::as_object_mut) else {
        return Ok(value);
    };
    let action_key = if hotkeys.contains_key("mini_player_click_through") {
        "mini_player_click_through"
    } else {
        "miniPlayerClickThrough"
    };
    let is_legacy = hotkeys
        .get(action_key)
        .and_then(Value::as_str)
        .is_some_and(|raw| raw.trim() == LEGACY_MINI_PLAYER_CLICK_THROUGH);
    if !is_legacy {
        return Ok(value);
    }
    let taken = hotkeys.iter().any(|(k, val)| {
        k != action_key
            && val
                .as_str()
                .is_some_and(|raw| raw.trim() == DEFAULT_MINI_PLAYER_CLICK_THROUGH)
    });
    if !taken {
        hotkeys.insert(
            action_key.to_owned(),
            Value::String(DEFAULT_MINI_PLAYER_CLICK_THROUGH.to_owned()),
        );
    }
    Ok(value)
}
