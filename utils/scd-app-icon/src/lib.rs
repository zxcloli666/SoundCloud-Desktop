mod driver;
#[cfg(any(target_os = "linux", test))]
mod hicolor;
#[cfg(any(target_os = "windows", test))]
mod ico;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
mod manager;
mod picture;
mod platform;
mod rpc;
#[cfg(target_os = "windows")]
mod shortcuts;
#[cfg(target_os = "windows")]
mod windows;

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use sc_app::{
    Builder, FileFilter, FilePicker, OpenSpec, PickError, PickKind, PickText, Request, Response,
    Slice,
};
use serde::{Deserialize, Serialize};
use tokio::runtime::Handle;
use ts_rs::TS;

use crate::manager::Manager;
use crate::platform::MainThread;

pub use crate::driver::{IconDriver, NoopDriver};
pub use crate::picture::{
    APP_ICON_EXTENSIONS, MAX_BYTES, MAX_SIDE, STORED_SIZE, TRAY_SIZE, WINDOW_SIZE_LINUX,
    WINDOW_SIZE_WINDOWS, decode, default_png, encode, fit, prepare, square,
};
pub use crate::rpc::AppIconPick;
pub use image::RgbaImage;

pub const SLICE_KEY: &str = "app_icon.state";
pub const MEDIA_ROUTE: &str = "app_icon";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AppIconState {
    pub custom: bool,
    pub version: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IconRgba {
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppIconError {
    Empty,
    TooLarge,
    UnsupportedFormat,
    InvalidImage(String),
    Io(String),
    Pick(PickError),
}

impl fmt::Display for AppIconError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("picture is empty"),
            Self::TooLarge => f.write_str("picture exceeds maximum allowed size"),
            Self::UnsupportedFormat => f.write_str("unsupported picture format"),
            Self::InvalidImage(message) => write!(f, "invalid picture: {message}"),
            Self::Io(message) => write!(f, "app icon io error: {message}"),
            Self::Pick(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for AppIconError {}

enum Backend {
    System,
    Disabled,
    Custom(Box<dyn IconDriver>),
}

pub struct AppIconConfig {
    backend: Backend,
    main_thread: Option<MainThread>,
    xdg_data_dir: Option<PathBuf>,
    exe: Option<PathBuf>,
}

impl AppIconConfig {
    pub fn system() -> Self {
        Self {
            backend: Backend::System,
            main_thread: None,
            xdg_data_dir: None,
            exe: None,
        }
    }

    pub fn disabled() -> Self {
        Self {
            backend: Backend::Disabled,
            ..Self::system()
        }
    }

    pub fn custom(driver: Box<dyn IconDriver>) -> Self {
        Self {
            backend: Backend::Custom(driver),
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
}

impl Default for AppIconConfig {
    fn default() -> Self {
        Self::system()
    }
}

#[derive(Clone)]
pub struct AppIconHandle {
    manager: Arc<Manager>,
    slice: Slice<AppIconState>,
    runtime: Handle,
    picker: Arc<dyn FilePicker>,
}

impl AppIconHandle {
    pub fn state(&self) -> AppIconState {
        self.manager.state()
    }

    pub fn slice(&self) -> &Slice<AppIconState> {
        &self.slice
    }

    pub fn current_png(&self) -> Vec<u8> {
        self.manager.current_png()
    }

    pub fn icon_rgba(&self, size: u32) -> IconRgba {
        self.manager.icon_rgba(size)
    }

    pub fn tray_icon(&self) -> IconRgba {
        self.manager.icon_rgba(TRAY_SIZE)
    }

    pub async fn set_from_path(
        &self,
        path: impl AsRef<Path>,
    ) -> Result<AppIconState, AppIconError> {
        let manager = Arc::clone(&self.manager);
        let path = path.as_ref().to_path_buf();
        self.runtime
            .spawn_blocking(move || manager.set_from_path_blocking(&path))
            .await
            .map_err(|error| AppIconError::Io(error.to_string()))?
    }

    pub async fn pick(&self, text: PickText) -> Result<Option<AppIconState>, AppIconError> {
        let spec = OpenSpec {
            kind: PickKind::File,
            title: text.title,
            filter: Some(FileFilter::new(text.label, &APP_ICON_EXTENSIONS)),
            directory: None,
        };
        let paths = self.picker.open(spec).await.map_err(AppIconError::Pick)?;
        let Some(path) = paths.into_iter().next() else {
            return Ok(None);
        };
        self.set_from_path(path).await.map(Some)
    }

    pub async fn set_bytes(&self, bytes: Vec<u8>) -> Result<AppIconState, AppIconError> {
        let manager = Arc::clone(&self.manager);
        self.runtime
            .spawn_blocking(move || manager.set_bytes_blocking(&bytes))
            .await
            .map_err(|error| AppIconError::Io(error.to_string()))?
    }

    pub async fn reset(&self) -> Result<AppIconState, AppIconError> {
        let manager = Arc::clone(&self.manager);
        self.runtime
            .spawn_blocking(move || manager.reset_blocking())
            .await
            .map_err(|error| AppIconError::Io(error.to_string()))?
    }

    pub fn attach_window(&self, hwnd: isize) {
        self.manager.attach_window(hwnd);
    }
}

pub fn register(app: &mut Builder, config: AppIconConfig) -> AppIconHandle {
    let data_dir = app.config().data_dir.clone();
    let driver = match config.backend {
        Backend::System => platform::create_driver(
            data_dir.clone(),
            config.main_thread,
            config.xdg_data_dir,
            config.exe,
        ),
        Backend::Disabled => platform::noop_driver(),
        Backend::Custom(driver) => driver,
    };

    let slice = app.slice(
        SLICE_KEY,
        AppIconState {
            custom: false,
            version: 0,
        },
    );
    let manager = Arc::new(Manager::load(data_dir, driver, slice.clone()));
    let runtime = app.runtime().clone();

    if manager.state().custom {
        let restore_manager = Arc::clone(&manager);
        runtime.spawn_blocking(move || restore_manager.restore_blocking());
    }

    let handle = AppIconHandle {
        manager,
        slice,
        runtime,
        picker: app.ports().picker.clone(),
    };

    let route_handle = handle.clone();
    app.route(MEDIA_ROUTE, move |_, request| {
        let handle = route_handle.clone();
        async move { serve_media(&handle, &request) }
    });

    app.provide(handle.clone());
    rpc::register_methods(app);
    handle
}

fn serve_media(handle: &AppIconHandle, request: &Request) -> Response {
    match request.path.as_str() {
        "" | "current" | "current.png" => {
            Response::bytes("image/png", handle.current_png()).header("cache-control", "no-store")
        }
        _ => Response::new(404),
    }
}
