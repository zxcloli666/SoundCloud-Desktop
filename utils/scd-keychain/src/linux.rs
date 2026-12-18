use std::sync::{Arc, Mutex, PoisonError};

use keyring_core::api::CredentialStoreApi;
use keyring_core::{Entry, Error};
use sc_chat::{ChatError, ChatResult, Zeroizing};
use zbus_secret_service_keyring_store::Store;

use crate::vault::Vault;

pub struct OsVault {
    service: String,
    store: Mutex<Option<Arc<Store>>>,
}

impl OsVault {
    pub fn new(service: &str) -> Self {
        Self {
            service: service.to_owned(),
            store: Mutex::new(None),
        }
    }

    fn store(&self, name: &str) -> ChatResult<Arc<Store>> {
        let mut slot = self.store.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(store) = slot.as_ref() {
            return Ok(Arc::clone(store));
        }
        let store = Store::new().map_err(|error| failed(name, error))?;
        *slot = Some(Arc::clone(&store));
        Ok(store)
    }

    fn drop_store(&self) {
        let mut slot = self.store.lock().unwrap_or_else(PoisonError::into_inner);
        *slot = None;
    }

    fn entry(&self, name: &str) -> ChatResult<Entry> {
        self.store(name)?
            .build(&self.service, name, None)
            .map_err(|error| failed(name, error))
    }
}

impl Drop for OsVault {
    fn drop(&mut self) {
        let store = self
            .store
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(store) = store {
            let _ = std::thread::spawn(move || drop(store)).join();
        }
    }
}

impl Vault for OsVault {
    fn load(&self, name: &str) -> ChatResult<Option<Zeroizing<Vec<u8>>>> {
        run_off_thread(|| match self.entry(name)?.get_secret() {
            Ok(secret) => Ok(Some(Zeroizing::new(secret))),
            Err(Error::NoEntry) => Ok(None),
            Err(error) => {
                self.drop_store();
                Err(failed(name, error))
            }
        })
    }

    fn save(&self, name: &str, secret: &[u8]) -> ChatResult<()> {
        run_off_thread(|| match self.entry(name)?.set_secret(secret) {
            Ok(()) => Ok(()),
            Err(error) => {
                self.drop_store();
                Err(failed(name, error))
            }
        })
    }

    fn delete(&self, name: &str) -> ChatResult<()> {
        run_off_thread(|| match self.entry(name)?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(error) => {
                self.drop_store();
                Err(failed(name, error))
            }
        })
    }
}

fn run_off_thread<T: Send>(op: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|scope| {
        scope
            .spawn(op)
            .join()
            .unwrap_or_else(|payload| std::panic::resume_unwind(payload))
    })
}

fn failed(name: &str, error: Error) -> ChatError {
    tracing::warn!(key = name, %error, "secret-service operation failed");
    if refused(&error) {
        ChatError::KeychainDenied
    } else {
        ChatError::Keychain
    }
}

fn refused(error: &Error) -> bool {
    match error {
        Error::NoStorageAccess(inner) | Error::PlatformFailure(inner) => inner
            .downcast_ref::<secret_service::Error>()
            .is_some_and(|failure| matches!(failure, secret_service::Error::Prompt)),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use secret_service::Error;
    use zbus_secret_service_keyring_store::errors::{decode_error, platform_failure};

    use super::{refused, run_off_thread};

    #[test]
    fn closed_unlock_prompt_is_refused_and_locked_store_is_not() {
        assert!(refused(&decode_error(Error::Prompt)));
        assert!(refused(&platform_failure(Error::Prompt)));
        assert!(!refused(&decode_error(Error::Locked)));
        assert!(!refused(&decode_error(Error::NoResult)));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn run_off_thread_allows_nested_tokio_block_on() {
        let out = run_off_thread(|| {
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(1)
                .enable_time()
                .build()
                .expect("nested tokio runtime builds on off-thread")
                .block_on(async { 42 })
        });
        assert_eq!(out, 42);
    }
}
