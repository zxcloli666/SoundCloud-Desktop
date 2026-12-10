use crate::common;

use std::fs;
use std::time::Duration;

use sc_chat::crypto::DeviceKeys;
use sc_chat::store::Store;
use scd_keychain::{ChatError, KeyName, KeyStorage, KeyStore, Keychain, Vault, should_fall_back};

use common::{Broken, Refusing, SharedVault, Sticky, config_with, database_path};

#[test]
fn load_save_delete_per_key_name() {
    let dir = tempfile::tempdir().unwrap();
    let vault = SharedVault::default();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(vault.clone())));
    for (idx, name) in KeyName::ALL.into_iter().enumerate() {
        let value = [idx as u8 + 1; 16];
        assert!(keychain.load(name).unwrap().is_none());
        keychain.save(name, &value).unwrap();
        assert_eq!(keychain.load(name).unwrap().unwrap().as_slice(), &value);
    }
    for name in KeyName::ALL {
        keychain.delete(name).unwrap();
        assert!(keychain.load(name).unwrap().is_none());
        keychain.delete(name).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn file_vault_keeps_secrets_private() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(Broken)));
    keychain.save(KeyName::DeviceBox, &[9; 32]).unwrap();
    let keys = dir.path().join("keys");
    let dir_mode = fs::metadata(&keys).unwrap().permissions().mode() & 0o777;
    let file_mode = fs::metadata(keys.join("device-box"))
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(dir_mode, 0o700);
    assert_eq!(file_mode, 0o600);
    let temp_left = fs::read_dir(&keys)
        .unwrap()
        .filter_map(|e| e.ok())
        .any(|e| e.file_name().to_string_lossy().ends_with(".new"));
    assert!(!temp_left);
}

#[test]
fn keychain_with_key_dir_stays_on_file() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("keys")).unwrap();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(SharedVault::default())));
    assert_eq!(keychain.storage(), KeyStorage::File);
    keychain.save(KeyName::DeviceId, b"device").unwrap();
    let reopened = Keychain::new(config_with(dir.path(), Box::new(SharedVault::default())));
    assert_eq!(reopened.storage(), KeyStorage::File);
    assert_eq!(
        reopened
            .load(KeyName::DeviceId)
            .unwrap()
            .unwrap()
            .as_slice(),
        b"device"
    );
}

#[test]
fn wiping_file_keychain_removes_chat_keys_and_preserves_app_secrets() {
    let dir = tempfile::tempdir().unwrap();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(SharedVault::default())));
    keychain.fall_back().unwrap();
    for name in KeyName::ALL {
        keychain.save(name, &[7; 32]).unwrap();
    }
    keychain
        .set_secret("wallhaven-api-key", b"wh-secret")
        .unwrap();
    keychain.wipe().unwrap();
    assert_eq!(keychain.storage(), KeyStorage::File);
    for name in KeyName::ALL {
        assert!(keychain.load(name).unwrap().is_none());
    }
    assert_eq!(
        keychain
            .get_secret("wallhaven-api-key")
            .unwrap()
            .unwrap()
            .as_slice(),
        b"wh-secret"
    );
}

#[test]
fn broken_os_keychain_without_local_state_falls_back_to_file() {
    let dir = tempfile::tempdir().unwrap();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(Broken)));
    assert_eq!(keychain.storage(), KeyStorage::Os);
    assert!(keychain.load(KeyName::DeviceId).unwrap().is_none());
    assert_eq!(keychain.storage(), KeyStorage::File);
    keychain.save(KeyName::DeviceId, b"device").unwrap();
    assert_eq!(
        keychain
            .load(KeyName::DeviceId)
            .unwrap()
            .unwrap()
            .as_slice(),
        b"device"
    );
}

#[test]
fn broken_os_keychain_with_local_database_keeps_failing() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(database_path(dir.path()), b"").unwrap();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(Broken)));
    assert_eq!(
        keychain.load(KeyName::Database).err(),
        Some(ChatError::Keychain)
    );
    assert_eq!(keychain.storage(), KeyStorage::Os);
    assert!(!dir.path().join("keys").exists());
}

#[test]
fn only_fresh_install_may_fall_back() {
    assert!(should_fall_back(KeyStorage::Os, false));
    assert!(!should_fall_back(KeyStorage::Os, true));
    assert!(!should_fall_back(KeyStorage::File, false));
}

#[test]
fn existing_chat_survives_temporary_keychain_failures() {
    let dir = tempfile::tempdir().unwrap();
    let vault = SharedVault::default();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(vault.clone())));
    let (device, _) = DeviceKeys::load_or_create(&keychain).unwrap();
    let store = Store::open_keyed(&database_path(dir.path()), &keychain).unwrap();
    store.set_me("100").unwrap();
    drop(store);

    vault.fail_with(Some(ChatError::Keychain));
    for _ in 0..8 {
        assert_eq!(
            DeviceKeys::load_or_create(&keychain).err(),
            Some(ChatError::Keychain)
        );
        assert!(!keychain.may_fall_back());
    }
    assert_eq!(keychain.storage(), KeyStorage::Os);
    assert!(!dir.path().join("keys").exists());
    assert!(database_path(dir.path()).exists());
    assert!(vault.holds(KeyName::Database.as_str()));

    vault.fail_with(None);
    let (again, _) = DeviceKeys::load_or_create(&keychain).unwrap();
    assert_eq!(again, device);
    let store = Store::open_keyed(&database_path(dir.path()), &keychain).unwrap();
    assert_eq!(store.me().unwrap().as_deref(), Some("100"));
}

#[test]
fn os_keys_without_database_write_made_marker_and_block_fallback() {
    let dir = tempfile::tempdir().unwrap();
    let missing_subdir = dir.path().join("nested");
    let vault = SharedVault::default();
    let keychain = Keychain::new(config_with(&missing_subdir, Box::new(vault.clone())));
    let (device, _) = DeviceKeys::load_or_create(&keychain).unwrap();
    assert!(!database_path(&missing_subdir).exists());
    assert!(missing_subdir.join("keys-made").exists());

    vault.fail_with(Some(ChatError::Keychain));
    let restarted = Keychain::new(config_with(&missing_subdir, Box::new(vault.clone())));
    assert!(!restarted.may_fall_back());
    assert_eq!(
        DeviceKeys::load_or_create(&restarted).err(),
        Some(ChatError::Keychain)
    );
    assert_eq!(restarted.storage(), KeyStorage::Os);
    assert!(!missing_subdir.join("keys").exists());

    vault.fail_with(None);
    let (again, _) = DeviceKeys::load_or_create(&restarted).unwrap();
    assert_eq!(again, device);
    restarted.wipe().unwrap();
    assert!(restarted.may_fall_back());
}

#[test]
fn keys_found_in_os_vault_are_noted_with_made_marker() {
    let dir = tempfile::tempdir().unwrap();
    let vault = SharedVault::default();
    vault.save(KeyName::DeviceId.as_str(), b"device").unwrap();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(vault)));
    assert!(keychain.may_fall_back());
    assert!(keychain.load(KeyName::DeviceId).unwrap().is_some());
    assert!(!keychain.may_fall_back());
}

#[test]
fn stale_marker_keeps_fresh_install_off_file() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("keys-stale"), []).unwrap();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(Broken)));
    assert!(!keychain.may_fall_back());
    assert_eq!(
        keychain.load(KeyName::DeviceId).err(),
        Some(ChatError::Keychain)
    );
    assert_eq!(keychain.storage(), KeyStorage::Os);
    assert!(!dir.path().join("keys").exists());
}

#[test]
fn refused_keychain_latches_and_does_not_loop() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(database_path(dir.path()), b"").unwrap();
    let vault = Refusing::default();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(vault.clone())));
    assert_eq!(
        keychain.load(KeyName::Database).err(),
        Some(ChatError::KeychainDenied)
    );
    assert!(keychain.denied());
    for name in KeyName::ALL {
        assert_eq!(keychain.load(name).err(), Some(ChatError::KeychainDenied));
        assert_eq!(
            keychain.save(name, b"x").err(),
            Some(ChatError::KeychainDenied)
        );
    }
    assert_eq!(
        keychain.get_secret("wallhaven-api-key").err(),
        Some(ChatError::KeychainDenied)
    );
    assert_eq!(keychain.wipe().err(), Some(ChatError::KeychainDenied));
    assert_eq!(vault.asked(), 1);
}

#[test]
fn refusal_on_fresh_install_does_not_fall_back_to_file() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Refusing::default();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(vault.clone())));
    assert_eq!(
        keychain.load(KeyName::DeviceId).err(),
        Some(ChatError::KeychainDenied)
    );
    assert_eq!(keychain.storage(), KeyStorage::Os);
    assert!(!dir.path().join("keys").exists());
    assert_eq!(vault.asked(), 1);
}

#[test]
fn retry_asks_keychain_once_more_and_relatches_on_second_refusal() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(database_path(dir.path()), b"").unwrap();
    let vault = Refusing {
        allow_after: Some(1),
        ..Refusing::default()
    };
    let keychain = Keychain::new(config_with(dir.path(), Box::new(vault.clone())));
    assert_eq!(
        keychain.load(KeyName::Database).err(),
        Some(ChatError::KeychainDenied)
    );
    assert_eq!(
        keychain.load(KeyName::Database).err(),
        Some(ChatError::KeychainDenied)
    );
    assert_eq!(vault.asked(), 1);
    keychain.allow();
    assert!(!keychain.denied());
    assert!(keychain.load(KeyName::Database).unwrap().is_none());
    assert_eq!(vault.asked(), 2);

    let always_refusing = Refusing::default();
    let latched = Keychain::new(config_with(dir.path(), Box::new(always_refusing.clone())));
    let _ = latched.load(KeyName::Database);
    latched.allow();
    assert_eq!(
        latched.load(KeyName::Database).err(),
        Some(ChatError::KeychainDenied)
    );
    assert_eq!(
        latched.load(KeyName::DeviceAuth).err(),
        Some(ChatError::KeychainDenied)
    );
    assert_eq!(always_refusing.asked(), 2);
}

#[tokio::test]
async fn refusal_notifies_once_until_allowed() {
    let dir = tempfile::tempdir().unwrap();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(Refusing::default())));
    assert_eq!(
        keychain.load(KeyName::Database).err(),
        Some(ChatError::KeychainDenied)
    );
    assert_eq!(
        keychain.load(KeyName::DeviceId).err(),
        Some(ChatError::KeychainDenied)
    );
    let first = tokio::time::timeout(Duration::from_millis(200), keychain.refusals().notified());
    assert!(first.await.is_ok());
    let second = tokio::time::timeout(Duration::from_millis(50), keychain.refusals().notified());
    assert!(second.await.is_err());
}

#[test]
fn keys_left_by_refused_wipe_are_swept_after_retry() {
    let dir = tempfile::tempdir().unwrap();
    let stale = dir.path().join("keys-stale");
    let vault = Refusing {
        allow_after: Some(1),
        ..Refusing::default()
    };
    let keychain = Keychain::new(config_with(dir.path(), Box::new(vault.clone())));
    keychain.sweep().unwrap();
    assert_eq!(vault.asked(), 0);
    assert_eq!(keychain.wipe().err(), Some(ChatError::KeychainDenied));
    assert!(stale.exists());
    assert_eq!(keychain.sweep().err(), Some(ChatError::KeychainDenied));
    assert_eq!(vault.asked(), 1);
    keychain.allow();
    keychain.sweep().unwrap();
    let every_key = 1 + 2 * KeyName::ALL.len() as u32;
    assert_eq!(vault.asked(), every_key);
    assert!(!stale.exists());
    keychain.sweep().unwrap();
    assert_eq!(vault.asked(), every_key);
}

#[test]
fn sticky_wipe_marks_stale_and_fails_sweep() {
    let dir = tempfile::tempdir().unwrap();
    let vault = SharedVault::default();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(Sticky(vault.clone()))));
    DeviceKeys::load_or_create(&keychain).unwrap();
    assert_eq!(keychain.wipe().err(), Some(ChatError::Keychain));
    assert!(vault.holds(KeyName::DeviceId.as_str()));
    assert!(dir.path().join("keys-stale").exists());
    assert_eq!(keychain.sweep().err(), Some(ChatError::Keychain));
}

#[test]
fn refusal_is_cleared_after_file_fallback() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(database_path(dir.path()), b"").unwrap();
    let vault = Refusing::default();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(vault.clone())));
    assert_eq!(
        keychain.load(KeyName::Database).err(),
        Some(ChatError::KeychainDenied)
    );
    assert!(keychain.denied());
    keychain.fall_back().unwrap();
    assert!(!keychain.denied());
    keychain.save(KeyName::DeviceId, b"device").unwrap();
    assert_eq!(vault.asked(), 1);
}

#[test]
fn generic_secret_api_round_trips_validates_names_and_falls_back() {
    let dir = tempfile::tempdir().unwrap();
    let vault = SharedVault::default();
    let keychain = Keychain::new(config_with(dir.path(), Box::new(vault.clone())));

    assert!(keychain.get_secret("wallhaven-api-key").unwrap().is_none());
    keychain.set_secret("wallhaven-api-key", b"alpha").unwrap();
    assert_eq!(
        keychain
            .get_secret("wallhaven-api-key")
            .unwrap()
            .unwrap()
            .as_slice(),
        b"alpha"
    );
    assert!(vault.holds("wallhaven-api-key"));
    assert!(!dir.path().join("keys-made").exists());

    keychain.set_secret("wallhaven-api-key", b"beta").unwrap();
    assert_eq!(
        keychain
            .get_secret("wallhaven-api-key")
            .unwrap()
            .unwrap()
            .as_slice(),
        b"beta"
    );

    keychain.delete_secret("wallhaven-api-key").unwrap();
    assert!(keychain.get_secret("wallhaven-api-key").unwrap().is_none());

    for bad in [
        "",
        "../escape",
        "a/b",
        "bad name",
        "dot.name",
        "db",
        "device-id",
        "device-auth",
        "device-box",
    ] {
        assert_eq!(keychain.get_secret(bad).err(), Some(ChatError::Invalid));
        assert_eq!(
            keychain.set_secret(bad, b"x").err(),
            Some(ChatError::Invalid)
        );
        assert_eq!(keychain.delete_secret(bad).err(), Some(ChatError::Invalid));
    }

    let broken_dir = tempfile::tempdir().unwrap();
    let broken = Keychain::new(config_with(broken_dir.path(), Box::new(Broken)));
    broken.set_secret("wallhaven-api-key", b"fallback").unwrap();
    assert_eq!(broken.storage(), KeyStorage::File);
    assert_eq!(
        broken
            .get_secret("wallhaven-api-key")
            .unwrap()
            .unwrap()
            .as_slice(),
        b"fallback"
    );
}
