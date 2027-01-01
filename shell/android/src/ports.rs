use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use sc_app::{PickError, PortError, Window, WindowState};
use scd_dialogs::{DialogFuture, DialogMode, DialogRunner, DialogSpec};
use scd_opener::{OpenAction, OpenerError, Runner};

use crate::HostCommand;
use crate::jni_bridge::JniBridge;
use crate::picker::{PickOutcome, PickerGuard, PickerInbox};

const PICK_TIMEOUT: Duration = Duration::from_secs(120);

pub(crate) struct HostPaths {
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub log_dir: PathBuf,
    pub export_dir: PathBuf,
    pub version: String,
}

#[derive(Clone)]
pub(crate) struct HostControl {
    pub bridge: Arc<JniBridge>,
    pub flags: Arc<WindowFlags>,
    pub commands: mpsc::Sender<HostCommand>,
}

pub(crate) struct WindowFlags {
    visible: AtomicBool,
    focused: AtomicBool,
    fullscreen: AtomicBool,
}

impl Default for WindowFlags {
    fn default() -> Self {
        Self {
            visible: AtomicBool::new(false),
            focused: AtomicBool::new(false),
            fullscreen: AtomicBool::new(false),
        }
    }
}

impl WindowFlags {
    pub(crate) fn set_active(&self, visible: bool, focused: bool) {
        self.visible.store(visible, Ordering::Relaxed);
        self.focused.store(focused, Ordering::Relaxed);
    }

    pub(crate) fn set_fullscreen(&self, fullscreen: bool) {
        self.fullscreen.store(fullscreen, Ordering::Relaxed);
    }

    pub(crate) fn state(&self) -> WindowState {
        WindowState {
            visible: self.visible.load(Ordering::Relaxed),
            focused: self.focused.load(Ordering::Relaxed),
            fullscreen: self.fullscreen.load(Ordering::Relaxed),
        }
    }
}

pub(crate) struct AndroidWindow {
    control: HostControl,
}

impl AndroidWindow {
    pub(crate) fn new(control: HostControl) -> Self {
        Self { control }
    }

    fn action(&self, action: &str, fullscreen: bool) -> Result<(), PortError> {
        self.control
            .bridge
            .window_action(action, fullscreen)
            .map_err(PortError::new)
    }
}

impl Window for AndroidWindow {
    fn minimize(&self) -> Result<(), PortError> {
        self.action("minimize", false)
    }

    fn toggle_maximize(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn close(&self) -> Result<(), PortError> {
        self.action("close", false)
    }

    fn start_drag(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn set_fullscreen(&self, fullscreen: bool) -> Result<(), PortError> {
        self.control.flags.set_fullscreen(fullscreen);
        if let Err(error) = self.control.bridge.window_action("fullscreen", fullscreen) {
            self.control
                .bridge
                .native_log("warn", &format!("window fullscreen failed: {error}"));
        }
        let _ = self.control.commands.send(HostCommand::Refresh);
        Ok(())
    }

    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(self.control.flags.state().fullscreen)
    }
}

pub(crate) fn opener_runner(bridge: Arc<JniBridge>) -> Runner {
    Arc::new(move |action| match action {
        OpenAction::OpenUrl(url) => bridge.open_external_url(&url).map_err(OpenerError::Launch),
        OpenAction::Reveal(_) => Err(OpenerError::Unsupported(
            "revealing a file in a file manager is not available on Android yet".into(),
        )),
        OpenAction::OpenDir(_) => Err(OpenerError::Unsupported(
            "opening a folder in a file manager is not available on Android yet".into(),
        )),
    })
}

pub(crate) fn dialog_runner(control: HostControl, export_dir: PathBuf) -> DialogRunner {
    Arc::new(move |spec| match spec.mode {
        DialogMode::File | DialogMode::Files | DialogMode::Folder | DialogMode::Folders => {
            open_files(control.bridge.clone(), spec)
        }
        DialogMode::Save => {
            let export_dir = export_dir.clone();
            Box::pin(async move { save_export(&export_dir, &spec).map(|path| vec![path]) })
        }
    })
}

fn open_files(bridge: Arc<JniBridge>, spec: DialogSpec) -> DialogFuture {
    let (id, rx) = PickerInbox::global().register();
    let guard = PickerGuard::new(id);
    let mode = match spec.mode {
        DialogMode::Files => "files",
        DialogMode::Folder => "folder",
        DialogMode::Folders => "folders",
        DialogMode::File | DialogMode::Save => "file",
    };
    let title = spec.title.unwrap_or_default();
    let extensions = spec
        .filter
        .map(|filter| filter.extensions.join(","))
        .unwrap_or_default();
    match bridge.request_pick(id, mode, &title, &extensions) {
        Ok(true) => Box::pin(async move {
            let _guard = guard;
            match tokio::time::timeout(PICK_TIMEOUT, rx).await {
                Ok(Ok(PickOutcome::Paths(paths))) => Ok(paths),
                Ok(Ok(PickOutcome::Error(error))) => Err(PickError::Unavailable(error)),
                Ok(Err(_)) => Err(PickError::Unavailable(
                    "file picker was closed before returning a result".into(),
                )),
                Err(_) => Err(PickError::Unavailable(
                    "file picker timed out waiting for a result".into(),
                )),
            }
        }),
        Ok(false) => {
            drop(guard);
            Box::pin(async {
                Err(PickError::Unavailable(
                    "file picker is not available in the background".into(),
                ))
            })
        }
        Err(error) => {
            drop(guard);
            Box::pin(async move { Err(PickError::Unavailable(error)) })
        }
    }
}

fn save_export(export_dir: &Path, spec: &DialogSpec) -> Result<PathBuf, PickError> {
    std::fs::create_dir_all(export_dir)
        .map_err(|error| PickError::Unavailable(format!("export directory: {error}")))?;
    let requested = spec.file_name.as_deref().unwrap_or("soundcloud-export");
    let cleaned: String = requested
        .chars()
        .map(|ch| {
            if ch.is_control() || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
            {
                '_'
            } else {
                ch
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.').trim();
    let name = if trimmed.is_empty() {
        "soundcloud-export"
    } else {
        trimmed
    };
    let mut path = export_dir.join(name);
    if path.exists() {
        let stem = Path::new(name)
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or("export");
        let extension = Path::new(name).extension().and_then(|value| value.to_str());
        for index in 1..10_000 {
            let candidate = match extension {
                Some(extension) => format!("{stem} ({index}).{extension}"),
                None => format!("{stem} ({index})"),
            };
            let candidate = export_dir.join(candidate);
            if !candidate.exists() {
                path = candidate;
                break;
            }
        }
    }
    Ok(path)
}
