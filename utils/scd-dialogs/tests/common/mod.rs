use std::path::Path;
use std::sync::Arc;

use sc_app::{App, Config, Opener, PortError, Ports, Window};
use scd_dialogs::{DialogRunner, DialogsConfig, DialogsHandle, register};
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

pub fn app_with(config: DialogsConfig) -> (TempDir, App, DialogsHandle) {
    let dir = tempfile::tempdir().unwrap();
    let runtime = tokio::runtime::Handle::current();
    let app_config = Config {
        version: "0.1.0".into(),
        data_dir: dir.path().to_path_buf(),
        cache_dir: dir.path().join("cache"),
    };
    let ports = Ports {
        window: Arc::new(NoopWindow),
        opener: Arc::new(NoopOpener),
    };
    let mut builder = App::builder(app_config, runtime, ports);
    let handle = register(&mut builder, config);
    (dir, builder.build(), handle)
}

pub fn app_with_runner(runner: DialogRunner) -> (TempDir, App, DialogsHandle) {
    app_with(DialogsConfig::with_runner(runner))
}
