use sc_chat::{ChatError, ChatResult, Zeroizing};

use crate::vault::Vault;

pub struct AndroidVault;

impl AndroidVault {
    pub fn new(_service: &str) -> Self {
        Self
    }
}

impl Vault for AndroidVault {
    fn load(&self, name: &str) -> ChatResult<Option<Zeroizing<Vec<u8>>>> {
        match scd_android_secret::load(name) {
            Ok(Some(bytes)) => Ok(Some(Zeroizing::new(bytes))),
            Ok(None) => Ok(None),
            Err(error) => {
                tracing::warn!(key = name, %error, "Android Keystore load failed");
                Err(ChatError::Keychain)
            }
        }
    }

    fn save(&self, name: &str, secret: &[u8]) -> ChatResult<()> {
        scd_android_secret::save(name, secret).map_err(|error| {
            tracing::warn!(key = name, %error, "Android Keystore save failed");
            ChatError::Keychain
        })
    }

    fn delete(&self, name: &str) -> ChatResult<()> {
        scd_android_secret::delete(name).map_err(|error| {
            tracing::warn!(key = name, %error, "Android Keystore delete failed");
            ChatError::Keychain
        })
    }
}
