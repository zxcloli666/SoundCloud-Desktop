use std::fs;
use std::path::Path;

use scd_keychain::{ChatError, KeychainHandle, Zeroizing};
use serde_json::Value;

pub const WALLHAVEN_API_KEY: &str = "wallhaven-api-key";

pub(crate) enum PlainKey {
    Value(String),
    Empty,
}

pub(crate) struct DocInspection {
    pub version: u32,
    pub plain: Option<PlainKey>,
}

pub(crate) fn inspect_doc(path: &Path) -> Option<DocInspection> {
    let bytes = fs::read(path).ok()?;
    let root: Value = serde_json::from_slice(&bytes).ok()?;
    let obj = root.as_object()?;
    let version = obj.get("version").and_then(Value::as_u64).unwrap_or(0) as u32;
    let body = obj
        .get("value")
        .or_else(|| obj.get("state"))
        .and_then(Value::as_object)?;
    let plain = body
        .get("wallhaven_api_key")
        .or_else(|| body.get("wallhavenApiKey"))
        .map(|raw| match raw.as_str() {
            Some(text) if !text.trim().is_empty() => PlainKey::Value(text.trim().to_owned()),
            _ => PlainKey::Empty,
        });
    Some(DocInspection { version, plain })
}

pub(crate) fn apply_wallhaven_key(keychain: &KeychainHandle, raw: &str) -> Result<bool, ChatError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        keychain.delete_secret(WALLHAVEN_API_KEY)?;
        Ok(false)
    } else {
        keychain.set_secret(WALLHAVEN_API_KEY, trimmed.as_bytes())?;
        Ok(true)
    }
}

pub(crate) fn read_wallhaven_key(
    keychain: &KeychainHandle,
) -> Result<Option<Zeroizing<String>>, ChatError> {
    let Some(bytes) = keychain.get_secret(WALLHAVEN_API_KEY)? else {
        return Ok(None);
    };
    let text = String::from_utf8(bytes.to_vec()).map_err(|_| ChatError::Keychain)?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    Ok(Some(Zeroizing::new(trimmed.to_owned())))
}

pub(crate) fn strip_wallhaven_field(mut value: Value, mark_set: bool) -> Result<Value, String> {
    if let Some(obj) = value.as_object_mut() {
        obj.remove("wallhavenApiKey");
        obj.remove("wallhaven_api_key");
        if mark_set {
            obj.insert("wallhaven_api_key_set".to_owned(), Value::Bool(true));
        }
    }
    Ok(value)
}
