use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use sc_api::testing::{Server, endpoints};
use sc_app::{PortError, Window};
use scd_host::{Host, Setup};

struct NoWindow;

impl Window for NoWindow {
    fn minimize(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn toggle_maximize(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn close(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn start_drag(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn set_fullscreen(&self, _: bool) -> Result<(), PortError> {
        Ok(())
    }
    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(false)
    }
}

fn seed_os_webview_cache(
    cache_dir: &Path,
    local_dir: &Path,
    home_dir: &Path,
    app_id: &str,
) -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        let _ = local_dir;
        let marker = home_dir
            .join("Library/WebKit")
            .join(app_id)
            .join("cache.dat");
        fs::create_dir_all(marker.parent().unwrap()).unwrap();
        fs::write(&marker, b"mac-webkit").unwrap();
        fs::create_dir_all(cache_dir.join("WebKit")).unwrap();
        fs::write(cache_dir.join("Cache.db"), b"db").unwrap();
        marker
    }
    #[cfg(windows)]
    {
        let _ = (local_dir, home_dir, app_id);
        let marker = cache_dir.join("EBWebView/Default/cache.dat");
        fs::create_dir_all(marker.parent().unwrap()).unwrap();
        fs::write(&marker, b"win-webview2").unwrap();
        marker
    }
    #[cfg(target_os = "linux")]
    {
        let _ = (cache_dir, home_dir, app_id);
        let marker = local_dir.join("WebKitCache/cache.dat");
        fs::create_dir_all(marker.parent().unwrap()).unwrap();
        fs::write(&marker, b"linux-webkit").unwrap();
        marker
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn pre_launch_instance_lock_guards_webview_wipe_and_secondary_exits_without_wiping() {
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let sibling = dir.path().join("cache").join("audio").join("keep.dat");
    fs::create_dir_all(sibling.parent().unwrap()).unwrap();
    fs::write(&sibling, b"audio-sibling").unwrap();

    let status = Server::closed().await;
    let mut primary = Setup::in_dir(dir.path());
    primary.api = endpoints(&status, &status, &status);
    primary.bases = crate::common::bases(&status);
    primary.images_upstream = status.clone();
    primary.news.raw_base = status.clone();
    primary.silent = true;
    let first_marker = seed_os_webview_cache(
        &primary.cache_dir,
        &primary.local_data_dir,
        home.path(),
        Setup::app_identifier(),
    );

    assert!(
        primary
            .acquire_instance(&["soundcloud-desktop".into()])
            .unwrap()
    );
    assert!(primary.local_data_dir.join("instance.lock").is_file());

    let handle = scd_boot::webview_data::wipe_before_launch(
        &primary.cache_dir,
        &primary.local_data_dir,
        Some(home.path()),
        Setup::app_identifier(),
    )
    .expect("primary wipe should remove stale webview entries");
    handle.join().unwrap();
    assert!(!first_marker.exists());
    assert!(sibling.is_file());

    let cache_dir = primary.cache_dir.clone();
    let local_dir = primary.local_data_dir.clone();
    let host = Host::start(primary, Arc::new(NoWindow), None)
        .await
        .unwrap();

    let live_marker =
        seed_os_webview_cache(&cache_dir, &local_dir, home.path(), Setup::app_identifier());
    let mut secondary = Setup::in_dir(dir.path());
    let acquired = secondary
        .acquire_instance(&["soundcloud-desktop".into()])
        .unwrap();
    assert!(!acquired);
    if acquired {
        let _ = scd_boot::webview_data::wipe_before_launch(
            &secondary.cache_dir,
            &secondary.local_data_dir,
            Some(home.path()),
            Setup::app_identifier(),
        );
    }
    assert!(live_marker.is_file());
    assert!(sibling.is_file());
    drop(host);
}
