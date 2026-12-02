use std::path::PathBuf;

use sc_app::{App, Builder, OpenSpec, PickKind, PickText};
use sc_rpc::RpcError;
use tokio::sync::oneshot;

use crate::StorageHandle;
use crate::error::RelocateError;
use crate::types::{StorageLocationInfo, StoragePickResult, StorageRelocateArgs};
use crate::{relocate, target};

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("storage.info", info)
        .method("storage.pick_folder", pick_folder)
        .method("storage.relocate", relocate)
        .method("storage.open_folder", open_folder);
}

async fn info(app: App, _: ()) -> Result<StorageLocationInfo, RpcError> {
    Ok(app.state::<StorageHandle>().info())
}

async fn pick_folder(
    app: App,
    args: Option<PickText>,
) -> Result<Option<StoragePickResult>, RpcError> {
    let handle = app.state::<StorageHandle>().clone();
    let text = args.unwrap_or_default();
    let spec = OpenSpec {
        kind: PickKind::Folder,
        title: text.title,
        filter: None,
        directory: Some(handle.active_root().to_path_buf()),
    };
    let paths = app.ports().picker.open(spec).await?;
    Ok(paths.into_iter().next().map(|picked| StoragePickResult {
        target_path: target::root_for_pick(&picked).display().to_string(),
        picked: picked.display().to_string(),
    }))
}

async fn relocate(app: App, args: StorageRelocateArgs) -> Result<String, RpcError> {
    let handle = app.state::<StorageHandle>().clone();
    let guard = handle.try_begin_relocate().ok_or(RelocateError::Busy)?;
    let (tx, rx) = oneshot::channel();
    let worker = handle.clone();
    app.runtime().spawn_blocking(move || {
        let result = relocate_blocking(&worker, args.target, args.move_files);
        drop(guard);
        let _ = tx.send(result);
    });
    rx.await
        .unwrap_or(Err(RelocateError::Failed))
        .map(|root| root.display().to_string())
        .map_err(Into::into)
}

async fn open_folder(app: App, _: ()) -> Result<(), RpcError> {
    let handle = app.state::<StorageHandle>().clone();
    let path = handle.active_root().to_path_buf();
    let opener = handle.opener().clone();
    app.runtime()
        .spawn_blocking(move || opener.open_dir(&path))
        .await
        .map_err(|err| RpcError::internal(err.to_string()))?
        .map_err(Into::into)
}

fn relocate_blocking(
    handle: &StorageHandle,
    target: Option<String>,
    move_files: bool,
) -> Result<PathBuf, RelocateError> {
    let location = handle.location();
    let target_root = match target {
        Some(picked) => target::root_for_pick(&PathBuf::from(picked)),
        None => location.default_root().to_path_buf(),
    };
    let returns_to_active = target::same_path(&target_root, location.active_root());
    if returns_to_active && (location.is_unavailable() || location.has_pending()) {
        location
            .commit(&target_root)
            .map_err(|_| RelocateError::Failed)?;
        return Ok(target_root);
    }
    target::validate_target(location.active_root(), &target_root)?;
    let target_roots = target::prepare_target(&target_root)?;
    if move_files {
        relocate::copy_cache(&location.roots(), &target_roots, |progress| {
            handle.report_progress(progress);
        })?;
    }
    location
        .commit(&target_root)
        .map_err(|_| RelocateError::Failed)?;
    Ok(target_root)
}
