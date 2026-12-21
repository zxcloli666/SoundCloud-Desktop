use std::collections::HashMap;

use sc_api::{Api, Call};
use sc_app::{App, Builder};
use sc_pay::{
    ClientError, Pay, ShopCustomTagSubmission, SubmitCustomTagBody, TagShopPayload,
};
use sc_rpc::RpcError;
use serde::Serialize;

use super::shop_types::CustomTagSubmitArgs;
use super::{TagsSlices, UserTagView, normalize_user_id, read_tags_view};

pub(crate) fn register(builder: &mut Builder) {
    builder
        .method("ui.tags_shop_load", shop_load)
        .method("ui.tags_custom_submit", custom_submit)
        .method("ui.tags_refresh_me", refresh_me);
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

async fn refresh_me(app: App, _: ()) -> Result<(), RpcError> {
    refresh_current_user_tag(&app).await;
    Ok(())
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
