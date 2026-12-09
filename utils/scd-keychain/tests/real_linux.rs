#![cfg(target_os = "linux")]

use scd_keychain::{KeyName, KeyStorage, KeyStore, Keychain, KeychainConfig};

#[test]
#[ignore = "real OS session, CI step Real OS session"]
fn linux_secret_service_saves_loads_and_deletes_secrets_and_chat_keys() {
    let dir = tempfile::tempdir().unwrap();
    let id = unique_id();
    let keychain = Keychain::new(KeychainConfig::system(
        &id,
        dir.path(),
        dir.path().join("chat.db"),
    ));
    let _cleanup = SecretCleanup {
        keychain: &keychain,
    };

    let payload = b"linux-secret-service-v1";
    keychain.set_secret("probe_secret", payload).unwrap();
    assert_eq!(keychain.storage(), KeyStorage::Os);
    assert_eq!(
        keychain
            .get_secret("probe_secret")
            .unwrap()
            .as_deref()
            .map(Vec::as_slice),
        Some(payload.as_slice())
    );

    keychain.delete_secret("probe_secret").unwrap();
    assert!(keychain.get_secret("probe_secret").unwrap().is_none());

    let db_key = [0xA5u8; 32];
    keychain.save(KeyName::DeviceBox, &db_key).unwrap();
    assert_eq!(keychain.storage(), KeyStorage::Os);
    assert_eq!(
        keychain
            .load(KeyName::DeviceBox)
            .unwrap()
            .as_deref()
            .map(Vec::as_slice),
        Some(db_key.as_slice())
    );

    keychain.delete(KeyName::DeviceBox).unwrap();
    assert!(keychain.load(KeyName::DeviceBox).unwrap().is_none());
}

fn unique_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!(
        "com.soundcloud.desktop.test.linux.{}.{nanos}",
        std::process::id()
    )
}

struct SecretCleanup<'a> {
    keychain: &'a Keychain,
}

impl Drop for SecretCleanup<'_> {
    fn drop(&mut self) {
        let _ = self.keychain.delete_secret("probe_secret");
        let _ = self.keychain.delete(KeyName::DeviceBox);
    }
}
