use std::path::PathBuf;

use sc_app::PickError;

use crate::parent::{WindowRunner, resolve_parent};
use crate::platform::{build_dialog, start_dialog};
use crate::spec::DialogSpec;

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) async fn run(
    spec: DialogSpec,
    window: Option<WindowRunner>,
) -> Result<Vec<PathBuf>, PickError> {
    let parent = resolve_parent(window.as_ref()).await;
    let dialog = build_dialog(&spec, parent.as_ref());
    Ok(start_dialog(dialog, spec.mode).await)
}
