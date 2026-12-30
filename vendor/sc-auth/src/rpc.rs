use sc_api::Api;
use sc_app::{App, Builder};
use sc_rpc::RpcError;
use sc_store::Store;
use serde::Deserialize;
use ts_rs::TS;

use crate::account::{
    ACCOUNT_SLICE_KEY, AccountView, ProfileEditView, UnlinkProviderArgs, UpdateProfileArgs,
    UploadMediaArgs,
};
use crate::auth::Auth;
use crate::recovery::RecoveryReason;
use crate::stored;
use crate::view::AuthSession;

pub const SLICE_KEY: &str = "auth.session";

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct SetSession {
    pub token: String,
}

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct AskRelogin {
    pub reason: RecoveryReason,
}

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct SetOauthActive {
    pub active: bool,
}

pub fn register(app: &mut Builder, store: &Store, api: &Api) -> Result<Auth, sc_store::Error> {
    let doc = stored::open(store, &app.config().data_dir)?;
    let slice = app.slice(SLICE_KEY, AuthSession::default());
    let account_slice = app.slice(ACCOUNT_SLICE_KEY, AccountView::default());
    let auth = Auth::new(
        api.clone(),
        doc,
        slice,
        account_slice,
        app.runtime().clone(),
    );
    auth.start();
    app.provide(auth.clone());
    app.method("auth.status", status)
        .method("auth.set_session", set_session)
        .method("auth.logout", logout)
        .method("auth.refresh_premium", refresh_premium)
        .method("auth.renew", renew)
        .method("auth.dismiss", dismiss)
        .method("auth.ask_relogin", ask_relogin)
        .method("auth.set_oauth_active", set_oauth_active)
        .method("auth.account_refresh", account_refresh)
        .method("auth.update_profile", update_profile)
        .method("auth.upload_avatar", upload_avatar)
        .method("auth.upload_banner", upload_banner)
        .method("auth.clear_banner", clear_banner)
        .method("auth.unlink_provider", unlink_provider)
        .method("auth.delete_account", delete_account);
    Ok(auth)
}

async fn status(app: App, _: ()) -> Result<AuthSession, RpcError> {
    let auth = app.state::<Auth>();
    auth.ensure_user();
    Ok(auth.session())
}

async fn set_session(app: App, args: SetSession) -> Result<(), RpcError> {
    app.state::<Auth>().set_session(&args.token).await
}

async fn logout(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<Auth>().logout().await;
    Ok(())
}

async fn refresh_premium(app: App, _: ()) -> Result<bool, RpcError> {
    Ok(app.state::<Auth>().refresh_premium().await)
}

async fn renew(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<Auth>().renew().await;
    Ok(())
}

async fn dismiss(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<Auth>().dismiss();
    Ok(())
}

async fn ask_relogin(app: App, args: AskRelogin) -> Result<(), RpcError> {
    app.state::<Auth>().ask_relogin(args.reason);
    Ok(())
}

async fn set_oauth_active(app: App, args: SetOauthActive) -> Result<(), RpcError> {
    app.state::<Auth>().set_oauth_active(args.active);
    Ok(())
}

async fn account_refresh(app: App, _: ()) -> Result<AccountView, RpcError> {
    app.state::<Auth>().refresh_account().await
}

async fn update_profile(app: App, args: UpdateProfileArgs) -> Result<ProfileEditView, RpcError> {
    app.state::<Auth>().update_profile(args).await
}

async fn upload_avatar(app: App, args: UploadMediaArgs) -> Result<ProfileEditView, RpcError> {
    app.state::<Auth>().upload_avatar(&args.data_base64).await
}

async fn upload_banner(app: App, args: UploadMediaArgs) -> Result<ProfileEditView, RpcError> {
    app.state::<Auth>().upload_banner(&args.data_base64).await
}

async fn clear_banner(app: App, _: ()) -> Result<ProfileEditView, RpcError> {
    app.state::<Auth>().clear_banner().await
}

async fn unlink_provider(app: App, args: UnlinkProviderArgs) -> Result<(), RpcError> {
    app.state::<Auth>().unlink_provider(&args.provider).await
}

async fn delete_account(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<Auth>().delete_account().await
}
