use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;

use rfd::{AsyncFileDialog, FileHandle};

use crate::DialogError;
use crate::parent::{RawParent, WindowRunner};
use crate::purpose::{DialogMode, DialogSpec};

pub(crate) fn build_dialog(spec: &DialogSpec, parent: Option<&RawParent>) -> AsyncFileDialog {
    let mut dialog = AsyncFileDialog::new();
    if let Some(title) = &spec.title {
        dialog = dialog.set_title(title);
    }
    if let Some(directory) = &spec.directory
        && directory.is_dir()
    {
        dialog = dialog.set_directory(directory);
    }
    if let Some(file_name) = &spec.file_name {
        dialog = dialog.set_file_name(file_name);
    }
    if let Some(filter) = &spec.filter {
        dialog = dialog.add_filter(&filter.label, &filter.extensions);
    }
    if let Some(parent) = parent {
        dialog = dialog.set_parent(parent);
    }
    dialog
}

pub(crate) fn start_dialog(
    dialog: AsyncFileDialog,
    mode: DialogMode,
) -> Pin<Box<dyn Future<Output = Vec<PathBuf>> + Send>> {
    match mode {
        DialogMode::File => {
            let fut = dialog.pick_file();
            Box::pin(async move { single(fut.await) })
        }
        DialogMode::Files => {
            let fut = dialog.pick_files();
            Box::pin(async move { many(fut.await) })
        }
        DialogMode::Folder => {
            let fut = dialog.pick_folder();
            Box::pin(async move { single(fut.await) })
        }
        DialogMode::Folders => {
            let fut = dialog.pick_folders();
            Box::pin(async move { many(fut.await) })
        }
        DialogMode::Save => {
            let fut = dialog.save_file();
            Box::pin(async move { single(fut.await) })
        }
    }
}

pub(crate) async fn run_native(
    spec: DialogSpec,
    window: Option<WindowRunner>,
) -> Result<Vec<PathBuf>, DialogError> {
    #[cfg(target_os = "macos")]
    {
        crate::macos::run(spec, window).await
    }
    #[cfg(target_os = "linux")]
    {
        crate::linux::run(spec, window).await
    }
    #[cfg(target_os = "windows")]
    {
        crate::windows::run(spec, window).await
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _ = (spec, window);
        Err(DialogError::Unavailable(
            "native file dialogs are not supported on this platform".into(),
        ))
    }
}

fn single(handle: Option<FileHandle>) -> Vec<PathBuf> {
    handle
        .into_iter()
        .map(|item| item.path().to_path_buf())
        .collect()
}

fn many(handles: Option<Vec<FileHandle>>) -> Vec<PathBuf> {
    handles
        .unwrap_or_default()
        .into_iter()
        .map(|item| item.path().to_path_buf())
        .collect()
}
