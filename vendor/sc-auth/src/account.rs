use sc_api::Call;
use sc_rpc::RpcError;
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::auth::Auth;

pub const ACCOUNT_SLICE_KEY: &str = "auth.account";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LinkedProviderView {
    pub provider: String,
    pub display_name: Option<String>,
    pub username: Option<String>,
    pub linked_at: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct AccountView {
    pub loaded: bool,
    pub owner_user_id: String,
    pub urn: String,
    pub is_native: bool,
    pub username: String,
    pub handle: Option<String>,
    pub avatar_url: Option<String>,
    pub banner_url: Option<String>,
    pub sc_connected: bool,
    pub sc_user_id: Option<String>,
    pub sc_username: Option<String>,
    pub has_mobile_access: bool,
    pub providers: Vec<LinkedProviderView>,
    pub enabled_providers: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct UpdateProfileArgs {
    pub username: Option<String>,
    pub handle: Option<String>,
}

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct UploadMediaArgs {
    pub data_base64: String,
}

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct UnlinkProviderArgs {
    pub provider: String,
}

#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ProfileEditView {
    pub username: Option<String>,
    pub handle: Option<String>,
    pub avatar_url: Option<String>,
    pub banner_url: Option<String>,
    pub synced_to_soundcloud: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireProvider {
    provider: String,
    display_name: Option<String>,
    username: Option<String>,
    linked_at: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireAccount {
    owner_user_id: String,
    urn: String,
    is_native: bool,
    username: String,
    handle: Option<String>,
    avatar_url: Option<String>,
    banner_url: Option<String>,
    sc_connected: bool,
    sc_user_id: Option<String>,
    sc_username: Option<String>,
    has_mobile_access: bool,
    providers: Vec<WireProvider>,
    enabled_providers: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireProfileEdit {
    username: Option<String>,
    handle: Option<String>,
    avatar_url: Option<String>,
    banner_url: Option<String>,
    synced_to_soundcloud: bool,
}

impl Auth {
    pub async fn refresh_account(&self) -> Result<AccountView, RpcError> {
        if !self.logged_in() {
            let empty = AccountView::default();
            self.publish_account(empty.clone());
            return Ok(empty);
        }
        let wire = self
            .0
            .api
            .call::<WireAccount>(Call::get("/me/account").quiet())
            .await
            .map_err(|error| RpcError::new("account_fetch_failed", error.to_string()))?;
        let view = AccountView {
            loaded: true,
            owner_user_id: wire.owner_user_id,
            urn: wire.urn,
            is_native: wire.is_native,
            username: wire.username,
            handle: wire.handle,
            avatar_url: wire.avatar_url,
            banner_url: wire.banner_url,
            sc_connected: wire.sc_connected,
            sc_user_id: wire.sc_user_id,
            sc_username: wire.sc_username,
            has_mobile_access: wire.has_mobile_access,
            providers: wire
                .providers
                .into_iter()
                .map(|p| LinkedProviderView {
                    provider: p.provider,
                    display_name: p.display_name,
                    username: p.username,
                    linked_at: p.linked_at,
                })
                .collect(),
            enabled_providers: wire.enabled_providers,
        };
        self.publish_account(view.clone());
        Ok(view)
    }

    pub async fn update_profile(
        &self,
        args: UpdateProfileArgs,
    ) -> Result<ProfileEditView, RpcError> {
        let body = serde_json::json!({
            "username": args.username,
            "handle": args.handle,
        });
        let wire = self
            .0
            .api
            .call::<WireProfileEdit>(Call::patch("/me/profile").json(&body))
            .await
            .map_err(|error| RpcError::new("profile_update_failed", error.to_string()))?;
        let _ = self.refresh_account().await;
        self.reload_user();
        Ok(to_profile_edit(wire))
    }

    pub async fn upload_avatar(&self, data_base64: &str) -> Result<ProfileEditView, RpcError> {
        let body = serde_json::json!({ "dataBase64": data_base64 });
        let wire = self
            .0
            .api
            .call::<WireProfileEdit>(Call::put("/me/avatar").json(&body))
            .await
            .map_err(|error| RpcError::new("avatar_upload_failed", error.to_string()))?;
        let _ = self.refresh_account().await;
        self.reload_user();
        Ok(to_profile_edit(wire))
    }

    pub async fn upload_banner(&self, data_base64: &str) -> Result<ProfileEditView, RpcError> {
        let body = serde_json::json!({ "dataBase64": data_base64 });
        let wire = self
            .0
            .api
            .call::<WireProfileEdit>(Call::put("/me/banner").json(&body))
            .await
            .map_err(|error| RpcError::new("banner_upload_failed", error.to_string()))?;
        let _ = self.refresh_account().await;
        self.reload_user();
        Ok(to_profile_edit(wire))
    }

    pub async fn clear_banner(&self) -> Result<ProfileEditView, RpcError> {
        let wire = self
            .0
            .api
            .call::<WireProfileEdit>(Call::delete("/me/banner"))
            .await
            .map_err(|error| RpcError::new("banner_clear_failed", error.to_string()))?;
        let _ = self.refresh_account().await;
        self.reload_user();
        Ok(to_profile_edit(wire))
    }

    pub async fn unlink_provider(&self, provider: &str) -> Result<(), RpcError> {
        let path = format!("/me/account/providers/{provider}");
        let _ = self
            .0
            .api
            .call::<serde_json::Value>(Call::delete(path))
            .await
            .map_err(|error| RpcError::new("provider_unlink_failed", error.to_string()))?;
        let _ = self.refresh_account().await;
        Ok(())
    }

    pub async fn delete_account(&self) -> Result<(), RpcError> {
        let _ = self
            .0
            .api
            .call::<IgnoredAny>(Call::delete("/me/account"))
            .await
            .map_err(|error| RpcError::new("account_delete_failed", error.to_string()))?;
        self.clear_session().await?;
        Ok(())
    }
}

fn to_profile_edit(wire: WireProfileEdit) -> ProfileEditView {
    ProfileEditView {
        username: wire.username,
        handle: wire.handle,
        avatar_url: wire.avatar_url,
        banner_url: wire.banner_url,
        synced_to_soundcloud: wire.synced_to_soundcloud,
    }
}
