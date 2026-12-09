#![cfg(target_os = "windows")]

use std::path::PathBuf;

use scd_instance::{InstanceConfig, register_scheme};
use windows_registry::CURRENT_USER;

const SCHEME_KEY: &str = r"Software\Classes\sc";

#[test]
#[ignore = "real OS session, CI step Real OS session"]
fn windows_scheme_registration_writes_hkcu_classes_keys_and_cleans_up() {
    let _cleanup = SchemeCleanup::capture();
    let exe = PathBuf::from(r"C:\Program Files\SoundCloud\soundcloud-desktop.exe");
    let mut config = InstanceConfig::system();
    config.exe = Some(exe.clone());

    register_scheme(&config).unwrap();

    let root = CURRENT_USER.open(SCHEME_KEY).unwrap();
    assert_eq!(root.get_string("").unwrap(), "URL:SoundCloud Desktop");
    assert_eq!(root.get_string("URL Protocol").unwrap(), "");

    let icon = CURRENT_USER
        .open(format!(r"{SCHEME_KEY}\DefaultIcon"))
        .unwrap();
    assert_eq!(
        icon.get_string("").unwrap(),
        format!("\"{}\",0", exe.display())
    );

    let cmd = CURRENT_USER
        .open(format!(r"{SCHEME_KEY}\shell\open\command"))
        .unwrap();
    assert_eq!(
        cmd.get_string("").unwrap(),
        format!("\"{}\" \"%1\"", exe.display())
    );
}

struct SchemeCleanup {
    had_existing: bool,
}

impl SchemeCleanup {
    fn capture() -> Self {
        let had_existing = CURRENT_USER.open(SCHEME_KEY).is_ok();
        let _ = CURRENT_USER.remove_tree(SCHEME_KEY);
        Self { had_existing }
    }
}

impl Drop for SchemeCleanup {
    fn drop(&mut self) {
        if !self.had_existing {
            let _ = CURRENT_USER.remove_tree(SCHEME_KEY);
        }
    }
}
