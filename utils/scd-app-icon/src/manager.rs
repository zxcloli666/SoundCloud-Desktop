use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use image::RgbaImage;
use sc_app::Slice;

use crate::driver::IconDriver;
use crate::platform::atomic_write;
use crate::{AppIconError, AppIconState, IconRgba, picture};

pub(crate) const FILE: &str = "app-icon.png";

struct Stored {
    image: Arc<RgbaImage>,
    png: Arc<Vec<u8>>,
}

struct State {
    stored: Option<Stored>,
    version: u32,
    applied_version: Option<u32>,
}

pub(crate) struct Manager {
    data_dir: PathBuf,
    driver: Box<dyn IconDriver>,
    state: Mutex<State>,
    apply_lock: Mutex<()>,
    slice: Slice<AppIconState>,
    default_image: Arc<RgbaImage>,
}

impl Manager {
    pub(crate) fn load(
        data_dir: PathBuf,
        driver: Box<dyn IconDriver>,
        slice: Slice<AppIconState>,
    ) -> Self {
        let stored = load_stored(&data_dir.join(FILE));
        let custom = stored.is_some();
        let applied_version = if custom { None } else { Some(0) };
        let initial = AppIconState { custom, version: 0 };
        if slice.get() != initial {
            slice.set(initial);
        }
        Self {
            data_dir,
            driver,
            state: Mutex::new(State {
                stored,
                version: 0,
                applied_version,
            }),
            apply_lock: Mutex::new(()),
            slice,
            default_image: Arc::new(picture::default_image()),
        }
    }

    pub(crate) fn state(&self) -> AppIconState {
        self.slice.get()
    }

    pub(crate) fn current_png(&self) -> Vec<u8> {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        match &state.stored {
            Some(stored) => stored.png.as_ref().clone(),
            None => picture::default_png().to_vec(),
        }
    }

    pub(crate) fn icon_rgba(&self, size: u32) -> IconRgba {
        let image = {
            let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state
                .stored
                .as_ref()
                .map(|stored| Arc::clone(&stored.image))
                .unwrap_or_else(|| Arc::clone(&self.default_image))
        };
        picture::rgba_at(&image, size)
    }

    pub(crate) fn restore_blocking(&self) {
        let _guard = self
            .apply_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let (version, image) = {
            let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if state.applied_version == Some(state.version) {
                return;
            }
            let Some(stored) = &state.stored else {
                return;
            };
            (state.version, Arc::clone(&stored.image))
        };
        self.apply_driver(Some(&image));
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if state.version == version {
            state.applied_version = Some(version);
        }
    }

    pub(crate) fn set_from_path_blocking(&self, path: &Path) -> Result<AppIconState, AppIconError> {
        let meta = std::fs::metadata(path).map_err(|error| AppIconError::Io(error.to_string()))?;
        if meta.len() == 0 {
            return Err(AppIconError::Empty);
        }
        if meta.len() > picture::MAX_BYTES as u64 {
            return Err(AppIconError::TooLarge);
        }
        let bytes = std::fs::read(path).map_err(|error| AppIconError::Io(error.to_string()))?;
        self.set_bytes_blocking(&bytes)
    }

    pub(crate) fn set_bytes_blocking(&self, bytes: &[u8]) -> Result<AppIconState, AppIconError> {
        let (image, png) = picture::prepare(bytes)?;
        let _guard = self
            .apply_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        {
            let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(current) = &state.stored
                && current.png.as_slice() == png.as_slice()
                && state.applied_version == Some(state.version)
            {
                return Ok(AppIconState {
                    custom: true,
                    version: state.version,
                });
            }
        }
        let file = self.data_dir.join(FILE);
        atomic_write(&file, &png).map_err(AppIconError::Io)?;
        let image = Arc::new(image);
        let next = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let version = state.version.wrapping_add(1);
            state.stored = Some(Stored {
                image: Arc::clone(&image),
                png: Arc::new(png),
            });
            state.version = version;
            state.applied_version = Some(version);
            AppIconState {
                custom: true,
                version,
            }
        };
        self.apply_driver(Some(&image));
        self.slice.set(next);
        Ok(next)
    }

    pub(crate) fn reset_blocking(&self) -> Result<AppIconState, AppIconError> {
        let _guard = self
            .apply_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let file = self.data_dir.join(FILE);
        let had_custom = {
            let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.stored.is_some()
        };
        let file_existed = match std::fs::remove_file(&file) {
            Ok(()) => true,
            Err(error) if error.kind() == ErrorKind::NotFound => false,
            Err(error) => return Err(AppIconError::Io(error.to_string())),
        };
        if !had_custom && !file_existed {
            return Ok(self.state());
        }
        let next = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let version = state.version.wrapping_add(1);
            state.stored = None;
            state.version = version;
            state.applied_version = Some(version);
            AppIconState {
                custom: false,
                version,
            }
        };
        self.apply_driver(None);
        self.slice.set(next);
        Ok(next)
    }

    pub(crate) fn attach_window(&self, hwnd: isize) {
        self.driver.attach_window(hwnd);
    }

    fn apply_driver(&self, icon: Option<&RgbaImage>) {
        if let Err(error) = self.driver.apply(icon) {
            tracing::warn!(%error, "app icon was not applied everywhere");
        }
    }
}

fn load_stored(file: &Path) -> Option<Stored> {
    let bytes = match std::fs::read(file) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return None,
        Err(error) => {
            tracing::warn!(%error, path = %file.display(), "failed to read saved app icon");
            return None;
        }
    };
    match picture::prepare(&bytes) {
        Ok((image, png)) => Some(Stored {
            image: Arc::new(image),
            png: Arc::new(png),
        }),
        Err(error) => {
            tracing::warn!(%error, path = %file.display(), "ignoring invalid saved app icon");
            None
        }
    }
}
