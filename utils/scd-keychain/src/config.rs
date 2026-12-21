use std::path::PathBuf;

use sc_chat::KeyStorage;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::vault::{MemoryVault, Vault};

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

pub(crate) const STALE: &str = "keys-stale";
pub(crate) const MADE: &str = "keys-made";
pub(crate) const RESETTING: &str = "keys-resetting";
pub(crate) const RESET: &str = "keys-reset";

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
#[serde(rename_all = "snake_case")]
pub struct KeychainStatus {
    pub storage: StorageKind,
    pub denied: bool,
}

pub struct KeychainConfig {
    pub service: String,
    pub dir: PathBuf,
    pub database: PathBuf,
    pub reset_dirs: Vec<PathBuf>,
    pub(crate) vault: Option<Box<dyn Vault>>,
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

pub fn should_fall_back(storage: KeyStorage, has_local_state: bool) -> bool {
    storage == KeyStorage::Os && !has_local_state
}
