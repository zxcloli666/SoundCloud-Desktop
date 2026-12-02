#![allow(dead_code)]

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use sc_app::{App, Config, NoPicker, PortError, Ports, Window};
use scd_opener::{OpenAction, OpenerConfig, OpenerError, OpenerHandle, SystemOpener, register};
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

pub struct Harness {
    pub _dir: TempDir,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub log_dir: PathBuf,
    pub outside_dir: PathBuf,
    pub app: App,
    pub handle: OpenerHandle,
    pub calls: Arc<Mutex<Vec<OpenAction>>>,
}

impl Harness {
    pub fn new() -> Self {
        Self::with_result(Ok(()))
    }

    pub fn failing() -> Self {
        Self::with_result(Err(OpenerError::Launch("spawn failed".to_owned())))
    }

    fn with_result(outcome: Result<(), OpenerError>) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let data_dir = dir.path().join("data");
        let cache_dir = dir.path().join("cache");
        let log_dir = dir.path().join("logs");
        let outside_dir = dir.path().join("outside");
        std::fs::create_dir_all(&data_dir).unwrap();
        std::fs::create_dir_all(&cache_dir).unwrap();
        std::fs::create_dir_all(&log_dir).unwrap();
        std::fs::create_dir_all(&outside_dir).unwrap();

        let calls = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&calls);
        let opener_config =
            OpenerConfig::new(vec![data_dir.clone(), cache_dir.clone(), log_dir.clone()])
                .with_runner(Arc::new(move |action| {
                    sink.lock().unwrap().push(action);
                    outcome.clone()
                }));

        let opener = Arc::new(SystemOpener::new(opener_config));
        let config = Config {
            version: "0.1.0".into(),
            data_dir: data_dir.clone(),
            cache_dir: cache_dir.clone(),
        };
        let ports = Ports {
            window: Arc::new(NoopWindow),
            opener: opener.clone(),
            picker: Arc::new(NoPicker),
        };
        let mut builder = App::builder(config, tokio::runtime::Handle::current(), ports);
        let handle = register(&mut builder, opener);
        let app = builder.build();

        Self {
            _dir: dir,
            data_dir,
            cache_dir,
            log_dir,
            outside_dir,
            app,
            handle,
            calls,
        }
    }

    pub fn taken(&self) -> Vec<OpenAction> {
        std::mem::take(&mut *self.calls.lock().unwrap())
    }
}
