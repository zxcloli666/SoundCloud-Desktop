pub mod types;

use std::collections::{BTreeMap, HashMap};

use sc_api::{Api, Call};
use sc_app::{App, Builder, Slice};
use sc_rpc::RpcError;
use serde::Serialize;
use tokio::task::AbortHandle;

pub use types::{
    CustomFontDeleteArgs, CustomFontMetaView, CustomFontUploadArgs, NickStyleSaveArgs,
    NickStyleView, NickStylesFetchArgs, NickStylesView, UI_NICK_STYLES_KEY,
};

#[derive(Clone)]
pub struct NickStylesSlices {
    pub styles: Slice<NickStylesView>,
}

pub fn register(builder: &mut Builder) -> NickStylesSlices {
    let styles = builder.slice(
        UI_NICK_STYLES_KEY,
        NickStylesView {
            styles: BTreeMap::new(),
        },
    );
    let slices = NickStylesSlices { styles };
    builder.provide(slices.clone());
    builder
        .method("ui.nick_styles_fetch", fetch_nick_styles)
        .method("ui.nick_style_save", save_nick_style)
        .method("ui.nick_style_reset", reset_nick_style)
        .method("ui.nick_fonts_list", list_my_fonts)
        .method("ui.nick_font_upload", upload_my_font)
        .method("ui.nick_font_delete", delete_my_font);
    slices
}

pub fn bind(_app: &App, _slices: NickStylesSlices) -> AbortHandle {
    tokio::spawn(async {}).abort_handle()
}

fn normalize_user_id(urn: &str) -> String {
    urn.rsplit(':').next().unwrap_or(urn).trim().to_string()
}

fn resolve_font_url(api: &Api, view: &mut NickStyleView) {
    if let Some(rel) = view.font_url.as_deref()
        && rel.starts_with('/')
    {
        let base = api.base_for(rel);
        let base = base.trim_end_matches('/');
        view.font_url = Some(format!("{base}{rel}"));
    }
}

#[derive(Serialize)]
struct BatchBody<'a> {
    urns: &'a [String],
}

async fn fetch_nick_styles(app: App, args: NickStylesFetchArgs) -> Result<bool, RpcError> {
    let api = app.state::<Api>();
    let slices = app.state::<NickStylesSlices>();
    let current = read_styles_view(app.store());
    let missing: Vec<String> = args
        .urns
        .iter()
        .map(|u| normalize_user_id(u))
        .filter(|id| !id.is_empty() && !current.styles.contains_key(id))
        .take(100)
        .collect();
    if missing.is_empty() {
        return Ok(true);
    }

    let body = BatchBody { urns: &missing };
    let Ok(fetched) = api
        .call::<HashMap<String, NickStyleView>>(
            Call::post("/users/nick-styles").json(&body).quiet(),
        )
        .await
    else {
        return Ok(false);
    };

    let mut next = read_styles_view(app.store());
    for (urn, mut style) in fetched {
        resolve_font_url(api, &mut style);
        next.styles.insert(normalize_user_id(&urn), style);
    }
    slices.styles.set(next);
    Ok(true)
}

#[derive(Serialize)]
struct ApiUpsertBody<'a> {
    font_kind: &'a str,
    font_id: Option<&'a str>,
    gradient_colors: &'a [String],
    gradient_angle: i16,
    gradient_speed: i16,
    glow_color: Option<&'a str>,
    glow_intensity: i16,
}

async fn save_nick_style(app: App, args: NickStyleSaveArgs) -> Result<NickStyleView, RpcError> {
    let api = app.state::<Api>();
    let slices = app.state::<NickStylesSlices>();
    let body = ApiUpsertBody {
        font_kind: &args.font_kind,
        font_id: args.font_id.as_deref(),
        gradient_colors: &args.gradient_colors,
        gradient_angle: args.gradient_angle,
        gradient_speed: args.gradient_speed,
        glow_color: args.glow_color.as_deref(),
        glow_intensity: args.glow_intensity,
    };
    let mut saved = api
        .call::<NickStyleView>(Call::put("/me/nick-style").json(&body))
        .await
        .map_err(|e| RpcError::internal(e.to_string()))?;
    resolve_font_url(api, &mut saved);

    let mut next = read_styles_view(app.store());
    next.styles
        .insert(normalize_user_id(&saved.user_urn), saved.clone());
    slices.styles.set(next);
    Ok(saved)
}

async fn reset_nick_style(app: App, _: ()) -> Result<bool, RpcError> {
    let api = app.state::<Api>();
    let slices = app.state::<NickStylesSlices>();
    api.call::<serde_json::Value>(Call::delete("/me/nick-style"))
        .await
        .map_err(|e| RpcError::internal(e.to_string()))?;

    if let Some(urn) = app.store().get(sc_auth::SLICE_KEY).and_then(|msg| {
        msg.value
            .get("urn")
            .and_then(|v| v.as_str())
            .map(str::to_owned)
    }) {
        let mut next = read_styles_view(app.store());
        next.styles.remove(&normalize_user_id(&urn));
        slices.styles.set(next);
    }
    Ok(true)
}

async fn list_my_fonts(app: App, _: ()) -> Result<Vec<CustomFontMetaView>, RpcError> {
    let api = app.state::<Api>();
    api.call::<Vec<CustomFontMetaView>>(Call::get("/me/fonts").quiet())
        .await
        .map_err(|e| RpcError::internal(e.to_string()))
}

#[derive(Serialize)]
struct ApiUploadFontBody<'a> {
    name: &'a str,
    data_base64: &'a str,
}

async fn upload_my_font(
    app: App,
    args: CustomFontUploadArgs,
) -> Result<CustomFontMetaView, RpcError> {
    let api = app.state::<Api>();
    let body = ApiUploadFontBody {
        name: &args.name,
        data_base64: &args.data_base64,
    };
    api.call::<CustomFontMetaView>(Call::post("/me/fonts").json(&body))
        .await
        .map_err(|e| RpcError::internal(e.to_string()))
}

async fn delete_my_font(app: App, args: CustomFontDeleteArgs) -> Result<bool, RpcError> {
    let api = app.state::<Api>();
    let id = args.id.trim();
    if id.is_empty() {
        return Err(RpcError::new("invalid_params", "Missing font id"));
    }
    api.call::<serde_json::Value>(Call::delete(format!("/me/fonts/{id}")))
        .await
        .map_err(|e| RpcError::internal(e.to_string()))?;
    Ok(true)
}

fn read_styles_view(store: &sc_app::Store) -> NickStylesView {
    store
        .get(UI_NICK_STYLES_KEY)
        .and_then(|msg| serde_json::from_value((*msg.value).clone()).ok())
        .unwrap_or_else(|| NickStylesView {
            styles: BTreeMap::new(),
        })
}
