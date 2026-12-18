#[cfg(any(target_os = "linux", test))]
mod hicolor;
#[cfg(any(target_os = "windows", test))]
mod ico;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(any(target_os = "linux", test))]
mod linux_desktop;
#[cfg(target_os = "macos")]
mod macos;
mod platform;
#[cfg(target_os = "windows")]
mod shortcuts;
#[cfg(target_os = "windows")]
mod win_icon;
#[cfg(target_os = "windows")]
mod win_link;
#[cfg(target_os = "windows")]
mod win_reg;
#[cfg(target_os = "windows")]
mod windows;

use std::path::PathBuf;
use std::sync::Arc;

use sc_app_icon::{AppIconDriver, AppIconPersistence, DEFAULT, Icon, NoopDriver};

use crate::platform::{MainThread, Platform};

pub struct SystemDriver {
    platform: Box<dyn Platform>,
}

impl SystemDriver {
    pub fn attach_window(&self, hwnd: isize) {
        self.platform.attach_window(hwnd);
    }

    pub fn detach_window(&self, hwnd: isize) {
        self.platform.detach_window(hwnd);
    }
}

impl AppIconDriver for SystemDriver {
    fn allows_custom(&self) -> bool {
        true
    }

    fn persistence(&self) -> AppIconPersistence {
        self.platform.persistence()
    }

    fn apply(&self, icon: &Icon) -> Result<(), String> {
        let is_default = matches!(icon, Icon::Preset { id, .. } if *id == DEFAULT);
        self.platform.apply(icon.image(), is_default)
    }
}

pub struct Drivers {
    pub driver: Arc<dyn AppIconDriver>,
    pub window: Option<Arc<SystemDriver>>,
}

pub struct AppIconConfig {
    replacement: Option<Arc<dyn AppIconDriver>>,
    main_thread: Option<MainThread>,
    xdg_data_dir: Option<PathBuf>,
    exe: Option<PathBuf>,
}

impl AppIconConfig {
    pub fn system() -> Self {
        Self {
            replacement: None,
            main_thread: None,
            xdg_data_dir: None,
            exe: None,
        }
    }

    pub fn disabled() -> Self {
        Self::custom(Arc::new(NoopDriver))
    }

    pub fn custom(driver: Arc<dyn AppIconDriver>) -> Self {
        Self {
            replacement: Some(driver),
            ..Self::system()
        }
    }

    pub fn on_main_thread(
        &mut self,
        dispatch: impl Fn(Box<dyn FnOnce() + Send>) + Send + Sync + 'static,
    ) {
        self.main_thread = Some(Arc::new(dispatch));
    }

    pub fn with_xdg_data_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.xdg_data_dir = Some(dir.into());
        self
    }

    pub fn with_exe(mut self, exe: impl Into<PathBuf>) -> Self {
        self.exe = Some(exe.into());
        self
    }

    pub fn build(self, data_dir: PathBuf) -> Drivers {
        if let Some(driver) = self.replacement {
            return Drivers {
                driver,
                window: None,
            };
        }
        let platform = platform::create(data_dir, self.main_thread, self.xdg_data_dir, self.exe);
        let system = Arc::new(SystemDriver { platform });
        Drivers {
            driver: system.clone(),
            window: Some(system),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use image::{Rgba, RgbaImage};

    use super::*;

    #[derive(Debug, PartialEq, Eq)]
    struct Recorded {
        is_default: bool,
        pixel: [u8; 4],
    }

    #[derive(Default)]
    struct Recorder(Arc<Mutex<Vec<Recorded>>>);

    impl Platform for Recorder {
        fn apply(&self, icon: &RgbaImage, is_default: bool) -> Result<(), String> {
            self.0.lock().unwrap().push(Recorded {
                is_default,
                pixel: icon.get_pixel(0, 0).0,
            });
            Ok(())
        }
    }

    fn image() -> Arc<RgbaImage> {
        Arc::new(RgbaImage::from_pixel(4, 4, Rgba([1, 2, 3, 255])))
    }

    #[test]
    fn default_preset_passes_image_and_default_flag() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let driver = SystemDriver {
            platform: Box::new(Recorder(seen.clone())),
        };
        assert!(driver.allows_custom());
        assert_eq!(driver.persistence(), AppIconPersistence::Persistent);
        let preset = |id| Icon::Preset { id, image: image() };
        driver.apply(&preset("ember")).unwrap();
        driver.apply(&preset("vinyl")).unwrap();
        driver.apply(&Icon::Custom { image: image() }).unwrap();
        assert_eq!(
            *seen.lock().unwrap(),
            vec![
                Recorded {
                    is_default: true,
                    pixel: [1, 2, 3, 255],
                },
                Recorded {
                    is_default: false,
                    pixel: [1, 2, 3, 255],
                },
                Recorded {
                    is_default: false,
                    pixel: [1, 2, 3, 255],
                },
            ]
        );
    }

    #[test]
    fn a_replacement_driver_is_used_as_is() {
        let drivers = AppIconConfig::disabled().build(PathBuf::new());
        assert!(drivers.window.is_none());
        assert!(drivers.driver.allows_custom());
    }
}
