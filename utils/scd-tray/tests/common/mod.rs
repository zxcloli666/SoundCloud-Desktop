#![allow(dead_code)]

use std::path::Path;
use std::sync::{Arc, Mutex};

use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use scd_tray::{
    MenuChange, RawTrayEvent, TrayAction, TrayBackend, TrayConfig, TrayDriver, TrayHandle,
    TrayIconImage, TrayRect,
};
use tempfile::TempDir;
use tokio::sync::mpsc;

struct ScriptedInner {
    backend: TrayBackend,
    available: bool,
    reason: Option<String>,
    rect: Option<TrayRect>,
    menu_changes: Vec<Vec<MenuChange>>,
    icons: Vec<TrayIconImage>,
    tooltips: Vec<String>,
    shutdown_count: usize,
}

#[derive(Clone)]
pub struct ScriptedDriver {
    inner: Arc<Mutex<ScriptedInner>>,
}

impl ScriptedDriver {
    pub fn native() -> Self {
        Self::new(TrayBackend::Native, true, None)
    }

    pub fn unavailable(reason: &str) -> Self {
        Self::new(TrayBackend::Unavailable, false, Some(reason.to_owned()))
    }

    pub fn new(backend: TrayBackend, available: bool, reason: Option<String>) -> Self {
        Self {
            inner: Arc::new(Mutex::new(ScriptedInner {
                backend,
                available,
                reason,
                rect: Some(TrayRect {
                    x: 1200.0,
                    y: 12.0,
                    width: 24,
                    height: 24,
                }),
                menu_changes: Vec::new(),
                icons: Vec::new(),
                tooltips: Vec::new(),
                shutdown_count: 0,
            })),
        }
    }

    pub fn take_menu_changes(&self) -> Vec<Vec<MenuChange>> {
        std::mem::take(&mut self.inner.lock().unwrap().menu_changes)
    }

    pub fn take_icons(&self) -> Vec<TrayIconImage> {
        std::mem::take(&mut self.inner.lock().unwrap().icons)
    }

    pub fn take_tooltips(&self) -> Vec<String> {
        std::mem::take(&mut self.inner.lock().unwrap().tooltips)
    }

    pub fn shutdown_count(&self) -> usize {
        self.inner.lock().unwrap().shutdown_count
    }
}

impl TrayDriver for ScriptedDriver {
    fn backend(&self) -> TrayBackend {
        self.inner.lock().unwrap().backend
    }

    fn available(&self) -> bool {
        self.inner.lock().unwrap().available
    }

    fn reason(&self) -> Option<String> {
        self.inner.lock().unwrap().reason.clone()
    }

    fn apply_menu(&self, changes: &[MenuChange]) {
        self.inner
            .lock()
            .unwrap()
            .menu_changes
            .push(changes.to_vec());
    }

    fn set_icon(&self, icon: &TrayIconImage) {
        self.inner.lock().unwrap().icons.push(icon.clone());
    }

    fn set_tooltip(&self, tooltip: &str) {
        self.inner.lock().unwrap().tooltips.push(tooltip.to_owned());
    }

    fn icon_rect(&self) -> Option<TrayRect> {
        self.inner.lock().unwrap().rect
    }

    fn shutdown(&self) {
        self.inner.lock().unwrap().shutdown_count += 1;
    }
}

pub struct Harness {
    pub _dir: TempDir,
    pub app: App,
    pub handle: TrayHandle,
    pub driver: ScriptedDriver,
    pub events: mpsc::UnboundedSender<RawTrayEvent>,
    pub actions: mpsc::UnboundedReceiver<TrayAction>,
    pub availability: Arc<Mutex<Vec<bool>>>,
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

pub fn test_harness(driver: ScriptedDriver) -> Harness {
    test_harness_with(driver, |cfg| cfg)
}

pub fn test_harness_with(
    driver: ScriptedDriver,
    configure: impl FnOnce(TrayConfig) -> TrayConfig,
) -> Harness {
    let dir = tempfile::tempdir().unwrap();
    let runtime = tokio::runtime::Handle::current();
    let config = Config {
        version: "0.1.0".into(),
        data_dir: dir.path().to_path_buf(),
        cache_dir: dir.path().join("cache"),
    };
    let ports = Ports {
        window: Arc::new(NoopWindow),
        opener: Arc::new(NoopOpener),
        picker: Arc::new(NoPicker),
    };
    let (event_tx, event_rx) = mpsc::unbounded_channel();
    let (action_tx, action_rx) = mpsc::unbounded_channel();
    let availability = Arc::new(Mutex::new(Vec::new()));
    let avail_sink = Arc::clone(&availability);
    let mut builder = App::builder(config, runtime, ports);
    let tray_config = configure(
        TrayConfig::custom(Box::new(driver.clone()), Some(event_rx))
            .with_data_dir(dir.path().to_path_buf())
            .on_availability(move |online| {
                avail_sink.lock().unwrap().push(online);
            }),
    );
    let handle = scd_tray::register(&mut builder, tray_config, move |action| {
        let _ = action_tx.send(action);
    });
    let app = builder.build();
    Harness {
        _dir: dir,
        app,
        handle,
        driver,
        events: event_tx,
        actions: action_rx,
        availability,
    }
}
