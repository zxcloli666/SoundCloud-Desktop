use async_trait::async_trait;
use sc_api::{Api, ApiError, Call};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::bundle::Bundle;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimRequest {
    pub actions: Vec<String>,
    pub limit: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClaimItem {
    pub id: String,
    pub generation: i64,
    pub action_type: String,
    pub target_urn: String,
    #[serde(default)]
    pub payload: Value,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientAuth {
    pub access_token: String,
    pub device_id: String,
    pub client_id: String,
    pub app_version: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClaimResponse {
    #[serde(default)]
    pub lease_id: Option<String>,
    #[serde(default)]
    pub items: Vec<ClaimItem>,
    #[serde(default)]
    pub auth: Option<ClientAuth>,
    #[serde(default)]
    pub retry_after_sec: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AckItem {
    pub id: String,
    pub generation: i64,
    pub status: String,
    #[serde(default)]
    pub code: Option<u16>,
    #[serde(default)]
    pub detail: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AckRequest {
    pub lease_id: String,
    pub results: Vec<AckItem>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AckResponse {
    #[serde(default)]
    pub accepted: u32,
}

#[derive(Clone, Debug, Deserialize)]
struct BundleEnvelope {
    bundle: Option<Bundle>,
}

#[derive(Debug, thiserror::Error)]
pub enum BackendError {
    #[error("api: {0}")]
    Api(String),
    #[error("encode: {0}")]
    Encode(String),
}

impl From<ApiError> for BackendError {
    fn from(error: ApiError) -> Self {
        Self::Api(error.to_string())
    }
}

#[async_trait]
pub trait BackendPort: Send + Sync {
    async fn fetch_bundle(
        &self,
        contract: i64,
        app_version: &str,
    ) -> Result<Option<Bundle>, BackendError>;

    async fn claim(&self, req: ClaimRequest) -> Result<ClaimResponse, BackendError>;

    async fn ack(&self, req: AckRequest) -> Result<AckResponse, BackendError>;
}

#[derive(Clone)]
pub struct ApiBackend {
    api: Api,
    bundle_path: String,
    claim_path: String,
    ack_path: String,
}

impl ApiBackend {
    pub fn new(api: Api) -> Self {
        Self {
            api,
            bundle_path: "/me/sync/client/bundle".to_owned(),
            claim_path: "/me/sync/client/claim".to_owned(),
            ack_path: "/me/sync/client/ack".to_owned(),
        }
    }
}

#[async_trait]
impl BackendPort for ApiBackend {
    async fn fetch_bundle(
        &self,
        contract: i64,
        app_version: &str,
    ) -> Result<Option<Bundle>, BackendError> {
        let call = Call::get(&self.bundle_path)
            .query("contract", contract)
            .query("app_version", app_version);
        let env: BundleEnvelope = self.api.call(call).await?;
        Ok(env.bundle)
    }

    async fn claim(&self, req: ClaimRequest) -> Result<ClaimResponse, BackendError> {
        let body =
            serde_json::to_string(&req).map_err(|error| BackendError::Encode(error.to_string()))?;
        let mut call = Call::post(&self.claim_path);
        call.headers
            .push(("content-type".to_owned(), "application/json".to_owned()));
        call.body = Some(body);
        Ok(self.api.call(call).await?)
    }

    async fn ack(&self, req: AckRequest) -> Result<AckResponse, BackendError> {
        let body =
            serde_json::to_string(&req).map_err(|error| BackendError::Encode(error.to_string()))?;
        let mut call = Call::post(&self.ack_path);
        call.headers
            .push(("content-type".to_owned(), "application/json".to_owned()));
        call.body = Some(body);
        Ok(self.api.call(call).await?)
    }
}
