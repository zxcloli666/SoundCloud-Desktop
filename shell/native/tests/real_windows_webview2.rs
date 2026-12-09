#![cfg(windows)]

#[test]
#[ignore = "real OS session, CI step Real OS session"]
fn windows_webview2_runtime_present_returns_without_dialog() {
    let version = wry::webview_version().expect("WebView2 runtime must be installed on Windows CI");
    assert!(!version.is_empty());
    assert_ne!(version, "0.0.0");
    scd_shell_native::webview2::exit_if_runtime_missing();
}
