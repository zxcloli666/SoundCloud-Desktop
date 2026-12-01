#![allow(dead_code)]

use std::path::Path;
use std::sync::{Arc, Mutex};

use image::{Rgba, RgbaImage};
use sc_app::testing::ScriptedPicker;
use sc_app::{App, Config, Opener, PortError, Ports, Window};
use scd_app_icon::{AppIconConfig, AppIconHandle, IconDriver, encode};
use tempfile::TempDir;

#[derive(Clone, Default)]
pub struct RecordingDriver {
    applied: Arc<Mutex<Vec<Option<[u8; 4]>>>>,
    windows: Arc<Mutex<Vec<isize>>>,
    fail_next: Arc<Mutex<Option<String>>>,
}

impl RecordingDriver {
    pub fn take_applied(&self) -> Vec<Option<[u8; 4]>> {
        std::mem::take(&mut self.applied.lock().unwrap())
    }

    pub fn applied_len(&self) -> usize {
        self.applied.lock().unwrap().len()
    }

    pub fn take_windows(&self) -> Vec<isize> {
        std::mem::take(&mut self.windows.lock().unwrap())
    }

    pub fn fail_with(&self, message: &str) {
        *self.fail_next.lock().unwrap() = Some(message.to_owned());
    }
}

impl IconDriver for RecordingDriver {
    fn apply(&self, icon: Option<&RgbaImage>) -> Result<(), String> {
        let sample = icon.map(|img| img.get_pixel(0, 0).0);
        self.applied.lock().unwrap().push(sample);
        if let Some(error) = self.fail_next.lock().unwrap().take() {
            return Err(error);
        }
        Ok(())
    }

    fn attach_window(&self, hwnd: isize) {
        self.windows.lock().unwrap().push(hwnd);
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

pub struct Harness {
    pub app: App,
    pub handle: AppIconHandle,
    pub driver: RecordingDriver,
    pub picker: ScriptedPicker,
}

pub fn build_in(dir: &Path) -> Harness {
    let driver = RecordingDriver::default();
    let config = Config {
        version: "0.1.0".into(),
        data_dir: dir.to_path_buf(),
        cache_dir: dir.join("cache"),
    };
    let picker = ScriptedPicker::default();
    let ports = Ports {
        window: Arc::new(NoopWindow),
        opener: Arc::new(NoopOpener),
        picker: Arc::new(picker.clone()),
    };
    let mut builder = App::builder(config, tokio::runtime::Handle::current(), ports);
    let icon_config = AppIconConfig::custom(Box::new(driver.clone()));
    let handle = scd_app_icon::register(&mut builder, icon_config);
    let app = builder.build();
    Harness {
        app,
        handle,
        driver,
        picker,
    }
}

impl Harness {
    pub async fn pick(&self, path: &Path) -> Result<serde_json::Value, sc_rpc::RpcError> {
        self.picker.answer([path.to_path_buf()]);
        self.app
            .dispatch("app_icon.pick", serde_json::json!({}))
            .await
    }
}

pub fn tempdir() -> TempDir {
    tempfile::tempdir().unwrap()
}

pub fn solid_png(shade: u8) -> Vec<u8> {
    let image = RgbaImage::from_pixel(16, 16, Rgba([shade, 10, 20, 255]));
    encode(&image).unwrap()
}
