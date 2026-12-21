use std::path::PathBuf;

use sc_app::{App, Builder};
use sc_rpc::RpcError;
use serde::Deserialize;
use ts_rs::TS;

use crate::{OpenerHandle, SettingsPage};

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OpenerPathArgs {
    pub path: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OpenerOfferArgs {
    pub url: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OpenerAnswerArgs {
    pub open: bool,
}

#[derive(Debug, Clone, Copy, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OpenerSettingsArgs {
    pub page: SettingsPage,
}

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("opener.reveal", reveal)
        .method("opener.open_dir", open_dir)
        .method("opener.open_settings", open_settings)
        .method("opener.offer", offer)
        .method("opener.answer", answer);
}

async fn reveal(app: App, args: OpenerPathArgs) -> Result<(), RpcError> {
    let handle = app.state::<OpenerHandle>().clone();
    let path = PathBuf::from(args.path);
    tokio::task::spawn_blocking(move || handle.reveal(&path))
        .await
        .map_err(|err| RpcError::internal(err.to_string()))?
        .map_err(Into::into)
}

async fn open_dir(app: App, args: OpenerPathArgs) -> Result<(), RpcError> {
    let handle = app.state::<OpenerHandle>().clone();
    let path = PathBuf::from(args.path);
    tokio::task::spawn_blocking(move || handle.open_dir(&path))
        .await
        .map_err(|err| RpcError::internal(err.to_string()))?
        .map_err(Into::into)
}

async fn open_settings(app: App, args: OpenerSettingsArgs) -> Result<(), RpcError> {
    let handle = app.state::<OpenerHandle>().clone();
    tokio::task::spawn_blocking(move || handle.open_settings(args.page))
        .await
        .map_err(|err| RpcError::internal(err.to_string()))?
        .map_err(Into::into)
}

async fn offer(app: App, args: OpenerOfferArgs) -> Result<bool, RpcError> {
    let handle = app.state::<OpenerHandle>().clone();
    Ok(handle.offer_url(&args.url))
}

async fn answer(app: App, args: OpenerAnswerArgs) -> Result<(), RpcError> {
    let handle = app.state::<OpenerHandle>().clone();
    tokio::task::spawn_blocking(move || handle.answer(args.open))
        .await
        .map_err(|err| RpcError::internal(err.to_string()))?
        .map_err(Into::into)
}
