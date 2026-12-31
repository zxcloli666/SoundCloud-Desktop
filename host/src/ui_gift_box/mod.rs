use sc_app::{App, Builder};
use sc_pay::{
    ClientError, GiftBoxCatalogPayload, GiftBoxCheckoutBody, GiftBoxClaimBody, GiftBoxClaimResult,
    GiftBoxInspectPayload, GiftBoxMineResponse, GiftBoxOrderView, Pay,
};
use sc_rpc::RpcError;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, Deserialize, Serialize, TS)]
pub struct GiftBoxTokenArgs {
    pub token: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS)]
pub struct GiftBoxOrderArgs {
    pub order_id: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS)]
pub struct GiftBoxClaimArgs {
    pub token: String,
    #[serde(default)]
    pub replacement_tag_sku_id: Option<String>,
}

pub(crate) fn register(builder: &mut Builder) {
    builder
        .method("ui.gift_box_catalog", catalog)
        .method("ui.gift_box_checkout", checkout)
        .method("ui.gift_box_order", order)
        .method("ui.gift_box_mine", mine)
        .method("ui.gift_box_inspect", inspect)
        .method("ui.gift_box_claim", claim);
}

fn client_err(err: ClientError) -> RpcError {
    let msg = match err {
        ClientError::Status {
            code: Some(code), ..
        } => code,
        ClientError::Status { status, .. } => format!("http {status}"),
        ClientError::Network(msg) => msg,
        ClientError::Shape => "invalid_response".into(),
        ClientError::Decode => "decode_error".into(),
    };
    RpcError::internal(msg)
}

async fn catalog(app: App, _: ()) -> Result<GiftBoxCatalogPayload, RpcError> {
    app.state::<Pay>()
        .client()
        .gift_box_catalog()
        .await
        .map_err(client_err)
}

async fn checkout(app: App, body: GiftBoxCheckoutBody) -> Result<GiftBoxOrderView, RpcError> {
    app.state::<Pay>()
        .client()
        .gift_box_checkout(&body)
        .await
        .map_err(client_err)
}

async fn order(app: App, args: GiftBoxOrderArgs) -> Result<GiftBoxOrderView, RpcError> {
    app.state::<Pay>()
        .client()
        .gift_box_order(&args.order_id)
        .await
        .map_err(client_err)
}

async fn mine(app: App, _: ()) -> Result<GiftBoxMineResponse, RpcError> {
    app.state::<Pay>()
        .client()
        .gift_box_mine()
        .await
        .map_err(client_err)
}

async fn inspect(app: App, args: GiftBoxTokenArgs) -> Result<GiftBoxInspectPayload, RpcError> {
    let key = extract_token_or_code(&args.token);
    app.state::<Pay>()
        .client()
        .gift_box_inspect(&key)
        .await
        .map_err(client_err)
}

async fn claim(app: App, args: GiftBoxClaimArgs) -> Result<GiftBoxClaimResult, RpcError> {
    let key = extract_token_or_code(&args.token);
    let body = GiftBoxClaimBody {
        replacement_tag_sku_id: args.replacement_tag_sku_id,
    };
    let res = app
        .state::<Pay>()
        .client()
        .gift_box_claim(&key, &body)
        .await
        .map_err(client_err)?;
    app.state::<Pay>().refresh_subscription().await;
    crate::ui_tags::shop::refresh_current_user_tag(&app).await;
    Ok(res)
}

fn extract_token_or_code(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(pos) = trimmed.rfind("/gift/") {
        let rest = &trimmed[pos + 6..];
        return rest
            .split(['?', '#', '/'])
            .next()
            .unwrap_or(trimmed)
            .trim()
            .to_string();
    }
    trimmed.to_string()
}
