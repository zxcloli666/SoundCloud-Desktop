#![cfg(target_os = "windows")]

use std::ptr;

use scd_keychain::{KEYCHAIN_SUFFIX, KeyName, KeyStorage, KeyStore, Keychain, KeychainConfig};
use windows_sys::Win32::Foundation::{ERROR_NOT_FOUND, GetLastError};
use windows_sys::Win32::Security::Credentials::{
    CRED_PERSIST_ENTERPRISE, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW,
    CredDeleteW, CredFree, CredReadW, CredWriteW,
};

#[test]
#[ignore = "real OS session, CI step Real OS session"]
fn windows_credential_manager_saves_reads_and_deletes_under_key_dot_service() {
    let dir = tempfile::tempdir().unwrap();
    let id = unique_id("roundtrip");
    let service = format!("{id}{KEYCHAIN_SUFFIX}");
    let secret_target = format!("wallhaven_probe.{service}");
    let key_target = format!("{}.{service}", KeyName::DeviceBox.as_str());
    let _cleanup = CredCleanup::new(vec![secret_target.clone(), key_target.clone()]);

    let keychain = Keychain::new(KeychainConfig::system(
        &id,
        dir.path(),
        dir.path().join("chat.db"),
    ));
    let payload = b"win-cred-secret-v1";
    keychain.set_secret("wallhaven_probe", payload).unwrap();
    assert_eq!(keychain.storage(), KeyStorage::Os);

    let (raw, persist) = read_cred(&secret_target).expect("credential must exist in wincred");
    assert_eq!(raw, payload);
    assert_eq!(persist, CRED_PERSIST_LOCAL_MACHINE);
    assert_eq!(
        keychain
            .get_secret("wallhaven_probe")
            .unwrap()
            .as_deref()
            .map(Vec::as_slice),
        Some(payload.as_slice())
    );

    keychain.delete_secret("wallhaven_probe").unwrap();
    assert!(read_cred(&secret_target).is_none());
    assert!(keychain.get_secret("wallhaven_probe").unwrap().is_none());

    let db_key = [0x5Au8; 32];
    keychain.save(KeyName::DeviceBox, &db_key).unwrap();
    assert_eq!(keychain.storage(), KeyStorage::Os);
    let (raw_key, key_persist) = read_cred(&key_target).expect("chat db key must exist");
    assert_eq!(raw_key, db_key);
    assert_eq!(key_persist, CRED_PERSIST_LOCAL_MACHINE);
    assert_eq!(
        keychain
            .load(KeyName::DeviceBox)
            .unwrap()
            .as_deref()
            .map(Vec::as_slice),
        Some(db_key.as_slice())
    );

    keychain.delete(KeyName::DeviceBox).unwrap();
    assert!(read_cred(&key_target).is_none());
}

#[test]
#[ignore = "real OS session, CI step Real OS session"]
fn windows_enterprise_credential_migrates_to_local_machine_on_load() {
    let dir = tempfile::tempdir().unwrap();
    let id = unique_id("migrate");
    let service = format!("{id}{KEYCHAIN_SUFFIX}");
    let target = format!("legacy_secret.{service}");
    let _cleanup = CredCleanup::new(vec![target.clone()]);

    let payload = b"roaming-enterprise-payload";
    write_cred(&target, "legacy_secret", payload, CRED_PERSIST_ENTERPRISE);
    let (_, before_persist) = read_cred(&target).expect("seeded enterprise cred must exist");
    assert_eq!(before_persist, CRED_PERSIST_ENTERPRISE);

    let keychain = Keychain::new(KeychainConfig::system(
        &id,
        dir.path(),
        dir.path().join("chat.db"),
    ));
    let loaded = keychain.get_secret("legacy_secret").unwrap();
    assert_eq!(
        loaded.as_deref().map(Vec::as_slice),
        Some(payload.as_slice())
    );
    assert_eq!(keychain.storage(), KeyStorage::Os);

    let (after_bytes, after_persist) =
        read_cred(&target).expect("migrated credential must remain under target");
    assert_eq!(after_bytes, payload);
    assert_eq!(after_persist, CRED_PERSIST_LOCAL_MACHINE);
    assert!(read_cred(&format!("{target}.moving")).is_none());
}

fn unique_id(label: &str) -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!(
        "com.soundcloud.desktop.test.{label}.{}.{nanos}",
        std::process::id()
    )
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn read_cred(target: &str) -> Option<(Vec<u8>, u32)> {
    let name = wide(target);
    let mut found: *mut CREDENTIALW = ptr::null_mut();
    if unsafe { CredReadW(name.as_ptr(), CRED_TYPE_GENERIC, 0, &mut found) } == 0 {
        let code = unsafe { GetLastError() };
        assert_eq!(code, ERROR_NOT_FOUND, "CredReadW failed with {code}");
        return None;
    }
    let out = unsafe {
        let cred = &*found;
        let bytes = if cred.CredentialBlob.is_null() || cred.CredentialBlobSize == 0 {
            Vec::new()
        } else {
            std::slice::from_raw_parts(cred.CredentialBlob, cred.CredentialBlobSize as usize)
                .to_vec()
        };
        (bytes, cred.Persist)
    };
    unsafe { CredFree(found as *const core::ffi::c_void) };
    Some(out)
}

fn write_cred(target: &str, user: &str, secret: &[u8], persist: u32) {
    let mut name = wide(target);
    let mut account = wide(user);
    let mut blob = secret.to_vec();
    let cred = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: name.as_mut_ptr(),
        UserName: account.as_mut_ptr(),
        CredentialBlobSize: blob.len() as u32,
        CredentialBlob: blob.as_mut_ptr(),
        Persist: persist,
        ..Default::default()
    };
    let ok = unsafe { CredWriteW(&cred, 0) };
    assert_ne!(ok, 0, "CredWriteW failed with {}", unsafe {
        GetLastError()
    });
}

fn delete_cred(target: &str) {
    let name = wide(target);
    unsafe {
        let _ = CredDeleteW(name.as_ptr(), CRED_TYPE_GENERIC, 0);
    }
}

struct CredCleanup {
    targets: Vec<String>,
}

impl CredCleanup {
    fn new(targets: Vec<String>) -> Self {
        Self { targets }
    }
}

impl Drop for CredCleanup {
    fn drop(&mut self) {
        for target in &self.targets {
            delete_cred(&format!("{target}.moving"));
            delete_cred(target);
        }
    }
}
