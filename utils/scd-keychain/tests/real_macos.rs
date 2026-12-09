#![cfg(target_os = "macos")]

use std::path::{Path, PathBuf};
use std::process::Command;

use scd_keychain::{KEYCHAIN_SUFFIX, KeyName, KeyStorage, KeyStore, Keychain, KeychainConfig};
use tempfile::TempDir;

#[test]
#[ignore = "real OS session, CI step Real OS session"]
fn macos_temp_keychain_saves_loads_and_deletes_secrets_and_chat_keys() {
    let dir = tempfile::tempdir().unwrap();
    let temp_kc = TempKeychain::create();
    let id = unique_id();
    let service = format!("{id}{KEYCHAIN_SUFFIX}");

    let keychain = Keychain::new(KeychainConfig::system(
        &id,
        dir.path(),
        dir.path().join("chat.db"),
    ));
    let payload = b"macos-keychain-secret-v1";
    keychain.set_secret("probe_secret", payload).unwrap();
    assert_eq!(keychain.storage(), KeyStorage::Os);
    assert!(find_generic_password(
        &service,
        "probe_secret",
        temp_kc.path()
    ));
    assert_eq!(
        keychain
            .get_secret("probe_secret")
            .unwrap()
            .as_deref()
            .map(Vec::as_slice),
        Some(payload.as_slice())
    );

    keychain.delete_secret("probe_secret").unwrap();
    assert!(!find_generic_password(
        &service,
        "probe_secret",
        temp_kc.path()
    ));
    assert!(keychain.get_secret("probe_secret").unwrap().is_none());

    let db_key = [0x3Cu8; 32];
    keychain.save(KeyName::DeviceBox, &db_key).unwrap();
    assert_eq!(keychain.storage(), KeyStorage::Os);
    assert!(find_generic_password(
        &service,
        KeyName::DeviceBox.as_str(),
        temp_kc.path()
    ));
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
    assert!(!find_generic_password(
        &service,
        KeyName::DeviceBox.as_str(),
        temp_kc.path()
    ));
}

fn unique_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!(
        "com.soundcloud.desktop.test.mac.{}.{nanos}",
        std::process::id()
    )
}

fn find_generic_password(service: &str, account: &str, keychain: &Path) -> bool {
    Command::new("/usr/bin/security")
        .args(["find-generic-password", "-s", service, "-a", account])
        .arg(keychain)
        .output()
        .is_ok_and(|out| out.status.success())
}

fn run_security(args: &[&str]) -> String {
    let output = Command::new("/usr/bin/security")
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "security {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn parse_keychain_list(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .map(|line| line.trim().trim_matches('"').to_owned())
        .filter(|line| !line.is_empty())
        .collect()
}

struct TempKeychain {
    _dir: TempDir,
    path: PathBuf,
    prev_default: Option<String>,
    prev_list: Vec<String>,
}

impl TempKeychain {
    fn create() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("scd-test.keychain-db");
        let path_str = path.to_str().unwrap();

        let prev_default = Command::new("/usr/bin/security")
            .args(["default-keychain", "-d", "user"])
            .output()
            .ok()
            .filter(|out| out.status.success())
            .and_then(|out| {
                let s = String::from_utf8_lossy(&out.stdout)
                    .trim()
                    .trim_matches('"')
                    .to_owned();
                (!s.is_empty()).then_some(s)
            });
        let prev_list = Command::new("/usr/bin/security")
            .args(["list-keychains", "-d", "user"])
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|out| parse_keychain_list(&String::from_utf8_lossy(&out.stdout)))
            .unwrap_or_default();

        run_security(&["create-keychain", "-p", "", path_str]);
        run_security(&["set-keychain-settings", path_str]);
        run_security(&["unlock-keychain", "-p", "", path_str]);

        let mut list_args = vec!["list-keychains", "-d", "user", "-s", path_str];
        for existing in &prev_list {
            list_args.push(existing.as_str());
        }
        run_security(&list_args);
        run_security(&["default-keychain", "-d", "user", "-s", path_str]);

        Self {
            _dir: dir,
            path,
            prev_default,
            prev_list,
        }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempKeychain {
    fn drop(&mut self) {
        if !self.prev_list.is_empty() {
            let mut cmd = Command::new("/usr/bin/security");
            cmd.args(["list-keychains", "-d", "user", "-s"]);
            for existing in &self.prev_list {
                cmd.arg(existing);
            }
            let _ = cmd.output();
        }
        if let Some(prev) = &self.prev_default {
            let _ = Command::new("/usr/bin/security")
                .args(["default-keychain", "-d", "user", "-s", prev])
                .output();
        }
        let _ = Command::new("/usr/bin/security")
            .arg("delete-keychain")
            .arg(&self.path)
            .output();
    }
}
