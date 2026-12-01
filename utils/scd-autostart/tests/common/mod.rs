use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use sc_store::Store;
use scd_autostart::{AutostartConfig, AutostartHandle, register};
use tempfile::TempDir;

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

    fn set_fullscreen(&self, _fullscreen: bool) -> Result<(), PortError> {
        Ok(())
    }

    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(false)
    }
}

struct NoopOpener;

impl Opener for NoopOpener {
    fn open_url(&self, _url: &str) -> Result<(), PortError> {
        Ok(())
    }

    fn reveal_path(&self, _path: &Path) -> Result<(), PortError> {
        Ok(())
    }
}

pub fn app_in(dir: &Path, exe: Option<PathBuf>) -> (App, AutostartHandle) {
    let runtime = tokio::runtime::Handle::current();
    let store =
        Store::new(dir.join("state"), runtime.clone()).with_throttle(Duration::from_millis(20));
    let config = Config {
        version: "0.1.0".into(),
        data_dir: dir.to_path_buf(),
        cache_dir: dir.join("cache"),
    };
    let ports = Ports {
        window: Arc::new(NoopWindow),
        opener: Arc::new(NoopOpener),
        picker: Arc::new(NoPicker),
    };
    let mut autostart = AutostartConfig::in_dir(dir.join("autostart-os"));
    autostart.exe = exe.or_else(|| Some(PathBuf::from("/opt/soundcloud/soundcloud-desktop")));
    let mut builder = App::builder(config, runtime, ports);
    let handle = register(&mut builder, &store, autostart).unwrap();
    (builder.build(), handle)
}

pub fn test_app() -> (TempDir, App, AutostartHandle) {
    let dir = tempfile::tempdir().unwrap();
    let (app, handle) = app_in(dir.path(), None);
    (dir, app, handle)
}
