use std::collections::HashMap;

use sc_api::{Api, Call};
use sc_app::{App, Builder};
use sc_pay::{
    ClientError, Pay, PayAltLink, PayCurrency, PayMethodId, PayOrderStatus, PayQrMatrix,
    ShopCheckoutBody, ShopCustomTagSubmission, ShopOrderResult, ShopProductKind,
    SubmitCustomTagBody, TagShopPayload, qr_matrix,
};
use sc_rpc::RpcError;
use serde::{Deserialize, Serialize};

use super::shop_types::{CustomTagSubmitArgs, ShopCheckoutArgs, ShopOrderArgs, ShopOrderView};
use super::{TagsSlices, UserTagView, normalize_user_id, read_tags_view};

const SHOP_TIMEOUT_MS: u64 = 15_000;
const SHOP_POLL_MS: u64 = 12_000;

#[derive(Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum ShopActionWire {
    Qr {
        qr: String,
        url: Option<String>,
    },
    Open {
        url: String,
        #[serde(default)]
        alt: Vec<PayAltLink>,
    },
    Wait,
    Confirm {
        url: String,
    },
    Run,
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Deserialize)]
pub(crate) struct ShopOrderWire {
    pub order_id: String,
    pub status: PayOrderStatus,
    pub reason: Option<String>,
    pub method: PayMethodId,
    pub amount_minor: i64,
    pub currency: PayCurrency,
    #[serde(default)]
    pub expires_at: Option<i64>,
    pub action: Option<ShopActionWire>,
    pub product_kind: ShopProductKind,
    #[serde(default)]
    pub product_ref: Option<String>,
    #[serde(default)]
    pub shop_result: Option<ShopOrderResult>,
}

pub(crate) fn register(builder: &mut Builder) {
    builder
        .method("ui.tags_shop_load", shop_load)
        .method("ui.tags_shop_checkout", shop_checkout)
        .method("ui.tags_shop_order", shop_order)
        .method("ui.tags_custom_submit", custom_submit);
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

async fn shop_load(app: App, _: ()) -> Result<TagShopPayload, RpcError> {
    app.state::<Pay>()
        .client()
        .tag_shop()
        .await
        .map_err(client_err)
}

async fn shop_checkout(app: App, args: ShopCheckoutArgs) -> Result<ShopOrderView, RpcError> {
    let body = ShopCheckoutBody {
        product_kind: args.product_kind,
        product_ref: args.product_ref,
        method: args.method,
        idempotency_key: args.idempotency_key,
    };
    let bytes = serde_json::to_vec(&body).map_err(|_| RpcError::internal("encode_error"))?;
    let payload: ShopOrderWire = app
        .state::<Pay>()
        .client()
        .request(
            "POST",
            "/api/shop/checkout",
            Some(bytes),
            false,
            SHOP_TIMEOUT_MS,
        )
        .await
        .map_err(client_err)?;
    Ok(to_order_view(payload))
}

async fn shop_order(app: App, args: ShopOrderArgs) -> Result<ShopOrderView, RpcError> {
    let path = format!("/api/shop/orders/{}", encode_segment(&args.order_id));
    let payload: ShopOrderWire = app
        .state::<Pay>()
        .client()
        .request("GET", &path, None, false, SHOP_POLL_MS)
        .await
        .map_err(client_err)?;
    let view = to_order_view(payload);
    if view.status == PayOrderStatus::Granted {
        refresh_current_user_tag(&app).await;
    }
    Ok(view)
}

async fn custom_submit(
    app: App,
    args: CustomTagSubmitArgs,
) -> Result<ShopCustomTagSubmission, RpcError> {
    let body = SubmitCustomTagBody {
        label: args.label,
        gradient: args.gradient,
        style: args.style,
    };
    app.state::<Pay>()
        .client()
        .submit_custom_tag(&args.id, &body)
        .await
        .map_err(client_err)
}

fn encode_segment(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for byte in raw.as_bytes() {
        let keep = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~');
        if keep {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{:02X}", byte));
        }
    }
    out
}

#[derive(Serialize)]
struct BatchBody<'a> {
    urns: &'a [String],
}

async fn refresh_current_user_tag(app: &App) {
    let Some(urn) = app.store().get(sc_auth::SLICE_KEY).and_then(|msg| {
        msg.value
            .get("urn")
            .and_then(|v| v.as_str())
            .map(str::to_owned)
    }) else {
        return;
    };
    let id = normalize_user_id(&urn);
    if id.is_empty() {
        return;
    }
    let api = app.state::<Api>();
    let slices = app.state::<TagsSlices>();
    let body = BatchBody {
        urns: std::slice::from_ref(&id),
    };
    let Ok(fetched) = api
        .call::<HashMap<String, UserTagView>>(Call::post("/users/tags").json(&body).quiet())
        .await
    else {
        return;
    };
    let mut next = read_tags_view(app.store());
    if let Some((_, tag)) = fetched.into_iter().next() {
        next.tags.insert(id, tag);
    } else {
        next.tags.remove(&id);
    }
    slices.tags.set(next);
}

fn extract_action(
    action: Option<ShopActionWire>,
) -> (
    Option<String>,
    Option<String>,
    Option<PayQrMatrix>,
    Vec<PayAltLink>,
) {
    match action {
        Some(ShopActionWire::Qr { qr, url }) => {
            let matrix = qr_matrix(&qr);
            (url, Some(qr), matrix, Vec::new())
        }
        Some(ShopActionWire::Open { url, alt }) => (Some(url), None, None, alt),
        Some(ShopActionWire::Confirm { url }) => (Some(url), None, None, Vec::new()),
        Some(ShopActionWire::Wait | ShopActionWire::Run | ShopActionWire::Unknown) | None => {
            (None, None, None, Vec::new())
        }
    }
}

pub(crate) fn to_order_view(payload: ShopOrderWire) -> ShopOrderView {
    let (pay_url, sbp_qr, qr_matrix, alt_links) = extract_action(payload.action);
    ShopOrderView {
        order_id: payload.order_id,
        status: payload.status,
        reason: payload.reason,
        method: payload.method,
        amount_minor: payload.amount_minor,
        currency: payload.currency,
        expires_at: payload.expires_at,
        pay_url,
        sbp_qr,
        qr_matrix,
        alt_links,
        product_kind: payload.product_kind,
        product_ref: payload.product_ref,
        shop_result: payload.shop_result,
    }
}

#[cfg(test)]
mod tests {
    use sc_pay::{
        PayAltKind, PayAltLink, PayCurrency, PayMethodId, PayOrderStatus, ShopProductKind,
    };

    use super::{ShopActionWire, ShopOrderWire, to_order_view};

    fn sample_payload(action: Option<ShopActionWire>) -> ShopOrderWire {
        ShopOrderWire {
            order_id: "ord_1".into(),
            status: PayOrderStatus::Pending,
            reason: None,
            method: PayMethodId::Sbp,
            amount_minor: 19900,
            currency: PayCurrency::RUB,
            expires_at: Some(1700000000),
            action,
            product_kind: ShopProductKind::TagSku,
            product_ref: Some("neon".into()),
            shop_result: None,
        }
    }

    #[test]
    fn converts_qr_action_to_order_view() {
        let view = to_order_view(sample_payload(Some(ShopActionWire::Qr {
            qr: "https://qr.nspk.ru/test".into(),
            url: Some("https://pay.example/qr".into()),
        })));
        assert_eq!(view.pay_url.as_deref(), Some("https://pay.example/qr"));
        assert_eq!(view.sbp_qr.as_deref(), Some("https://qr.nspk.ru/test"));
        assert!(view.qr_matrix.is_some());
        assert!(view.alt_links.is_empty());
    }

    #[test]
    fn converts_open_action_to_order_view() {
        let view = to_order_view(sample_payload(Some(ShopActionWire::Open {
            url: "https://pay.example/checkout".into(),
            alt: vec![PayAltLink {
                kind: PayAltKind::Web,
                url: "https://pay.example/mir".into(),
            }],
        })));
        assert_eq!(
            view.pay_url.as_deref(),
            Some("https://pay.example/checkout")
        );
        assert!(view.sbp_qr.is_none());
        assert!(view.qr_matrix.is_none());
        assert_eq!(view.alt_links.len(), 1);
    }
}
