#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use sc_app::{App, Config, FilePicker, OpenSpec, Picking, PortError, Ports, SaveSpec, Window};
use sc_cache::Roots;
use scd_opener::{OpenAction, OpenerConfig, SystemOpener};
use scd_storage::{StorageHandle, StorageLocation};
use tempfile::TempDir;
use tokio::runtime::Handle;

pub fn write(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, bytes).unwrap();
}

pub fn create_roots(root: &Path) -> Roots {
    let roots = Roots::under(root);
    fs::create_dir_all(&roots.audio).unwrap();
    fs::create_dir_all(&roots.liked).unwrap();
    fs::create_dir_all(&roots.incoming).unwrap();
    roots
}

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

pub struct RecordingPicker {
    answer: Mutex<Vec<PathBuf>>,
    specs: Mutex<Vec<OpenSpec>>,
}

impl RecordingPicker {
    pub fn new(answer: Vec<PathBuf>) -> Self {
        Self {
            answer: Mutex::new(answer),
            specs: Mutex::new(Vec::new()),
        }
    }

    pub fn specs(&self) -> Vec<OpenSpec> {
        self.specs.lock().unwrap().clone()
    }
}

impl FilePicker for RecordingPicker {
    fn open(&self, spec: OpenSpec) -> Picking<Vec<PathBuf>> {
        self.specs.lock().unwrap().push(spec);
        let answer = self.answer.lock().unwrap().clone();
        Box::pin(async move { Ok(answer) })
    }

    fn save(&self, _: SaveSpec) -> Picking<Option<PathBuf>> {
        Box::pin(async { Ok(None) })
    }
}

pub struct Rig {
    pub _dir: TempDir,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub app: App,
    pub handle: StorageHandle,
    pub picker: Arc<RecordingPicker>,
    pub opened: Arc<Mutex<Vec<OpenAction>>>,
}

impl Rig {
    pub fn start(pick_answer: Vec<PathBuf>, setup: impl FnOnce(&Path, &Path)) -> Self {
        let dir = TempDir::new().unwrap();
        let data_dir = dir.path().join("data");
        let cache_dir = dir.path().join("cache");
        fs::create_dir_all(&data_dir).unwrap();
        fs::create_dir_all(&cache_dir).unwrap();
        setup(&data_dir, &cache_dir);

        let location = Arc::new(StorageLocation::init(&cache_dir, &data_dir));
        let opened = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&opened);
        let mut roots = vec![data_dir.clone(), cache_dir.clone()];
        let active = location.active_root().to_path_buf();
        if !roots.contains(&active) {
            roots.push(active);
        }
        let opener = Arc::new(SystemOpener::new(OpenerConfig::new(roots).with_runner(
            Arc::new(move |action| {
                sink.lock().unwrap().push(action);
                Ok(())
            }),
        )));
        let picker = Arc::new(RecordingPicker::new(pick_answer));
        let ports = Ports {
            window: Arc::new(NoWindow),
            opener: opener.clone(),
            picker: picker.clone(),
        };
        let config = Config {
            version: "0.1.0".into(),
            data_dir: data_dir.clone(),
            cache_dir: cache_dir.clone(),
        };
        let mut builder = App::builder(config, Handle::current(), ports);
        let opener_handle = scd_opener::register(&mut builder, opener);
        let handle = scd_storage::register(&mut builder, location, opener_handle);
        let app = builder.build();
        Self {
            _dir: dir,
            data_dir,
            cache_dir,
            app,
            handle,
            picker,
            opened,
        }
    }
}
