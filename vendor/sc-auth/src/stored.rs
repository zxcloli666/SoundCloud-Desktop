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

pub(crate) trait TokenVault {
    fn load(&self) -> Result<Option<String>, String>;
    fn save(&self, token: &str) -> Result<(), String>;
    fn delete(&self) -> Result<(), String>;
}

#[cfg(target_os = "android")]
struct AndroidVault;

#[cfg(target_os = "android")]
impl TokenVault for AndroidVault {
    fn load(&self) -> Result<Option<String>, String> {
        let Some(bytes) = scd_android_secret::load(SECRET_NAME)? else {
            return Ok(None);
        };
        let token = String::from_utf8(bytes).ok();
        if let Some(token) = token.as_deref().filter(|token| usable(token)) {
            return Ok(Some(token.to_owned()));
        }
        tracing::warn!("invalid auth token in Android Keystore, removing");
        scd_android_secret::delete(SECRET_NAME)?;
        Ok(None)
    }

    fn save(&self, token: &str) -> Result<(), String> {
        scd_android_secret::save(SECRET_NAME, token.as_bytes())
    }

    fn delete(&self) -> Result<(), String> {
        scd_android_secret::delete(SECRET_NAME)
    }
}

#[cfg(target_os = "android")]
fn platform_vault() -> Option<&'static dyn TokenVault> {
    static VAULT: AndroidVault = AndroidVault;
    Some(&VAULT)
}

#[cfg(not(target_os = "android"))]
fn platform_vault() -> Option<&'static dyn TokenVault> {
    None
}

pub(crate) fn open(store: &Store, data_dir: &Path) -> Result<Doc<Stored>, Error> {
    open_with(store, data_dir, platform_vault())
}

fn open_with(
    store: &Store,
    data_dir: &Path,
    vault: Option<&dyn TokenVault>,
) -> Result<Doc<Stored>, Error> {
    let existed = store.root().join(format!("{DOC_NAME}.json")).exists();
    let doc = store.doc_with::<Stored>(DOC_NAME, Migrations::new(DOC_VERSION))?;
    if !existed && let Some(imported) = legacy::import(data_dir) {
        doc.set(imported);
    }
    if let Some(vault) = vault {
        migrate_doc_token(&doc, vault);
    } else if !doc.read(Stored::usable) && doc.get() != Stored::default() {
        doc.set(Stored::default());
    }
    Ok(doc)
}

fn migrate_doc_token(doc: &Doc<Stored>, vault: &dyn TokenVault) {
    if let Some(token) = doc.get().token {
        if usable(&token) {
            match vault.save(&token) {
                Ok(()) => {
                    clear_doc_token(doc, Some(&token));
                }
                Err(error) => {
                    tracing::warn!(%error, "failed to move auth token to Android Keystore");
                    clear_doc_token(doc, None);
                }
            }
        } else {
            clear_doc_token(doc, None);
        }
    }
    match vault.load() {
        Ok(Some(_)) | Ok(None) => {}
        Err(error) => {
            tracing::warn!(%error, "failed to read auth token from Android Keystore");
        }
    }
}

fn clear_doc_token(doc: &Doc<Stored>, only_if: Option<&str>) {
    doc.update(|stored| {
        let matches = only_if.is_none_or(|token| stored.token.as_deref() == Some(token));
        if !matches || stored.token.is_none() {
            return false;
        }
        stored.token = None;
        true
    });
}

pub(crate) fn token(doc: &Doc<Stored>) -> Option<String> {
    token_with(doc, platform_vault())
}

fn token_with(doc: &Doc<Stored>, vault: Option<&dyn TokenVault>) -> Option<String> {
    match vault {
        Some(vault) => match vault.load() {
            Ok(token) => token,
            Err(error) => {
                tracing::warn!(%error, "failed to read auth token from Android Keystore");
                None
            }
        },
        None => doc.read(|stored| stored.token.clone()),
    }
}

pub(crate) fn save_session(doc: &Doc<Stored>, token: &str) -> Result<(), String> {
    save_session_with(doc, token, platform_vault())
}

fn save_session_with(
    doc: &Doc<Stored>,
    token: &str,
    vault: Option<&dyn TokenVault>,
) -> Result<(), String> {
    match vault {
        Some(vault) => {
            vault.save(token)?;
            doc.update(|stored| {
                let changed = stored.token.is_some() || stored.premium;
                if changed {
                    stored.token = None;
                    stored.premium = false;
                }
                changed
            });
            Ok(())
        }
        None => {
            doc.set(Stored::signed_in(token.to_owned(), false));
            Ok(())
        }
    }
}

pub(crate) fn clear_session(doc: &Doc<Stored>) -> Result<(), String> {
    clear_session_with(doc, platform_vault())
}

fn clear_session_with(doc: &Doc<Stored>, vault: Option<&dyn TokenVault>) -> Result<(), String> {
    if let Some(vault) = vault {
        vault.delete()?;
        if vault.load()?.is_some() {
            tracing::warn!("auth token remained after Android Keystore delete");
            return Err("auth token remained after Android Keystore delete".to_owned());
        }
    }
    doc.set(Stored::default());
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use sc_store::Doc;
    use tokio::runtime::Handle;

    #[derive(Default)]
    struct FakeState {
        token: Option<String>,
        fail_load: bool,
        fail_save: bool,
        fail_delete: bool,
        delete_leaves_token: bool,
        saves: Vec<String>,
        deletes: usize,
    }

    #[derive(Default)]
    struct FakeVault {
        state: Mutex<FakeState>,
    }

    impl FakeVault {
        fn with_token(token: &str) -> Self {
            Self {
                state: Mutex::new(FakeState {
                    token: Some(token.to_owned()),
                    ..FakeState::default()
                }),
            }
        }

        fn with(self, change: impl FnOnce(&mut FakeState)) -> Self {
            change(&mut self.state.lock().unwrap());
            self
        }

        fn token(&self) -> Option<String> {
            self.state.lock().unwrap().token.clone()
        }

        fn saves(&self) -> Vec<String> {
            self.state.lock().unwrap().saves.clone()
        }

        fn deletes(&self) -> usize {
            self.state.lock().unwrap().deletes
        }
    }

    impl TokenVault for FakeVault {
        fn load(&self) -> Result<Option<String>, String> {
            let state = self.state.lock().unwrap();
            if state.fail_load {
                return Err("keystore read failed".to_owned());
            }
            Ok(state.token.clone())
        }

        fn save(&self, token: &str) -> Result<(), String> {
            let mut state = self.state.lock().unwrap();
            state.saves.push(token.to_owned());
            if state.fail_save {
                return Err("keystore write failed".to_owned());
            }
            state.token = Some(token.to_owned());
            Ok(())
        }

        fn delete(&self) -> Result<(), String> {
            let mut state = self.state.lock().unwrap();
            state.deletes += 1;
            if state.fail_delete {
                return Err("keystore delete failed".to_owned());
            }
            if !state.delete_leaves_token {
                state.token = None;
            }
            Ok(())
        }
    }

    fn store_in(dir: &Path) -> Store {
        Store::new(dir.join("state"), Handle::current()).with_throttle(std::time::Duration::ZERO)
    }

    fn auth_json(dir: &Path) -> String {
        std::fs::read_to_string(dir.join("state").join("auth.json")).unwrap()
    }

    async fn seed_doc(dir: &Path, stored: Stored) {
        let store = store_in(dir);
        let doc: Doc<Stored> = store
            .doc_with(DOC_NAME, Migrations::new(DOC_VERSION))
            .unwrap();
        doc.set(stored);
        doc.flush().await.unwrap();
    }

    #[test]
    fn placeholder_tokens_are_not_sessions() {
        assert!(usable("abc"));
        for token in ["", "  ", "undefined", "null"] {
            assert!(!usable(token), "{token:?}");
        }
    }

    #[tokio::test]
    async fn login_keeps_the_token_out_of_json_and_restart_keeps_premium() {
        let dir = tempfile::tempdir().unwrap();
        let vault = FakeVault::default();
        let store = store_in(dir.path());
        let doc = open_with(&store, dir.path(), Some(&vault)).unwrap();

        save_session_with(&doc, "token-one", Some(&vault)).unwrap();
        assert_eq!(vault.token().as_deref(), Some("token-one"));
        assert_eq!(doc.get().token, None);
        doc.set(Stored {
            token: None,
            premium: true,
        });
        doc.flush().await.unwrap();
        drop(doc);

        let json = auth_json(dir.path());
        assert!(!json.contains("token-one"), "{json}");
        assert!(json.contains("\"premium\":true"), "{json}");

        let store = store_in(dir.path());
        let reopened = open_with(&store, dir.path(), Some(&vault)).unwrap();
        assert_eq!(
            token_with(&reopened, Some(&vault)).as_deref(),
            Some("token-one")
        );
        assert!(reopened.get().premium);
        assert_eq!(reopened.get().token, None);
    }

    #[tokio::test]
    async fn newer_json_token_wins_over_an_older_keystore_token() {
        let dir = tempfile::tempdir().unwrap();
        seed_doc(
            dir.path(),
            Stored {
                token: Some("newer-token".to_owned()),
                premium: true,
            },
        )
        .await;
        let vault = FakeVault::with_token("older-token");
        let store = store_in(dir.path());
        let doc = open_with(&store, dir.path(), Some(&vault)).unwrap();
        doc.flush().await.unwrap();

        assert_eq!(vault.saves(), ["newer-token"]);
        assert_eq!(vault.token().as_deref(), Some("newer-token"));
        assert_eq!(
            token_with(&doc, Some(&vault)).as_deref(),
            Some("newer-token")
        );
        assert_eq!(doc.get().token, None);
        assert!(doc.get().premium);
        assert!(!auth_json(dir.path()).contains("newer-token"));
    }

    #[tokio::test]
    async fn premium_survives_when_the_doc_has_no_token() {
        let dir = tempfile::tempdir().unwrap();
        seed_doc(
            dir.path(),
            Stored {
                token: None,
                premium: true,
            },
        )
        .await;
        let vault = FakeVault::with_token("kept-token");
        let store = store_in(dir.path());
        let doc = open_with(&store, dir.path(), Some(&vault)).unwrap();

        assert!(doc.get().premium);
        assert_eq!(doc.get().token, None);
        assert_eq!(
            token_with(&doc, Some(&vault)).as_deref(),
            Some("kept-token")
        );
    }

    #[tokio::test]
    async fn failed_save_returns_error_and_leaves_no_plaintext_token() {
        let dir = tempfile::tempdir().unwrap();
        let vault = FakeVault::default().with(|state| state.fail_save = true);
        let store = store_in(dir.path());
        let doc = open_with(&store, dir.path(), Some(&vault)).unwrap();

        assert!(save_session_with(&doc, "secret-token", Some(&vault)).is_err());
        assert_eq!(vault.token(), None);
        assert_eq!(doc.get().token, None);
        doc.flush().await.unwrap();
        let json =
            std::fs::read_to_string(dir.path().join("state").join("auth.json")).unwrap_or_default();
        assert!(!json.contains("secret-token"), "{json}");
    }

    #[tokio::test]
    async fn failed_migration_does_not_leave_the_legacy_plaintext_token() {
        let dir = tempfile::tempdir().unwrap();
        seed_doc(
            dir.path(),
            Stored {
                token: Some("legacy-secret".to_owned()),
                premium: true,
            },
        )
        .await;
        let vault = FakeVault::default().with(|state| state.fail_save = true);
        let store = store_in(dir.path());
        let doc = open_with(&store, dir.path(), Some(&vault)).unwrap();
        doc.flush().await.unwrap();

        assert_eq!(doc.get().token, None);
        assert!(doc.get().premium);
        assert!(!auth_json(dir.path()).contains("legacy-secret"));
    }

    #[tokio::test]
    async fn failed_delete_keeps_the_session_and_retry_clears_it() {
        let dir = tempfile::tempdir().unwrap();
        let vault = FakeVault::with_token("live-token").with(|state| state.fail_delete = true);
        let store = store_in(dir.path());
        let doc = open_with(&store, dir.path(), Some(&vault)).unwrap();
        doc.set(Stored {
            token: None,
            premium: true,
        });

        assert!(clear_session_with(&doc, Some(&vault)).is_err());
        assert_eq!(
            token_with(&doc, Some(&vault)).as_deref(),
            Some("live-token")
        );
        assert!(doc.get().premium);
        assert_eq!(vault.deletes(), 1);

        vault.state.lock().unwrap().fail_delete = false;
        vault.state.lock().unwrap().delete_leaves_token = true;
        assert!(clear_session_with(&doc, Some(&vault)).is_err());
        assert_eq!(
            token_with(&doc, Some(&vault)).as_deref(),
            Some("live-token")
        );
        assert!(doc.get().premium);

        vault.state.lock().unwrap().delete_leaves_token = false;
        clear_session_with(&doc, Some(&vault)).unwrap();
        assert_eq!(vault.token(), None);
        assert_eq!(token_with(&doc, Some(&vault)), None);
        assert_eq!(doc.get(), Stored::default());
    }

    #[tokio::test]
    async fn load_error_is_not_treated_as_a_missing_token() {
        let dir = tempfile::tempdir().unwrap();
        let vault = FakeVault::with_token("live-token").with(|state| state.fail_load = true);
        let store = store_in(dir.path());
        let doc = open_with(&store, dir.path(), Some(&vault)).unwrap();

        assert_eq!(token_with(&doc, Some(&vault)), None);
        assert!(vault.load().is_err());
        assert_eq!(vault.state.lock().unwrap().deletes, 0);
    }
}
