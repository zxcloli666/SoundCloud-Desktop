#![allow(dead_code)]

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use scd_keychain::{ChatError, ChatResult, KeychainConfig, KeychainHandle, Vault, Zeroizing};

#[derive(Clone, Default)]
pub struct SharedVault {
    keys: Arc<Mutex<HashMap<String, Vec<u8>>>>,
    failure: Arc<Mutex<Option<ChatError>>>,
}

impl SharedVault {
    pub fn fail_with(&self, failure: Option<ChatError>) {
        *self.failure.lock().unwrap() = failure;
    }

    pub fn holds(&self, name: &str) -> bool {
        self.keys.lock().unwrap().contains_key(name)
    }

    fn check(&self) -> ChatResult<()> {
        match self.failure.lock().unwrap().clone() {
            Some(failure) => Err(failure),
            None => Ok(()),
        }
    }
}

impl Vault for SharedVault {
    fn load(&self, name: &str) -> ChatResult<Option<Zeroizing<Vec<u8>>>> {
        self.check()?;
        Ok(self
            .keys
            .lock()
            .unwrap()
            .get(name)
            .cloned()
            .map(Zeroizing::new))
    }

    fn save(&self, name: &str, secret: &[u8]) -> ChatResult<()> {
        self.check()?;
        self.keys
            .lock()
            .unwrap()
            .insert(name.to_owned(), secret.to_vec());
        Ok(())
    }

    fn delete(&self, name: &str) -> ChatResult<()> {
        self.check()?;
        self.keys.lock().unwrap().remove(name);
        Ok(())
    }
}

pub struct Broken;

impl Vault for Broken {
    fn load(&self, _name: &str) -> ChatResult<Option<Zeroizing<Vec<u8>>>> {
        Err(ChatError::Keychain)
    }

    fn save(&self, _name: &str, _secret: &[u8]) -> ChatResult<()> {
        Err(ChatError::Keychain)
    }

    fn delete(&self, _name: &str) -> ChatResult<()> {
        Err(ChatError::Keychain)
    }
}

#[derive(Clone, Default)]
pub struct Refusing {
    pub asked: Arc<AtomicU32>,
    pub allow_after: Option<u32>,
}

impl Refusing {
    fn answer<T>(&self, granted: T) -> ChatResult<T> {
        let asked = self.asked.fetch_add(1, Ordering::SeqCst) + 1;
        match self.allow_after {
            Some(after) if asked > after => Ok(granted),
            _ => Err(ChatError::KeychainDenied),
        }
    }

    pub fn asked(&self) -> u32 {
        self.asked.load(Ordering::SeqCst)
    }
}

impl Vault for Refusing {
    fn load(&self, _name: &str) -> ChatResult<Option<Zeroizing<Vec<u8>>>> {
        self.answer(None)
    }

    fn save(&self, _name: &str, _secret: &[u8]) -> ChatResult<()> {
        self.answer(())
    }

    fn delete(&self, _name: &str) -> ChatResult<()> {
        self.answer(())
    }
}

#[derive(Clone, Default)]
pub struct Sticky(pub SharedVault);

impl Vault for Sticky {
    fn load(&self, name: &str) -> ChatResult<Option<Zeroizing<Vec<u8>>>> {
        self.0.load(name)
    }

    fn save(&self, name: &str, secret: &[u8]) -> ChatResult<()> {
        self.0.save(name, secret)
    }

    fn delete(&self, _name: &str) -> ChatResult<()> {
        Ok(())
    }
}

#[derive(Clone, Default)]
pub struct Garbling(pub SharedVault);

impl Vault for Garbling {
    fn load(&self, name: &str) -> ChatResult<Option<Zeroizing<Vec<u8>>>> {
        Ok(self.0.load(name)?.map(|mut secret| {
            secret.push(0);
            secret
        }))
    }

    fn save(&self, name: &str, secret: &[u8]) -> ChatResult<()> {
        self.0.save(name, secret)
    }

    fn delete(&self, name: &str) -> ChatResult<()> {
        self.0.delete(name)
    }
}

pub fn database_path(dir: &Path) -> PathBuf {
    dir.join("chat.db")
}

pub fn config_with(dir: &Path, vault: Box<dyn Vault>) -> KeychainConfig {
    KeychainConfig::with_vault(dir, database_path(dir), vault)
        .with_reset_dirs(vec![dir.join("media"), dir.join("uploads")])
}

struct NoopWindow;

impl Window for NoopWindow {
    fn minimize(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn toggle_maximize(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn close(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn start_drag(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn set_fullscreen(&self, _fullscreen: bool) -> Result<(), PortError> {
        Ok(())
    }

    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(false)
    }
}

struct NoopOpener;

impl Opener for NoopOpener {
    fn open_url(&self, _url: &str) -> Result<(), PortError> {
        Ok(())
    }

    fn reveal_path(&self, _path: &Path) -> Result<(), PortError> {
        Ok(())
    }
}

pub fn app_with(dir: &Path, vault: Box<dyn Vault>) -> (App, KeychainHandle) {
    let runtime = tokio::runtime::Handle::current();
    let config = Config {
        version: "0.1.0".into(),
        data_dir: dir.to_path_buf(),
        cache_dir: dir.join("cache"),
    };
    let ports = Ports {
        window: Arc::new(NoopWindow),
        opener: Arc::new(NoopOpener),
        picker: Arc::new(NoPicker),
    };
    let mut builder = App::builder(config, runtime, ports);
    let handle = scd_keychain::register(&mut builder, config_with(dir, vault));
    (builder.build(), handle)
}
