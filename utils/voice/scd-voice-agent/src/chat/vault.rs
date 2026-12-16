use std::sync::{Mutex, PoisonError};

use scd_keychain::KeychainHandle;

pub const API_KEY_SECRET: &str = "voice-custom-llm-key";

pub trait ApiKeyVault: Send + Sync {
    fn load(&self) -> Result<Option<String>, String>;
    fn save(&self, key: &str) -> Result<(), String>;
    fn clear(&self) -> Result<(), String>;
}

pub struct KeychainApiKeyVault(pub KeychainHandle);

impl ApiKeyVault for KeychainApiKeyVault {
    fn load(&self) -> Result<Option<String>, String> {
        let Some(secret) = self
            .0
            .get_secret(API_KEY_SECRET)
            .map_err(|err| err.to_string())?
        else {
            return Ok(None);
        };
        String::from_utf8(secret.to_vec())
            .map(|s| (!s.trim().is_empty()).then_some(s))
            .map_err(|_| "stored api key is not utf-8".to_owned())
    }

    fn save(&self, key: &str) -> Result<(), String> {
        self.0
            .set_secret(API_KEY_SECRET, key.as_bytes())
            .map_err(|err| err.to_string())
    }

    fn clear(&self) -> Result<(), String> {
        self.0
            .delete_secret(API_KEY_SECRET)
            .map_err(|err| err.to_string())
    }
}

#[derive(Default)]
pub struct MemoryApiKeyVault(Mutex<Option<String>>);

impl ApiKeyVault for MemoryApiKeyVault {
    fn load(&self) -> Result<Option<String>, String> {
        Ok(self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone())
    }

    fn save(&self, key: &str) -> Result<(), String> {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(key.to_owned());
        Ok(())
    }

    fn clear(&self) -> Result<(), String> {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = None;
        Ok(())
    }
}
