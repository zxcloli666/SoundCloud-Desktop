use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

use scd_updater::{Launch, Runner, SystemRunner};

const KEY_REMOVED: &str = "SCD_UPDATER_TEST_REMOVED_ENV";
const KEY_RESTORED: &str = "SCD_UPDATER_TEST_RESTORED_ENV";
const OUT_ENV: &str = "SCD_UPDATER_TEST_OUT_PATH";

#[test]
fn system_runner_relaunch_restores_and_removes_saved_env_in_child() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("child-env.json");
    let exe = std::env::current_exe().unwrap();

    let status = Command::new(&exe)
        .args([
            "--exact",
            "helper_relaunch_parent",
            "--ignored",
            "--nocapture",
        ])
        .env(OUT_ENV, &out)
        .env(KEY_REMOVED, "overridden")
        .env(KEY_RESTORED, "overridden")
        .status()
        .unwrap();
    assert!(status.success(), "parent helper failed: {status}");

    let deadline = Instant::now() + Duration::from_secs(10);
    let text = loop {
        if let Ok(raw) = fs::read_to_string(&out)
            && !raw.is_empty()
        {
            break raw;
        }
        assert!(Instant::now() < deadline, "child did not write env file");
        std::thread::sleep(Duration::from_millis(20));
    };

    let observed: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(observed["removed"], serde_json::Value::Null);
    assert_eq!(observed["restored"], serde_json::json!("original"));
}

#[test]
#[ignore]
fn helper_relaunch_parent() {
    let exe = std::env::current_exe().unwrap();
    let launch = Launch {
        program: exe,
        args: vec![
            "--exact".to_owned(),
            "helper_relaunch_child".to_owned(),
            "--ignored".to_owned(),
            "--nocapture".to_owned(),
        ],
        env: vec![
            (KEY_REMOVED.to_owned(), None),
            (KEY_RESTORED.to_owned(), Some(OsString::from("original"))),
        ],
    };
    SystemRunner.relaunch(&launch).unwrap();
}

#[test]
#[ignore]
fn helper_relaunch_child() {
    let out = PathBuf::from(std::env::var_os(OUT_ENV).unwrap());
    let tmp = out.with_extension("tmp");
    let payload = serde_json::json!({
        "removed": std::env::var(KEY_REMOVED).ok(),
        "restored": std::env::var(KEY_RESTORED).ok(),
    });
    fs::write(&tmp, payload.to_string()).unwrap();
    fs::rename(&tmp, &out).unwrap();
}
