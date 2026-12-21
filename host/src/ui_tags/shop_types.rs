use sc_pay::{
    PayAltLink, PayCurrency, PayMethodId, PayOrderStatus, PayQrMatrix, ShopOrderResult,
    ShopProductKind,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub struct ShopCheckoutArgs {
    pub product_kind: ShopProductKind,
    pub product_ref: Option<String>,
    pub method: PayMethodId,
    pub idempotency_key: Option<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub struct ShopOrderArgs {
    pub order_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub struct ShopOrderView {
    pub order_id: String,
    pub status: PayOrderStatus,
    pub reason: Option<String>,
    pub method: PayMethodId,
    #[ts(type = "number")]
    pub amount_minor: i64,
    pub currency: PayCurrency,
    #[ts(type = "number | null")]
    pub expires_at: Option<i64>,
    pub pay_url: Option<String>,
    pub sbp_qr: Option<String>,
    pub qr_matrix: Option<PayQrMatrix>,
    pub alt_links: Vec<PayAltLink>,
    pub product_kind: ShopProductKind,
    pub product_ref: Option<String>,
    pub shop_result: Option<ShopOrderResult>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub struct CustomTagSubmitArgs {
    pub id: String,
    pub label: String,
    pub gradient: Option<String>,
    pub style: Option<String>,
}
