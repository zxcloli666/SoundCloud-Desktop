use std::path::Path;

use sc_store::{Doc, Error, Migrations, Store};
use serde::{Deserialize, Serialize};

use crate::legacy;

const DOC_NAME: &str = "auth";
const DOC_VERSION: u32 = 1;
#[cfg(target_os = "android")]
const SECRET_NAME: &str = "auth-session-token";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Stored {
    pub token: Option<String>,
    pub premium: bool,
}

impl Stored {
    pub(crate) fn signed_in(token: String, premium: bool) -> Self {
        Self {
            token: Some(token),
            premium,
        }
    }

    fn usable(&self) -> bool {
        self.token.as_deref().is_some_and(usable)
    }
}

pub(crate) fn usable(token: &str) -> bool {
    let token = token.trim();
    !token.is_empty() && token != "undefined" && token != "null"
}

pub(crate) fn open(store: &Store, data_dir: &Path) -> Result<Doc<Stored>, Error> {
    let existed = store.root().join(format!("{DOC_NAME}.json")).exists();
    let doc = store.doc_with::<Stored>(DOC_NAME, Migrations::new(DOC_VERSION))?;
    if !existed && let Some(imported) = legacy::import(data_dir) {
        doc.set(imported);
    }
    if !doc.read(Stored::usable) && doc.get() != Stored::default() {
        doc.set(Stored::default());
    }
    #[cfg(target_os = "android")]
    {
        let stored = doc.get();
        if let Some(token) = stored.token.as_deref().filter(|token| usable(token)) {
            let already_saved = load_android_secret().is_some();
            if !already_saved && let Err(error) = scd_android_secret::save(SECRET_NAME, token.as_bytes()) {
                tracing::warn!(%error, "failed to move auth token to Android Keystore");
            }
        }
        if stored.token.is_some() && load_android_secret().is_some() {
            doc.set(Stored {
                token: None,
                premium: stored.premium,
            });
        }
        if let Some(bytes) = scd_android_secret::load(SECRET_NAME)
            && !String::from_utf8(bytes).is_ok_and(|token| usable(&token))
        {
            let _ = scd_android_secret::delete(SECRET_NAME);
        }
    }
    Ok(doc)
}

#[cfg(target_os = "android")]
fn load_android_secret() -> Option<String> {
    scd_android_secret::load(SECRET_NAME)
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .filter(|token| usable(token))
}

pub(crate) fn token(doc: &Doc<Stored>) -> Option<String> {
    #[cfg(target_os = "android")]
    {
        let _ = doc;
        load_android_secret()
    }
    #[cfg(not(target_os = "android"))]
    {
        doc.read(|stored| stored.token.clone())
    }
}

pub(crate) fn save_session(doc: &Doc<Stored>, token: &str) {
    #[cfg(target_os = "android")]
    {
        match scd_android_secret::save(SECRET_NAME, token.as_bytes()) {
            Ok(()) => {
                doc.update(|stored| {
                    let changed = stored.token.is_some() || stored.premium;
                    if changed {
                        stored.token = None;
                        stored.premium = false;
                    }
                    changed
                });
            }
            Err(error) => {
                tracing::warn!(%error, "failed to store auth token in Android Keystore");
                doc.set(Stored::signed_in(token.to_owned(), false));
            }
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        doc.set(Stored::signed_in(token.to_owned(), false));
    }
}

pub(crate) fn clear_session(doc: &Doc<Stored>) {
    #[cfg(target_os = "android")]
    {
        let _ = scd_android_secret::delete(SECRET_NAME);
    }
    doc.set(Stored::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_tokens_are_not_sessions() {
        assert!(usable("abc"));
        for token in ["", "  ", "undefined", "null"] {
            assert!(!usable(token), "{token:?}");
        }
    }
}
