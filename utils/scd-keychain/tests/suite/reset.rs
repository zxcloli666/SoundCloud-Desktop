use crate::common;

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sc_chat::DeviceId;
use sc_chat::crypto::DeviceKeys;
use sc_chat::store::Store;
use scd_keychain::{
    ChatError, KeyName, KeyStorage, KeyStore, Keychain, RESET_RECENT_MS, ResetPlan,
};

use common::{Broken, Garbling, Refusing, SharedVault, Sticky, config_with, database_path};

fn chat_on_disk(dir: &Path, vault: &SharedVault) -> DeviceId {
    let keychain = Keychain::new(config_with(dir, Box::new(vault.clone())));
    let (device, _) = DeviceKeys::load_or_create(&keychain).unwrap();
    let store = Store::open_keyed(&database_path(dir), &keychain).unwrap();
    store.set_me("100").unwrap();
    drop(store);
    fs::write(dir.join("chat.db.orphan-1"), b"older").unwrap();
    fs::create_dir_all(dir.join("media")).unwrap();
    fs::write(dir.join("media").join("a.thumb"), b"photo").unwrap();
    fs::create_dir_all(dir.join("uploads")).unwrap();
    fs::write(dir.join("uploads").join("b.img"), b"photo").unwrap();
    fs::create_dir_all(dir.join("deletes")).unwrap();
    fs::write(dir.join("deletes").join("313030.json"), b"[]").unwrap();
    fs::write(dir.join("notify.json"), b"{}").unwrap();
    device
}

fn assert_cleared(dir: &Path) {
    let left: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("chat.db") || name == "media" || name == "uploads")
        .collect();
    assert!(left.is_empty(), "{left:?}");
    assert!(dir.join("deletes").join("313030.json").exists());
    assert!(dir.join("notify.json").exists());
}

fn assert_reset(dir: &Path, keychain: &Keychain, storage: KeyStorage) {
    assert_eq!(keychain.storage(), storage);
    assert!(!keychain.denied());
    assert!(dir.join("keys-reset").exists());
    for marker in ["keys-resetting", "keys-stale", "keys-made"] {
        assert!(!dir.join(marker).exists(), "{marker}");
    }
    assert_eq!(dir.join("keys").is_dir(), storage == KeyStorage::File);
    if storage == KeyStorage::File {
        assert_eq!(fs::read_dir(dir.join("keys")).unwrap().count(), 0);
    }
}

fn parked(dir: &Path, vault: &Refusing) -> Keychain {
    let keychain = Keychain::new(config_with(dir, Box::new(vault.clone())));
    assert_eq!(
        keychain.load(KeyName::Database).err(),
        Some(ChatError::KeychainDenied)
    );
    assert!(keychain.denied());
    keychain
}

#[test]
fn file_reset_never_asks_os_and_moves_to_file() {
    let dir = tempfile::tempdir().unwrap();
    let old = chat_on_disk(dir.path(), &SharedVault::default());
    let locked = Refusing::default();
    let keychain = parked(dir.path(), &locked);

    keychain.reset(ResetPlan::File).unwrap();
    assert_eq!(locked.asked(), 1);
    assert_cleared(dir.path());
    assert_reset(dir.path(), &keychain, KeyStorage::File);

    let (fresh, _) = DeviceKeys::load_or_create(&keychain).unwrap();
    assert_ne!(fresh, old);
    Store::open_keyed(&database_path(dir.path()), &keychain).unwrap();
    assert_eq!(fs::read_dir(dir.path().join("keys")).unwrap().count(), 4);
    assert_eq!(locked.asked(), 1);
}

#[test]
fn reset_keychain_stays_on_file_after_restart() {
    let dir = tempfile::tempdir().unwrap();
    chat_on_disk(dir.path(), &SharedVault::default());
    let locked = Refusing::default();
    let keychain = parked(dir.path(), &locked);
    keychain.reset(ResetPlan::File).unwrap();
    let (fresh, _) = DeviceKeys::load_or_create(&keychain).unwrap();
    drop(keychain);

    let restarted = Keychain::new(config_with(dir.path(), Box::new(locked.clone())));
    assert_eq!(restarted.storage(), KeyStorage::File);
    restarted.sweep().unwrap();
    let (again, _) = DeviceKeys::load_or_create(&restarted).unwrap();
    assert_eq!(again, fresh);
    assert_eq!(locked.asked(), 1);
}

#[test]
fn local_clear_failure_commits_nothing() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(database_path(dir.path())).unwrap();
    fs::write(database_path(dir.path()).join("held"), b"").unwrap();
    let locked = Refusing::default();
    let keychain = parked(dir.path(), &locked);

    assert_eq!(
        keychain.reset(ResetPlan::File).err(),
        Some(ChatError::Store)
    );
    assert_eq!(keychain.storage(), KeyStorage::Os);
    assert!(keychain.denied());
    for left in ["keys", "keys-resetting", "keys-reset"] {
        assert!(!dir.path().join(left).exists(), "{left}");
    }
    keychain.sweep().unwrap();
    assert_eq!(locked.asked(), 1);
}

#[test]
fn interrupted_reset_finishes_on_sweep() {
    let dir = tempfile::tempdir().unwrap();
    chat_on_disk(dir.path(), &SharedVault::default());
    fs::write(dir.path().join("keys-resetting"), "file").unwrap();
    fs::write(dir.path().join("keys-made"), []).unwrap();
    let locked = Refusing::default();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(locked.clone())));

    keychain.sweep().unwrap();
    assert_eq!(locked.asked(), 0);
    assert_cleared(dir.path());
    assert_reset(dir.path(), &keychain, KeyStorage::File);
}

#[test]
fn interrupted_reset_after_file_dir_creation_finishes_on_file() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("keys")).unwrap();
    fs::write(dir.path().join("keys-resetting"), "probe").unwrap();
    fs::write(dir.path().join("keys-stale"), []).unwrap();
    let locked = Refusing::default();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(locked.clone())));
    assert_eq!(keychain.storage(), KeyStorage::File);

    keychain.sweep().unwrap();
    assert_eq!(locked.asked(), 0);
    assert_reset(dir.path(), &keychain, KeyStorage::File);
}

#[test]
fn stale_marker_never_deletes_new_file_keys() {
    let dir = tempfile::tempdir().unwrap();
    let locked = Refusing::default();
    let keychain = parked(dir.path(), &locked);
    assert_eq!(keychain.wipe().err(), Some(ChatError::KeychainDenied));
    assert!(dir.path().join("keys-stale").exists());

    keychain.reset(ResetPlan::File).unwrap();
    let (fresh, _) = DeviceKeys::load_or_create(&keychain).unwrap();
    keychain.sweep().unwrap();
    let restarted = Keychain::new(config_with(dir.path(), Box::new(locked.clone())));
    restarted.sweep().unwrap();
    let (again, _) = DeviceKeys::load_or_create(&restarted).unwrap();
    assert_eq!(again, fresh);
    assert_eq!(locked.asked(), 1);
}

#[test]
fn in_place_reset_empties_os_chat_keys_and_keeps_app_secrets() {
    let dir = tempfile::tempdir().unwrap();
    let vault = SharedVault::default();
    let old = chat_on_disk(dir.path(), &vault);
    let keychain = Keychain::new(config_with(dir.path(), Box::new(vault.clone())));
    DeviceKeys::load_or_create(&keychain).unwrap();
    keychain
        .set_secret("wallhaven-api-key", b"keep-me")
        .unwrap();
    assert!(dir.path().join("keys-made").exists());

    keychain.reset(ResetPlan::InPlace).unwrap();
    assert_cleared(dir.path());
    assert_reset(dir.path(), &keychain, KeyStorage::Os);
    for name in KeyName::ALL {
        assert!(!vault.holds(name.as_str()), "{name:?}");
    }
    assert!(vault.holds("wallhaven-api-key"));
    assert_eq!(
        keychain
            .get_secret("wallhaven-api-key")
            .unwrap()
            .unwrap()
            .as_slice(),
        b"keep-me"
    );
    assert!(keychain.may_fall_back());
    let (fresh, _) = DeviceKeys::load_or_create(&keychain).unwrap();
    assert_ne!(fresh, old);
    assert!(vault.holds(KeyName::DeviceId.as_str()));
}

#[test]
fn sticky_os_key_sends_in_place_reset_to_file() {
    let dir = tempfile::tempdir().unwrap();
    let vault = SharedVault::default();
    chat_on_disk(dir.path(), &vault);
    let keychain = Keychain::new(config_with(dir.path(), Box::new(Sticky(vault.clone()))));

    keychain.reset(ResetPlan::InPlace).unwrap();
    assert_cleared(dir.path());
    assert_reset(dir.path(), &keychain, KeyStorage::File);
    assert!(vault.holds(KeyName::DeviceId.as_str()));
    let (fresh, _) = DeviceKeys::load_or_create(&keychain).unwrap();
    let restarted = Keychain::new(config_with(dir.path(), Box::new(Sticky(vault))));
    let (again, _) = DeviceKeys::load_or_create(&restarted).unwrap();
    assert_eq!(again, fresh);
}

#[tokio::test]
async fn refusal_during_in_place_reset_moves_to_file_without_parking() {
    let dir = tempfile::tempdir().unwrap();
    chat_on_disk(dir.path(), &SharedVault::default());
    let locked = Refusing::default();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(locked.clone())));

    keychain.reset(ResetPlan::InPlace).unwrap();
    assert_eq!(locked.asked(), 1);
    assert_cleared(dir.path());
    assert_reset(dir.path(), &keychain, KeyStorage::File);
    let parked = tokio::time::timeout(Duration::from_millis(50), keychain.refusals().notified());
    assert!(parked.await.is_err());
}

#[test]
fn probe_keeps_healthy_store_and_moves_broken_or_garbled_to_file() {
    let healthy = tempfile::tempdir().unwrap();
    let vault = SharedVault::default();
    chat_on_disk(healthy.path(), &vault);
    let keychain = Keychain::new(config_with(healthy.path(), Box::new(vault.clone())));
    keychain.reset(ResetPlan::Probe).unwrap();
    assert_cleared(healthy.path());
    assert_reset(healthy.path(), &keychain, KeyStorage::Os);
    for name in KeyName::ALL {
        assert!(!vault.holds(name.as_str()), "{name:?}");
    }

    let garbled = tempfile::tempdir().unwrap();
    let vault = SharedVault::default();
    chat_on_disk(garbled.path(), &vault);
    let keychain = Keychain::new(config_with(
        garbled.path(),
        Box::new(Garbling(vault.clone())),
    ));
    keychain.reset(ResetPlan::Probe).unwrap();
    assert_reset(garbled.path(), &keychain, KeyStorage::File);
    assert!(!vault.holds(KeyName::Database.as_str()));

    let broken = tempfile::tempdir().unwrap();
    chat_on_disk(broken.path(), &SharedVault::default());
    let keychain = Keychain::new(config_with(broken.path(), Box::new(Broken)));
    keychain.reset(ResetPlan::Probe).unwrap();
    assert_cleared(broken.path());
    assert_reset(broken.path(), &keychain, KeyStorage::File);
}

#[test]
fn reset_is_remembered_for_a_week() {
    let dir = tempfile::tempdir().unwrap();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(SharedVault::default())));
    assert!(!keychain.reset_lately());
    keychain.reset(ResetPlan::InPlace).unwrap();
    assert!(keychain.reset_lately());
    assert_eq!(keychain.choose_reset_plan(true), ResetPlan::File);

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64;
    let old = now - RESET_RECENT_MS - 1;
    fs::write(dir.path().join("keys-reset"), old.to_string()).unwrap();
    assert!(!keychain.reset_lately());
    fs::write(dir.path().join("keys-reset"), "garbage").unwrap();
    assert!(!keychain.reset_lately());
}
