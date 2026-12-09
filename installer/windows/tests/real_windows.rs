#![cfg(windows)]

use scd_installer_windows::{
    APP_REG_KEY, BUNDLE_ID, MAIN_BINARY, PRODUCT_NAME, PROTOCOL_KEY, UNINST_KEY, sys,
};
use windows_registry::CURRENT_USER;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

#[test]
#[ignore = "real OS session, CI step Real OS session"]
fn windows_installer_writes_and_cleans_hkcu_protocol_autostart_and_uninstall_keys() {
    let _cleanup = InstallerRegCleanup::capture();
    let dir = tempfile::tempdir().unwrap();
    let install_dir = dir.path().join("soundcloud-desktop");
    let exe = install_dir.join(MAIN_BINARY);
    let other_exe = dir.path().join("other").join(MAIN_BINARY);

    sys::write_protocol_keys(&exe).unwrap();
    let proto_root = CURRENT_USER.open(PROTOCOL_KEY).unwrap();
    assert_eq!(proto_root.get_string("URL Protocol").unwrap(), "");
    assert_eq!(
        proto_root.get_string("").unwrap(),
        format!("URL:{BUNDLE_ID} protocol")
    );
    let proto_cmd = CURRENT_USER
        .open(format!(r"{PROTOCOL_KEY}\shell\open\command"))
        .unwrap();
    assert_eq!(
        proto_cmd.get_string("").unwrap(),
        format!("\"{}\" \"%1\"", exe.display())
    );

    sys::delete_protocol_if_matches(&other_exe).unwrap();
    assert!(CURRENT_USER.open(PROTOCOL_KEY).is_ok());

    sys::delete_protocol_if_matches(&exe).unwrap();
    assert!(CURRENT_USER.open(PROTOCOL_KEY).is_err());

    sys::set_autostart_enabled(&exe, true).unwrap();
    let run = CURRENT_USER.open(RUN_KEY).unwrap();
    assert_eq!(
        run.get_string(PRODUCT_NAME).unwrap(),
        format!("\"{}\" --autostart", exe.display())
    );
    sys::delete_autostart_entries();
    assert!(run.get_value(PRODUCT_NAME).is_err());

    sys::write_app_reg_key(&install_dir).unwrap();
    assert_eq!(sys::read_installed_dir(), Some(install_dir.clone()));

    sys::write_uninstall_key(&install_dir, "9.1.0", 2048).unwrap();
    assert_eq!(sys::read_old_main_binary().as_deref(), Some(MAIN_BINARY));
    let uninst = CURRENT_USER.open(UNINST_KEY).unwrap();
    assert_eq!(uninst.get_string("DisplayVersion").unwrap(), "9.1.0");

    sys::delete_uninstall_key();
    assert!(CURRENT_USER.open(UNINST_KEY).is_err());

    sys::delete_app_reg_keys();
    assert!(CURRENT_USER.open(APP_REG_KEY).is_err());
}

struct InstallerRegCleanup;

impl InstallerRegCleanup {
    fn capture() -> Self {
        clear_keys();
        Self
    }
}

impl Drop for InstallerRegCleanup {
    fn drop(&mut self) {
        clear_keys();
    }
}

fn clear_keys() {
    let _ = CURRENT_USER.remove_tree(PROTOCOL_KEY);
    sys::delete_autostart_entries();
    sys::delete_uninstall_key();
    sys::delete_app_reg_keys();
}
