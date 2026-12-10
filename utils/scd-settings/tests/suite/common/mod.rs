#![allow(dead_code)]

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use sc_store::Store;
use scd_keychain::{Keychain, KeychainConfig, KeychainHandle, Vault};
use scd_settings::{DesktopSettingsHandle, register};
use tempfile::TempDir;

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

pub fn keychain_in(dir: &Path) -> KeychainHandle {
    let chat_dir = dir.join("chat");
    KeychainHandle::in_memory(&chat_dir, chat_dir.join("chat.db"))
}

pub fn keychain_with(dir: &Path, vault: Box<dyn Vault>) -> KeychainHandle {
    let chat_dir = dir.join("chat");
    let config = KeychainConfig::with_vault(&chat_dir, chat_dir.join("chat.db"), vault);
    KeychainHandle::from_keychain(Arc::new(Keychain::new(config)))
}

pub fn app_in_with_keychain(dir: &Path, keychain: &KeychainHandle) -> (App, DesktopSettingsHandle) {
    let runtime = tokio::runtime::Handle::current();
    let store =
        Store::new(dir.join("state"), runtime.clone()).with_throttle(Duration::from_millis(20));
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
    let handle = register(&mut builder, &store, keychain).unwrap();
    (builder.build(), handle)
}

pub fn app_in(dir: &Path) -> (App, DesktopSettingsHandle) {
    let keychain = keychain_in(dir);
    app_in_with_keychain(dir, &keychain)
}

pub fn test_app() -> (TempDir, App, DesktopSettingsHandle) {
    let dir = tempfile::tempdir().unwrap();
    let (app, handle) = app_in(dir.path());
    (dir, app, handle)
}
