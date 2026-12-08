use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::thread;

use sc_i18n::Lang;
use scd_installer_windows::cli::{AppMode, CliOptions, UiMode};
use scd_installer_windows::i18n::all_keys;
use scd_installer_windows::payload::{
    PayloadSource, extract_payload, pack_directory_to_archive, sanitize_relative,
};
use scd_installer_windows::webview2::{
    MICROSOFT_EVERGREEN_URL, default_candidate_urls, download_with_fallback, guide_url,
    mirrored_url,
};

#[test]
fn parses_tauri_plugin_updater_default_nsis_flags() {
    let opts = CliOptions::parse_args(&["/P", "/UPDATE", "/R", "/ARGS"], AppMode::Install);
    assert_eq!(opts.app_mode, AppMode::Install);
    assert_eq!(opts.ui_mode, UiMode::Passive);
    assert!(opts.update);
    assert!(opts.relaunch);
    assert!(opts.should_relaunch_after_install());
    assert!(opts.relaunch_args.is_empty());
}

#[test]
fn parses_updater_args_with_trailing_installer_flags() {
    let opts = CliOptions::parse_args(
        &[
            "/S",
            "/UPDATE",
            "/R",
            "/ARGS",
            "--autostart",
            "--flag=a b",
            "/NS",
            r"/D=C:\Custom Path\soundcloud-desktop",
        ],
        AppMode::Install,
    );
    assert_eq!(opts.ui_mode, UiMode::Silent);
    assert!(opts.update && opts.relaunch && opts.no_shortcuts);
    assert_eq!(opts.relaunch_args, vec!["--autostart", "--flag=a b"]);
    assert_eq!(
        opts.install_dir,
        Some(PathBuf::from(r"C:\Custom Path\soundcloud-desktop"))
    );
}

#[test]
fn parses_nsis_d_flag_with_unquoted_spaces_and_trailing_flags() {
    let opts = CliOptions::parse_args(
        &[
            "/S",
            "/D=C:\\My",
            "Apps\\SoundCloud",
            "Desktop",
            "--log",
            "setup.log",
        ],
        AppMode::Install,
    );
    assert_eq!(opts.ui_mode, UiMode::Silent);
    assert_eq!(
        opts.install_dir,
        Some(PathBuf::from(r"C:\My Apps\SoundCloud Desktop"))
    );
    assert_eq!(opts.log_file, Some(PathBuf::from("setup.log")));
}

#[test]
fn parses_uninstaller_flags_and_in_place_marker() {
    let opts = CliOptions::parse_args(
        &["/S", "/DELETE-DATA", "_?=C:\\Apps\\soundcloud-desktop"],
        AppMode::Uninstall,
    );
    assert_eq!(opts.app_mode, AppMode::Uninstall);
    assert_eq!(opts.ui_mode, UiMode::Silent);
    assert!(opts.delete_data && opts.in_place);
    assert_eq!(
        opts.install_dir,
        Some(PathBuf::from(r"C:\Apps\soundcloud-desktop"))
    );
}

#[test]
fn all_seven_locales_have_complete_non_empty_keys() {
    let en = all_keys(Lang::En);
    assert!(!en.is_empty());
    for lang in Lang::ALL {
        let table = all_keys(lang);
        for key in en.keys() {
            let val = table
                .get(key)
                .unwrap_or_else(|| panic!("missing key {key} in locale {lang}"));
            assert!(!val.trim().is_empty(), "empty key {key} in locale {lang}");
        }
        assert_eq!(table.len(), en.len(), "extra keys in locale {lang}");
    }
}

#[test]
fn payload_pack_and_extract_roundtrip() {
    let src = tempfile::tempdir().unwrap();
    let dst = tempfile::tempdir().unwrap();
    let archive_dir = tempfile::tempdir().unwrap();

    fs::write(
        src.path().join("soundcloud-desktop.exe"),
        b"MZ-fake-app-bytes",
    )
    .unwrap();
    fs::write(src.path().join("uninstall.exe"), b"MZ-fake-uninstaller").unwrap();
    fs::create_dir_all(src.path().join("sub")).unwrap();
    fs::write(src.path().join("sub").join("data.bin"), vec![42u8; 4096]).unwrap();

    let archive = archive_dir.path().join("payload.tar.zst");
    let raw = pack_directory_to_archive(src.path(), &archive, 1).unwrap();
    assert!(raw > 4096);

    let mut events = 0usize;
    let report = extract_payload(&PayloadSource::Archive(archive), dst.path(), |_| {
        events += 1;
    })
    .unwrap();
    assert!(events >= 3);
    assert!(report.has_uninstaller);
    assert_eq!(report.files.len(), 3);
    assert_eq!(
        fs::read(dst.path().join("soundcloud-desktop.exe")).unwrap(),
        b"MZ-fake-app-bytes"
    );
    assert_eq!(
        fs::read(dst.path().join("sub").join("data.bin"))
            .unwrap()
            .len(),
        4096
    );
}

#[test]
fn sanitize_relative_rejects_traversal() {
    assert!(sanitize_relative(std::path::Path::new("../evil.exe")).is_err());
    assert!(sanitize_relative(std::path::Path::new("/abs/evil.exe")).is_err());
    assert!(sanitize_relative(std::path::Path::new("sub/ok.exe")).is_ok());
}

#[test]
fn webview2_mirror_url_and_real_http_fallback() {
    let urls = default_candidate_urls();
    assert_eq!(urls.len(), 3);
    assert!(urls[0].starts_with("https://images.scnative.dev/x-target/"));
    assert_eq!(urls[2], MICROSOFT_EVERGREEN_URL);
    assert_eq!(
        mirrored_url("https://images.scnative.dev/", "https://example.com/a"),
        "https://images.scnative.dev/x-target/aHR0cHM6Ly9leGFtcGxlLmNvbS9h"
    );
    assert!(guide_url(Lang::Ru).ends_with("/webview2"));
    assert!(guide_url(Lang::En).ends_with("/en/webview2"));

    let bad_listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let bad_addr = bad_listener.local_addr().unwrap();
    let ok_listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let ok_addr = ok_listener.local_addr().unwrap();

    let t1 = thread::spawn(move || {
        if let Ok((mut stream, _)) = bad_listener.accept() {
            let mut req = [0u8; 512];
            let _ = stream.read(&mut req);
            let _ =
                stream.write_all(b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\n\r\n");
        }
    });
    let t2 = thread::spawn(move || {
        if let Ok((mut stream, _)) = ok_listener.accept() {
            let mut req = [0u8; 512];
            let _ = stream.read(&mut req);
            let body = b"MZ\x90\x00test-evergreen-bootstrapper";
            let hdr = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len());
            let _ = stream.write_all(hdr.as_bytes());
            let _ = stream.write_all(body);
        }
    });

    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("wv2.exe");
    let test_urls = vec![
        format!("http://{bad_addr}/mirror"),
        format!("http://{ok_addr}/fallback"),
    ];
    let mut progress_hits = 0usize;
    let used = download_with_fallback(&test_urls, &dest, &mut |_| {
        progress_hits += 1;
    })
    .unwrap();
    t1.join().unwrap();
    t2.join().unwrap();

    assert_eq!(used, test_urls[1]);
    assert!(progress_hits >= 1);
    assert!(fs::read(&dest).unwrap().starts_with(b"MZ"));
}
