use std::fs;

use scd_boot::webview_data::{
    LINUX_WEBKITGTK_NAMES, MACOS_CACHE_NAMES, WINDOWS_CACHE_NAMES, linux_targets, macos_targets,
    windows_targets, wipe_targets,
};
use tempfile::TempDir;

#[test]
fn wipes_windows_macos_linux_targets_and_leftovers_preserving_siblings() {
    let dir = TempDir::new().unwrap();
    let cache_dir = dir.path().join("cache");
    let local_dir = dir.path().join("local");
    let home_dir = dir.path().join("home");
    let app_id = "com.soundcloud.desktop";

    fs::create_dir_all(cache_dir.join("EBWebView/Default/Cache")).unwrap();
    fs::write(cache_dir.join("EBWebView/Default/Cache/data"), b"win").unwrap();
    fs::create_dir_all(cache_dir.join("EBWebView.trash-999")).unwrap();
    fs::create_dir_all(cache_dir.join("audio")).unwrap();
    fs::write(cache_dir.join("audio/track.mp3"), b"audio").unwrap();

    fs::create_dir_all(cache_dir.join("WebKit/NetworkCache")).unwrap();
    fs::write(cache_dir.join("Cache.db"), b"db").unwrap();
    fs::write(cache_dir.join("Cache.db-wal"), b"wal").unwrap();
    fs::write(cache_dir.join("Cache.db.trash-999"), b"old").unwrap();
    fs::write(cache_dir.join("Cache.db-wal.trash-888"), b"old-wal").unwrap();
    fs::create_dir_all(cache_dir.join("fsCachedData")).unwrap();
    fs::create_dir_all(home_dir.join("Library/WebKit").join(app_id)).unwrap();
    fs::create_dir_all(home_dir.join("Library/HTTPStorages").join(app_id)).unwrap();
    fs::create_dir_all(home_dir.join("Library/Preferences")).unwrap();

    fs::create_dir_all(local_dir.join("WebKitCache/sub")).unwrap();
    fs::write(local_dir.join("cookies"), b"c").unwrap();
    fs::write(local_dir.join("hsts-storage.sqlite"), b"hsts").unwrap();
    fs::write(local_dir.join("cookies.trash-999"), b"old-cookie").unwrap();
    fs::create_dir_all(local_dir.join("state")).unwrap();
    fs::write(local_dir.join("state/settings.json"), b"{}").unwrap();
    fs::write(local_dir.join("keep.trash-1"), b"keep").unwrap();

    assert_eq!(WINDOWS_CACHE_NAMES, &["EBWebView"]);
    assert_eq!(MACOS_CACHE_NAMES.len(), 5);
    assert_eq!(LINUX_WEBKITGTK_NAMES.len(), 19);

    let mut targets = windows_targets(&cache_dir);
    targets.extend(macos_targets(&cache_dir, Some(&home_dir), app_id));
    targets.extend(linux_targets(&local_dir));

    let handle = wipe_targets(&targets).expect("wipe thread should spawn");
    handle.join().unwrap();

    assert!(!cache_dir.join("EBWebView").exists());
    assert!(!cache_dir.join("EBWebView.trash-999").exists());
    assert!(!cache_dir.join("WebKit").exists());
    assert!(!cache_dir.join("Cache.db").exists());
    assert!(!cache_dir.join("Cache.db-wal").exists());
    assert!(!cache_dir.join("Cache.db.trash-999").exists());
    assert!(!cache_dir.join("Cache.db-wal.trash-888").exists());
    assert!(!cache_dir.join("fsCachedData").exists());
    assert!(!home_dir.join("Library/WebKit").join(app_id).exists());
    assert!(!home_dir.join("Library/HTTPStorages").join(app_id).exists());
    assert!(!local_dir.join("WebKitCache").exists());
    assert!(!local_dir.join("cookies").exists());
    assert!(!local_dir.join("cookies.trash-999").exists());
    assert!(!local_dir.join("hsts-storage.sqlite").exists());

    assert!(cache_dir.join("audio/track.mp3").exists());
    assert!(home_dir.join("Library/Preferences").exists());
    assert!(local_dir.join("state/settings.json").exists());
    assert!(local_dir.join("keep.trash-1").exists());

    assert!(wipe_targets(&targets).is_none());
}
