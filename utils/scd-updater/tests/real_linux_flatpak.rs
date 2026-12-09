#![cfg(target_os = "linux")]

use std::path::Path;
use std::sync::Arc;

use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use sc_net::{Net, NetConfig};
use sc_store::Store;
use scd_updater::{InstallKind, UpdaterConfig};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn flatpak_detection_disables_self_update_and_probes_flatpak_info() {
    let orig = std::env::var("FLATPAK_ID").ok();
    unsafe {
        std::env::set_var("FLATPAK_ID", "io.github.zxcloli666.SoundcloudDesktop");
    }

    let dir = tempfile::tempdir().unwrap();
    let runtime = tokio::runtime::Handle::current();
    let config = Config {
        version: "9.1.0".into(),
        data_dir: dir.path().to_path_buf(),
        cache_dir: dir.path().join("cache"),
    };
    let ports = Ports {
        window: Arc::new(NoopWindow),
        opener: Arc::new(NoopOpener),
        picker: Arc::new(NoPicker),
    };
    let mut builder = App::builder(config, runtime.clone(), ports);
    let store = Store::new(dir.path().join("state"), runtime);
    let settings = sc_settings::register(&mut builder, &store, None).unwrap();
    let net = Net::new(NetConfig::new(dir.path(), dir.path().join("cache"))).unwrap();
    let updater_cfg = UpdaterConfig {
        kind: None,
        ..UpdaterConfig::disabled()
    };
    let handle = scd_updater::register(&mut builder, updater_cfg, net, settings);
    let _app = builder.build();

    unsafe {
        match orig {
            Some(v) => std::env::set_var("FLATPAK_ID", v),
            None => std::env::remove_var("FLATPAK_ID"),
        }
    }

    let status = handle.status();
    assert_eq!(status.info.kind, InstallKind::Flatpak);
    assert!(!status.info.self_update);
    if Path::new("/.flatpak-info").exists() {
        assert!(status.info.flatpak_scope.is_some());
    } else {
        assert_eq!(status.info.flatpak_scope, None);
    }
}

struct NoopWindow;

impl Window for NoopWindow {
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

struct NoopOpener;

impl Opener for NoopOpener {
    fn open_url(&self, _: &str) -> Result<(), PortError> {
        Ok(())
    }
    fn reveal_path(&self, _: &Path) -> Result<(), PortError> {
        Ok(())
    }
}
