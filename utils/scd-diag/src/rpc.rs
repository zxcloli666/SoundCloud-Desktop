use std::fs::{self, OpenOptions};

use sc_app::{App, Builder};
use sc_diag_app::DiagHandle;
use sc_rpc::RpcError;
use scd_opener::OpenerHandle;

pub const NO_REPORT_CODE: &str = "no_report";

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("diag.open_log_dir", open_log_dir)
        .method("diag.reveal_log", reveal_log)
        .method("diag.reveal_report", reveal_report);
}

async fn open_log_dir(app: App, _: ()) -> Result<(), RpcError> {
    let diag = app.state::<DiagHandle>().clone();
    let opener = app.state::<OpenerHandle>().clone();
    let dir = diag.log_sink().dir().to_path_buf();
    let file = diag.log_sink().path().to_path_buf();
    tokio::task::spawn_blocking(move || {
        fs::create_dir_all(&dir)
            .map_err(|err| RpcError::internal(format!("failed to create app log dir: {err}")))?;
        if file.exists() {
            opener.reveal(&file)
        } else {
            opener.open_dir(&dir)
        }
        .map_err(Into::into)
    })
    .await
    .map_err(|err| RpcError::internal(err.to_string()))?
}

async fn reveal_log(app: App, _: ()) -> Result<(), RpcError> {
    let diag = app.state::<DiagHandle>().clone();
    let opener = app.state::<OpenerHandle>().clone();
    let dir = diag.log_sink().dir().to_path_buf();
    let file = diag.log_sink().path().to_path_buf();
    tokio::task::spawn_blocking(move || {
        fs::create_dir_all(&dir)
            .map_err(|err| RpcError::internal(format!("failed to create app log dir: {err}")))?;
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&file)
            .map_err(|err| RpcError::internal(format!("failed to open log file: {err}")))?;
        opener.reveal(&file).map_err(Into::into)
    })
    .await
    .map_err(|err| RpcError::internal(err.to_string()))?
}

async fn reveal_report(app: App, _: ()) -> Result<(), RpcError> {
    let diag = app.state::<DiagHandle>().clone();
    let opener = app.state::<OpenerHandle>().clone();
    let Some(path) = diag.last_saved_file() else {
        return Err(RpcError::new(NO_REPORT_CODE, "no saved diagnostic report"));
    };
    tokio::task::spawn_blocking(move || opener.reveal_trusted(&path).map_err(Into::into))
        .await
        .map_err(|err| RpcError::internal(err.to_string()))?
}
