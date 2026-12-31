use std::fs;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("host manifest lives under the repository root")
        .to_path_buf()
}

fn read(relative: &str) -> String {
    let path = repo_root().join(relative);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
}

#[test]
fn android_host_bridge_notifies_panics_and_handles_stopping_threads() {
    let lib = read("shell/android/src/lib.rs");

    assert!(!lib.contains("ANDROID_CONTEXT.call_once"));
    assert!(lib.contains("fn initialize_android_context"));
    assert!(lib.contains("Result<(), String>"));
    assert!(lib.contains("is_finished()"));
    assert!(lib.contains("store_stopping_host"));
    assert!(lib.contains("reap_stopping_hosts"));
    assert!(lib.contains("catch_panic_result(\"start\""));
    assert!(lib.contains("catch_panic(\"stop\""));
    assert!(lib.contains("catch_panic(\"openUrl\""));
    assert!(lib.contains("catch_panic(\"payAllows\""));
    assert!(lib.contains("catch_panic(\"onPickResult\""));
    let timeout_at = lib.find("RecvTimeoutError::Timeout").unwrap();
    let timeout_branch = &lib[timeout_at..(timeout_at + 260).min(lib.len())];
    assert!(!timeout_branch.contains("join.join()"), "{timeout_branch}");
}

#[test]
fn android_picker_and_downloads_cleanup_waiters_and_lag() {
    let picker = read("shell/android/src/picker.rs");
    let ports = read("shell/android/src/ports.rs");
    let downloads = read("shell/android/src/downloads.rs");

    assert!(picker.contains("struct PickerGuard"));
    assert!(picker.contains("impl Drop for PickerGuard"));
    assert!(picker.contains("PickerInbox::global().cancel(self.id)"));
    assert!(ports.contains("const PICK_TIMEOUT"));
    assert!(ports.contains("tokio::time::timeout(PICK_TIMEOUT, rx)"));
    assert!(ports.contains("PickerGuard::new(id)"));
    assert!(downloads.contains("out.clear();"));
    assert!(downloads.contains("clear_tracked(&mut tracked)"));
    assert!(downloads.contains("finish_timer"));
    assert!(downloads.contains("tokio::select!"));
    assert!(!downloads.contains("tokio::time::sleep(Duration::from_millis(300)).await"));
}

#[test]
fn android_pay_proxy_is_host_owned_guarded_and_timed_out() {
    let pay = read("host/src/pay.rs");

    assert!(pay.contains("struct DirectProxy"));
    assert!(pay.contains("bind_pay_tasks"));
    assert!(pay.contains("tokio::task::JoinSet"));
    assert!(pay.contains("proxy.run()"));
    assert!(pay.contains("PROXY_IDLE_TIMEOUT"));
    assert!(pay.contains("PROXY_CONNECTION_TIMEOUT"));
    assert!(pay.contains("pay proxy cross-origin request rejected"));
    assert!(pay.contains("pay proxy method rejected"));
    assert!(pay.contains("invalid pay proxy target"));
    assert!(pay.contains("target.starts_with(\"/api/\")"));
    assert!(pay.contains("read_proxy_chunk"));
}
