use std::path::PathBuf;
use std::sync::Arc;

use sc_app::{Builder, Slice};
use sc_chat::{ChatResult, KeyName, KeyStorage, KeyStore, Zeroizing};
use sc_chat_runtime::ResetPlan;
use tokio::sync::Notify;

use crate::config::{KeychainConfig, KeychainStatus, SLICE_KEY};
use crate::rpc;
use crate::store::Keychain;

#[derive(Clone)]
pub struct KeychainHandle {
    inner: Arc<Keychain>,
    slice: Option<Slice<KeychainStatus>>,
}

impl KeychainHandle {
    pub fn from_keychain(keychain: Arc<Keychain>) -> Self {
        Self {
            inner: keychain,
            slice: None,
        }
    }

    pub fn in_memory(dir: impl Into<PathBuf>, database: impl Into<PathBuf>) -> Self {
        Self::from_keychain(Arc::new(Keychain::in_memory(dir, database)))
    }

    pub fn keychain(&self) -> Arc<Keychain> {
        Arc::clone(&self.inner)
    }

    pub fn slice(&self) -> Option<&Slice<KeychainStatus>> {
        self.slice.as_ref()
    }

    pub fn status(&self) -> KeychainStatus {
        self.inner.status()
    }

    pub fn denied(&self) -> bool {
        self.inner.denied()
    }

    pub fn allow(&self) {
        self.inner.allow();
    }

    pub fn refusals(&self) -> &Notify {
        self.inner.refusals()
    }

    pub fn may_fall_back(&self) -> bool {
        self.inner.may_fall_back()
    }

    pub fn fall_back(&self) -> ChatResult<()> {
        self.inner.fall_back()
    }

    pub fn wipe(&self) -> ChatResult<()> {
        self.inner.wipe()
    }

    pub fn sweep(&self) -> ChatResult<()> {
        self.inner.sweep()
    }

    pub fn reset(&self, plan: ResetPlan) -> ChatResult<()> {
        self.inner.reset(plan)
    }

    pub fn reset_lately(&self) -> bool {
        self.inner.reset_lately()
    }

    pub fn choose_reset_plan(&self, chats_open: bool) -> ResetPlan {
        self.inner.choose_reset_plan(chats_open)
    }

    pub fn get_secret(&self, name: &str) -> ChatResult<Option<Zeroizing<Vec<u8>>>> {
        self.inner.get_secret(name)
    }

    pub fn set_secret(&self, name: &str, secret: &[u8]) -> ChatResult<()> {
        self.inner.set_secret(name, secret)
    }

    pub fn delete_secret(&self, name: &str) -> ChatResult<()> {
        self.inner.delete_secret(name)
    }
}

impl KeyStore for KeychainHandle {
    fn storage(&self) -> KeyStorage {
        self.inner.storage()
    }

    fn load(&self, name: KeyName) -> ChatResult<Option<Zeroizing<Vec<u8>>>> {
        self.inner.load(name)
    }

    fn save(&self, name: KeyName, secret: &[u8]) -> ChatResult<()> {
        self.inner.save(name, secret)
    }

    fn delete(&self, name: KeyName) -> ChatResult<()> {
        self.inner.delete(name)
    }
}

pub fn register(app: &mut Builder, config: KeychainConfig) -> KeychainHandle {
    let keychain = Arc::new(Keychain::new(config));
    let slice = app.slice(SLICE_KEY, keychain.status());
    keychain.attach_slice(slice.clone());
    let handle = KeychainHandle {
        inner: keychain,
        slice: Some(slice),
    };
    app.provide(handle.clone());
    rpc::register_methods(app);
    handle
}
