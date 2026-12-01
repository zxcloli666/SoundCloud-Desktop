use std::fs::File;
use std::io::Write;

use crate::signature::{usable_key, verify};
use crate::testing::TestKey;

const TRUSTED: &str =
    "timestamp:1764496800\tfile:soundcloud-desktop_9.2.0_x64-setup.exe\tversion:9.2.0";

fn artifact(bytes: &[u8]) -> (tempfile::NamedTempFile, File) {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(bytes).unwrap();
    let opened = file.reopen().unwrap();
    (file, opened)
}

#[test]
fn signed_artifact_passes() {
    let key = TestKey::new(7);
    let data = vec![42u8; 200_000];
    let (_file, mut opened) = artifact(&data);
    let signature = key.sign(&data, TRUSTED);
    assert_eq!(
        verify(&mut opened, &signature, &key.pubkey(), "9.2.0"),
        Ok(())
    );
    assert!(usable_key(&key.pubkey()));
}

#[test]
fn legacy_signature_passes() {
    let key = TestKey::new(7);
    let (_file, mut opened) = artifact(b"legacy");
    let signature = key.sign_legacy(b"legacy", TRUSTED);
    assert_eq!(
        verify(&mut opened, &signature, &key.pubkey(), "9.2.0"),
        Ok(())
    );
}

#[test]
fn tampered_artifact_fails() {
    let key = TestKey::new(7);
    let (_file, mut opened) = artifact(b"tampered payload");
    let signature = key.sign(b"original payload", TRUSTED);
    assert!(verify(&mut opened, &signature, &key.pubkey(), "9.2.0").is_err());
}

#[test]
fn wrong_key_fails() {
    let signer = TestKey::new(7);
    let other = TestKey::new(8);
    let (_file, mut opened) = artifact(b"payload");
    let signature = signer.sign(b"payload", TRUSTED);
    assert!(verify(&mut opened, &signature, &other.pubkey(), "9.2.0").is_err());
}

#[test]
fn missing_or_broken_signature_fails() {
    let key = TestKey::new(7);
    let (_file, mut opened) = artifact(b"payload");
    for signature in ["", "  ", "bm90IGEgc2lnbmF0dXJl", "%%%"] {
        assert!(
            verify(&mut opened, signature, &key.pubkey(), "9.2.0").is_err(),
            "{signature}"
        );
    }
    assert!(!usable_key(""));
    assert!(!usable_key("bm90IGEga2V5"));
}

#[test]
fn signed_version_must_match_the_announced_one() {
    let key = TestKey::new(7);
    let (_file, mut opened) = artifact(b"payload");
    let signature = key.sign(b"payload", "timestamp:1\tversion:9.2.0\tfile:x");
    assert_eq!(
        verify(&mut opened, &signature, &key.pubkey(), "v9.2.0"),
        Ok(())
    );
    assert!(verify(&mut opened, &signature, &key.pubkey(), "9.3.0").is_err());
}

#[test]
fn a_signature_without_a_version_fails() {
    let key = TestKey::new(7);
    let (_file, mut opened) = artifact(b"payload");
    let signature = key.sign(
        b"payload",
        "timestamp:1\tfile:soundcloud-desktop.app.tar.gz",
    );
    assert!(verify(&mut opened, &signature, &key.pubkey(), "9.2.0").is_err());
}
