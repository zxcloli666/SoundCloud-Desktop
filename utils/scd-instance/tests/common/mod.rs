use std::path::Path;
use std::sync::{Arc, Mutex};

use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use scd_instance::{InstanceConfig, InstanceHandle, InstanceLock, OnLink, register};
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

#[derive(Clone, Default)]
pub struct Links(Arc<Mutex<Vec<String>>>);

impl Links {
    pub fn seen(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }

    pub fn sink(&self) -> OnLink {
        let seen = self.0.clone();
        Arc::new(move |raw| {
            let mut seen = seen.lock().unwrap();
            let fresh = !seen.iter().any(|known| known == raw);
            seen.push(raw.to_owned());
            fresh
        })
    }
}

pub fn app_in(
    dir: &Path,
    launch_args: Vec<String>,
    lock: Option<InstanceLock>,
    links: &Links,
) -> (App, InstanceHandle) {
    let runtime = tokio::runtime::Handle::current();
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
    let mut instance = InstanceConfig::in_dir(dir.join("scheme"));
    instance.launch_args = launch_args;
    let mut builder = App::builder(config, runtime, ports);
    let handle = register(&mut builder, instance, lock, links.sink()).unwrap();
    (builder.build(), handle)
}

pub fn test_app(launch_args: Vec<String>) -> (TempDir, App, InstanceHandle, Links) {
    let dir = tempfile::tempdir().unwrap();
    let links = Links::default();
    let (app, handle) = app_in(dir.path(), launch_args, None, &links);
    (dir, app, handle, links)
}
