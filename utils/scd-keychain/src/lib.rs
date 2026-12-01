#[cfg(any(target_os = "windows", test))]
mod cred_move;
mod file;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
mod reset;
mod rpc;
mod runtime;
mod vault;
#[cfg(target_os = "windows")]
mod windows;

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{Builder, Slice};
use sc_chat::crypto::DeviceKeys;
use serde::{Deserialize, Serialize};
use tokio::sync::Notify;
use ts_rs::TS;

use crate::file::FileVault;

pub use crate::reset::RESET_RECENT_MS;
pub use crate::vault::{MemoryVault, Vault, validate_secret_name};
pub use sc_chat::{ChatError, ChatResult, KeyName, KeyStorage, KeyStore, Zeroizing};
pub use sc_chat_runtime::{ResetPlan, choose_plan as choose_reset_plan};

pub const SLICE_KEY: &str = "keychain.status";
pub const RELEASE_KEYCHAIN_SUFFIX: &str = ".chat";
pub const DEV_KEYCHAIN_SUFFIX: &str = ".chat.dev";
pub const KEYCHAIN_SUFFIX: &str = if cfg!(debug_assertions) {
    DEV_KEYCHAIN_SUFFIX
} else {
    RELEASE_KEYCHAIN_SUFFIX
};
pub const RELEASE_DIR: &str = "chat";
pub const DEV_DIR: &str = "chat-dev";
pub const CHAT_DIR: &str = if cfg!(debug_assertions) {
    DEV_DIR
} else {
    RELEASE_DIR
};

const STALE: &str = "keys-stale";
const MADE: &str = "keys-made";
const RESETTING: &str = "keys-resetting";
const RESET: &str = "keys-reset";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum StorageKind {
    Os,
    File,
}

impl From<KeyStorage> for StorageKind {
    fn from(storage: KeyStorage) -> Self {
        match storage {
            KeyStorage::Os => Self::Os,
            KeyStorage::File => Self::File,
        }
    }
}

impl From<StorageKind> for KeyStorage {
    fn from(storage: StorageKind) -> Self {
        match storage {
            StorageKind::Os => Self::Os,
            StorageKind::File => Self::File,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KeychainStatus {
    pub storage: StorageKind,
    pub denied: bool,
}

pub struct KeychainConfig {
    pub service: String,
    pub dir: PathBuf,
    pub database: PathBuf,
    pub reset_dirs: Vec<PathBuf>,
    vault: Option<Box<dyn Vault>>,
}

impl KeychainConfig {
    pub fn system(identifier: &str, dir: impl Into<PathBuf>, database: impl Into<PathBuf>) -> Self {
        Self {
            service: format!("{identifier}{KEYCHAIN_SUFFIX}"),
            dir: dir.into(),
            database: database.into(),
            reset_dirs: Vec::new(),
            vault: None,
        }
    }

    pub fn in_memory(dir: impl Into<PathBuf>, database: impl Into<PathBuf>) -> Self {
        Self::with_vault(dir, database, Box::new(MemoryVault::new()))
    }

    pub fn with_vault(
        dir: impl Into<PathBuf>,
        database: impl Into<PathBuf>,
        vault: Box<dyn Vault>,
    ) -> Self {
        Self {
            service: String::new(),
            dir: dir.into(),
            database: database.into(),
            reset_dirs: Vec::new(),
            vault: Some(vault),
        }
    }

    pub fn with_service(mut self, service: impl Into<String>) -> Self {
        self.service = service.into();
        self
    }

    pub fn with_reset_dirs(mut self, dirs: Vec<PathBuf>) -> Self {
        self.reset_dirs = dirs;
        self
    }
}

pub struct Keychain {
    os: Box<dyn Vault>,
    file: FileVault,
    database: PathBuf,
    reset_dirs: Vec<PathBuf>,
    stale: PathBuf,
    made: PathBuf,
    resetting: PathBuf,
    reset: PathBuf,
    storage: Mutex<KeyStorage>,
    denied: AtomicBool,
    refusals: Notify,
    asking: Mutex<()>,
    slice: Mutex<Option<Slice<KeychainStatus>>>,
}

impl Keychain {
    pub fn new(config: KeychainConfig) -> Self {
        let os = config
            .vault
            .unwrap_or_else(|| device_vault(&config.service));
        let file = FileVault::new(&config.dir);
        let storage = if file.exists() {
            KeyStorage::File
        } else {
            KeyStorage::Os
        };
        Self {
            os,
            file,
            database: config.database,
            reset_dirs: config.reset_dirs,
            stale: config.dir.join(STALE),
            made: config.dir.join(MADE),
            resetting: config.dir.join(RESETTING),
            reset: config.dir.join(RESET),
            storage: Mutex::new(storage),
            denied: AtomicBool::new(false),
            refusals: Notify::new(),
            asking: Mutex::new(()),
            slice: Mutex::new(None),
        }
    }

    pub fn in_memory(dir: impl Into<PathBuf>, database: impl Into<PathBuf>) -> Self {
        Self::new(KeychainConfig::in_memory(dir, database))
    }

    pub fn status(&self) -> KeychainStatus {
        let storage = self.storage();
        KeychainStatus {
            storage: storage.into(),
            denied: storage == KeyStorage::Os && self.denied.load(Ordering::SeqCst),
        }
    }

    pub fn denied(&self) -> bool {
        self.storage() == KeyStorage::Os && self.denied.load(Ordering::SeqCst)
    }

    pub fn allow(&self) {
        self.denied.store(false, Ordering::SeqCst);
        self.publish();
    }

    pub fn refusals(&self) -> &Notify {
        &self.refusals
    }

    pub fn may_fall_back(&self) -> bool {
        should_fall_back(self.storage(), self.has_local_state())
    }

    pub fn file_vault_dir(&self) -> &Path {
        self.file.dir()
    }

    pub fn fall_back(&self) -> ChatResult<()> {
        let _one_prompt_at_a_time = self.asking.lock().unwrap_or_else(PoisonError::into_inner);
        self.fall_back_held()
    }

    pub fn wipe(&self) -> ChatResult<()> {
        let _one_at_a_time = DeviceKeys::exclusive();
        self.wipe_held()
    }

    pub fn sweep(&self) -> ChatResult<()> {
        if !self.resetting.exists() && !self.stale.exists() {
            return Ok(());
        }
        let _one_at_a_time = DeviceKeys::exclusive();
        if let Some(plan) = self.unfinished_reset() {
            self.reset_held(plan)
        } else if self.stale.exists() {
            self.wipe_held()
        } else {
            Ok(())
        }
    }

    pub fn get_secret(&self, name: &str) -> ChatResult<Option<Zeroizing<Vec<u8>>>> {
        validate_secret_name(name)?;
        self.run(|vault| vault.load(name))
    }

    pub fn set_secret(&self, name: &str, secret: &[u8]) -> ChatResult<()> {
        validate_secret_name(name)?;
        self.run(|vault| vault.save(name, secret))
    }

    pub fn delete_secret(&self, name: &str) -> ChatResult<()> {
        validate_secret_name(name)?;
        self.run(|vault| vault.delete(name))
    }

    fn attach_slice(&self, slice: Slice<KeychainStatus>) {
        *self.slice.lock().unwrap_or_else(PoisonError::into_inner) = Some(slice);
        self.publish();
    }

    fn publish(&self) {
        let current = self.status();
        let slot = self.slice.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(slice) = slot.as_ref()
            && slice.get() != current
        {
            slice.set(current);
        }
    }

    fn has_local_state(&self) -> bool {
        self.database.exists() || self.stale.exists() || self.made.exists()
    }

    fn note_os_keys(&self) {
        if self.storage() != KeyStorage::Os || self.made.exists() {
            return;
        }
        if let Err(error) = write_marker(&self.made, &[]) {
            tracing::warn!(%error, "failed to write keys-made marker");
        }
    }

    fn fall_back_held(&self) -> ChatResult<()> {
        self.file.create()?;
        self.denied.store(false, Ordering::SeqCst);
        self.set_storage(KeyStorage::File);
        tracing::warn!("os keychain is unavailable, secrets moved to a 0600 file");
        Ok(())
    }

    fn wipe_held(&self) -> ChatResult<()> {
        let storage = self.storage();
        let wiped = KeyName::ALL
            .into_iter()
            .try_for_each(|name| self.ask(storage, |vault| erase(vault, name)));
        match wiped {
            Ok(()) => remove_marker(&self.stale).and(remove_marker(&self.made)),
            Err(error) => {
                if let Err(marker) = write_marker(&self.stale, &[]) {
                    tracing::warn!(%marker, "failed to write keys-stale marker");
                }
                Err(error)
            }
        }
    }

    pub(crate) fn set_storage(&self, storage: KeyStorage) {
        *self.storage.lock().unwrap_or_else(PoisonError::into_inner) = storage;
        self.publish();
    }

    fn vault(&self, storage: KeyStorage) -> &dyn Vault {
        match storage {
            KeyStorage::Os => self.os.as_ref(),
            KeyStorage::File => &self.file,
        }
    }

    fn ask<T>(
        &self,
        storage: KeyStorage,
        op: impl Fn(&dyn Vault) -> ChatResult<T>,
    ) -> ChatResult<T> {
        let _one_prompt_at_a_time = self.asking.lock().unwrap_or_else(PoisonError::into_inner);
        self.call_held(storage, op)
    }

    fn call_held<T>(
        &self,
        storage: KeyStorage,
        op: impl Fn(&dyn Vault) -> ChatResult<T>,
    ) -> ChatResult<T> {
        if storage == KeyStorage::Os && self.denied.load(Ordering::SeqCst) {
            return Err(ChatError::KeychainDenied);
        }
        let done = op(self.vault(storage));
        if matches!(done, Err(ChatError::KeychainDenied))
            && !self.denied.swap(true, Ordering::SeqCst)
        {
            tracing::warn!("keychain access refused, waiting for user retry");
            self.publish();
            self.refusals.notify_one();
        }
        done
    }

    fn run<T>(&self, op: impl Fn(&dyn Vault) -> ChatResult<T>) -> ChatResult<T> {
        let _one_prompt_at_a_time = self.asking.lock().unwrap_or_else(PoisonError::into_inner);
        let storage = self.storage();
        match self.call_held(storage, &op) {
            Err(ChatError::Keychain) if should_fall_back(storage, self.has_local_state()) => {
                self.fall_back_held()?;
                self.call_held(KeyStorage::File, &op)
            }
            done => done,
        }
    }
}

impl KeyStore for Keychain {
    fn storage(&self) -> KeyStorage {
        *self.storage.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn load(&self, name: KeyName) -> ChatResult<Option<Zeroizing<Vec<u8>>>> {
        let loaded = self.run(|vault| vault.load(name.as_str()))?;
        if loaded.is_some() {
            self.note_os_keys();
        }
        Ok(loaded)
    }

    fn save(&self, name: KeyName, secret: &[u8]) -> ChatResult<()> {
        self.run(|vault| vault.save(name.as_str(), secret))?;
        self.note_os_keys();
        Ok(())
    }

    fn delete(&self, name: KeyName) -> ChatResult<()> {
        self.run(|vault| vault.delete(name.as_str()))
    }
}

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

#[cfg(target_os = "macos")]
fn device_vault(service: &str) -> Box<dyn Vault> {
    Box::new(macos::OsVault::new(service))
}

#[cfg(target_os = "linux")]
fn device_vault(service: &str) -> Box<dyn Vault> {
    Box::new(linux::OsVault::new(service))
}

#[cfg(target_os = "windows")]
fn device_vault(service: &str) -> Box<dyn Vault> {
    Box::new(windows::CredVault::new(service))
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
fn device_vault(_service: &str) -> Box<dyn Vault> {
    Box::new(MemoryVault::new())
}

pub(crate) fn erase(vault: &dyn Vault, name: KeyName) -> ChatResult<()> {
    vault.delete(name.as_str())?;
    if vault.load(name.as_str())?.is_none() {
        return Ok(());
    }
    tracing::warn!(key = name.as_str(), "keychain entry remained after delete");
    Err(ChatError::Keychain)
}

pub(crate) fn write_marker(path: &Path, content: &[u8]) -> ChatResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            tracing::warn!(path = %parent.display(), %error, "failed to create marker dir");
            ChatError::Store
        })?;
    }
    fs::write(path, content).map_err(|error| {
        tracing::warn!(path = %path.display(), %error, "failed to write key marker");
        ChatError::Store
    })
}

pub(crate) fn remove_marker(path: &Path) -> ChatResult<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            tracing::warn!(path = %path.display(), %error, "failed to remove key marker");
            Err(ChatError::Store)
        }
        _ => Ok(()),
    }
}

pub fn should_fall_back(storage: KeyStorage, has_local_state: bool) -> bool {
    storage == KeyStorage::Os && !has_local_state
}
