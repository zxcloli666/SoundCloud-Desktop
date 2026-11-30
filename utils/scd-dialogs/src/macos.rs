use std::path::PathBuf;
use std::time::Duration;

use tokio::sync::oneshot;

use crate::DialogError;
use crate::parent::WindowRunner;
use crate::platform::{build_dialog, start_dialog};
use crate::purpose::DialogSpec;

const START_TIMEOUT: Duration = Duration::from_secs(5);

pub(crate) async fn run(
    spec: DialogSpec,
    window: Option<WindowRunner>,
) -> Result<Vec<PathBuf>, DialogError> {
    let Some(runner) = window else {
        return Err(DialogError::Unavailable(
            "native file dialogs require a desktop window on macOS".into(),
        ));
    };
    let (tx, rx) = oneshot::channel();
    runner(Box::new(move |parent| {
        let Some(parent) = parent else {
            let _ = tx.send(Err(DialogError::Unavailable(
                "no desktop window is open for the macOS dialog".into(),
            )));
            return;
        };
        let dialog = build_dialog(&spec, Some(&parent));
        let future = start_dialog(dialog, spec.mode);
        let _ = tx.send(Ok(future));
    }))
    .map_err(DialogError::Unavailable)?;

    let future = tokio::time::timeout(START_TIMEOUT, rx)
        .await
        .map_err(|_| DialogError::Unavailable("macOS main thread did not answer".into()))?
        .map_err(|_| DialogError::Unavailable("macOS dialog start was dropped".into()))??;
    Ok(future.await)
}
