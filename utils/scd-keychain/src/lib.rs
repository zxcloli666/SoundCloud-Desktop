#[cfg(target_os = "android")]
mod android;
mod config;
#[cfg(any(target_os = "windows", test))]
mod cred_move;
mod file;
mod handle;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
mod reset;
mod rpc;
mod runtime;
mod store;
mod vault;
#[cfg(target_os = "windows")]
mod windows;

pub use crate::config::{
    CHAT_DIR, DEV_DIR, DEV_KEYCHAIN_SUFFIX, KEYCHAIN_SUFFIX, KeychainConfig, KeychainStatus,
    RELEASE_DIR, RELEASE_KEYCHAIN_SUFFIX, SLICE_KEY, StorageKind, should_fall_back,
};
pub use crate::handle::{KeychainHandle, register};
pub use crate::reset::RESET_RECENT_MS;
pub use crate::store::Keychain;
pub(crate) use crate::store::{erase, remove_marker, write_marker};
pub use crate::vault::{MemoryVault, Vault, validate_secret_name};
pub use sc_chat::{ChatError, ChatResult, KeyName, KeyStorage, KeyStore, Zeroizing};
pub use sc_chat_runtime::{ResetPlan, choose_plan as choose_reset_plan};
