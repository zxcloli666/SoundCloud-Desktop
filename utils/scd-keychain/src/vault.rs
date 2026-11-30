use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use sc_chat::{ChatError, ChatResult, KeyName, Zeroizing};

const MAX_NAME_LEN: usize = 64;

pub trait Vault: Send + Sync {
    fn load(&self, name: &str) -> ChatResult<Option<Zeroizing<Vec<u8>>>>;

    fn save(&self, name: &str, secret: &[u8]) -> ChatResult<()>;

    fn delete(&self, name: &str) -> ChatResult<()>;
}

#[derive(Default)]
pub struct MemoryVault {
    secrets: Mutex<HashMap<String, Zeroizing<Vec<u8>>>>,
}

impl MemoryVault {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Vault for MemoryVault {
    fn load(&self, name: &str) -> ChatResult<Option<Zeroizing<Vec<u8>>>> {
        let secrets = self.secrets.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(secrets
            .get(name)
            .map(|secret| Zeroizing::new(secret.to_vec())))
    }

    fn save(&self, name: &str, secret: &[u8]) -> ChatResult<()> {
        let mut secrets = self.secrets.lock().unwrap_or_else(PoisonError::into_inner);
        secrets.insert(name.to_owned(), Zeroizing::new(secret.to_vec()));
        Ok(())
    }

    fn delete(&self, name: &str) -> ChatResult<()> {
        let mut secrets = self.secrets.lock().unwrap_or_else(PoisonError::into_inner);
        secrets.remove(name);
        Ok(())
    }
}

pub fn validate_secret_name(name: &str) -> ChatResult<()> {
    if name.is_empty() || name.len() > MAX_NAME_LEN {
        return Err(ChatError::Invalid);
    }
    if !name
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    {
        return Err(ChatError::Invalid);
    }
    if KeyName::ALL.iter().any(|key| key.as_str() == name) {
        return Err(ChatError::Invalid);
    }
    Ok(())
}
