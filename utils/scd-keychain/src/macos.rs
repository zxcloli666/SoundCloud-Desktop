use std::sync::Arc;

use apple_native_keyring_store::keychain::Store;
use keyring_core::api::CredentialStoreApi;
use keyring_core::{Entry, Error};
use sc_chat::{ChatError, ChatResult, Zeroizing};

use crate::vault::Vault;

const USER_CANCELED: i32 = -128;
const AUTH_FAILED: i32 = -25293;
const INTERACTION_NOT_ALLOWED: i32 = -25308;

pub struct OsVault {
    service: String,
    store: Arc<Store>,
}

impl OsVault {
    pub fn new(service: &str) -> Self {
        let store = Store::new().expect("apple keychain store init is infallible");
        Self {
            service: service.to_owned(),
            store,
        }
    }

    fn entry(&self, name: &str) -> ChatResult<Entry> {
        self.store
            .build(&self.service, name, None)
            .map_err(|error| failed(name, error))
    }
}

impl Vault for OsVault {
    fn load(&self, name: &str) -> ChatResult<Option<Zeroizing<Vec<u8>>>> {
        match self.entry(name)?.get_secret() {
            Ok(secret) => Ok(Some(Zeroizing::new(secret))),
            Err(Error::NoEntry) => Ok(None),
            Err(error) => Err(failed(name, error)),
        }
    }

    fn save(&self, name: &str, secret: &[u8]) -> ChatResult<()> {
        self.entry(name)?
            .set_secret(secret)
            .map_err(|error| failed(name, error))
    }

    fn delete(&self, name: &str) -> ChatResult<()> {
        match self.entry(name)?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(error) => Err(failed(name, error)),
        }
    }
}

fn failed(name: &str, error: Error) -> ChatError {
    tracing::warn!(key = name, %error, "macos keychain operation failed");
    if refused(&error) {
        ChatError::KeychainDenied
    } else {
        ChatError::Keychain
    }
}

fn refused(error: &Error) -> bool {
    match error {
        Error::PlatformFailure(inner) | Error::NoStorageAccess(inner) => inner
            .downcast_ref::<security_framework::base::Error>()
            .is_some_and(|status| {
                matches!(
                    status.code(),
                    USER_CANCELED | AUTH_FAILED | INTERACTION_NOT_ALLOWED
                )
            }),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use apple_native_keyring_store::keychain::decode_error;
    use security_framework::base::Error;

    use super::refused;

    #[test]
    fn refused_mac_keychain_codes_are_classified() {
        for code in [-128, -25293, -25308] {
            assert!(refused(&decode_error(Error::from_code(code))), "{code}");
        }
        for code in [-25300, -25291, -34018] {
            assert!(!refused(&decode_error(Error::from_code(code))), "{code}");
        }
    }
}
