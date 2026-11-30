use std::path::PathBuf;

use crate::DialogError;
use crate::parent::{WindowRunner, resolve_parent};
use crate::platform::{build_dialog, start_dialog};
use crate::purpose::DialogSpec;

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) async fn run(
    spec: DialogSpec,
    window: Option<WindowRunner>,
) -> Result<Vec<PathBuf>, DialogError> {
    let parent = resolve_parent(window.as_ref()).await;
    let dialog = build_dialog(&spec, parent.as_ref());
    Ok(start_dialog(dialog, spec.mode).await)
}
