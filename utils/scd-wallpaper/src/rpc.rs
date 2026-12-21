use sc_app::{App, Builder, PickText};
use sc_rpc::RpcError;
use serde::Deserialize;
use ts_rs::TS;

use crate::types::{
    WallpaperCategory, WallpaperItem, WallpaperSearchQuery, WallpaperSearchState, WallpaperSource,
    WallpaperState,
};
use crate::{WallpaperError, WallpaperHandle};

#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct WallpaperPickArgs {
    #[serde(default)]
    #[ts(optional)]
    pub dialog: Option<PickText>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct WallpaperDownloadArgs {
    pub url: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct WallpaperNameArgs {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct WallpaperRotationArgs {
    pub enabled: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct WallpaperDesktopArgs {
    pub enabled: bool,
}

#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct WallpaperSearchArgs {
    #[serde(default)]
    pub source: WallpaperSource,
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    #[ts(optional)]
    pub category: Option<WallpaperCategory>,
    #[serde(default)]
    #[ts(optional)]
    pub color: Option<String>,
    #[serde(default)]
    pub adult: bool,
    #[serde(default)]
    #[ts(optional)]
    pub cursor: Option<String>,
    #[serde(default)]
    pub append: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct WallpaperApiKeyArgs {
    #[serde(alias = "apiKey")]
    pub api_key: String,
}

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("wallpaper.pick", pick)
        .method("wallpaper.download", download)
        .method("wallpaper.delete", delete)
        .method("wallpaper.select", select)
        .method("wallpaper.clear", clear)
        .method("wallpaper.toggle_rotation_item", toggle_rotation_item)
        .method("wallpaper.set_rotation", set_rotation)
        .method("wallpaper.next", next)
        .method("wallpaper.follow_desktop", follow_desktop)
        .method("wallpaper.probe_desktop", probe_desktop)
        .method("wallpaper.search", search)
        .method("wallpaper.set_api_key", set_api_key);
}

async fn pick(app: App, args: WallpaperPickArgs) -> Result<Option<WallpaperItem>, RpcError> {
    app.state::<WallpaperHandle>()
        .pick(args.dialog.unwrap_or_default())
        .await
        .map_err(RpcError::from)
}

async fn download(app: App, args: WallpaperDownloadArgs) -> Result<WallpaperItem, RpcError> {
    app.state::<WallpaperHandle>()
        .download(&args.url)
        .await
        .map_err(RpcError::from)
}

async fn delete(app: App, args: WallpaperNameArgs) -> Result<WallpaperState, RpcError> {
    app.state::<WallpaperHandle>()
        .delete(&args.name)
        .await
        .map_err(RpcError::from)
}

async fn select(app: App, args: WallpaperNameArgs) -> Result<WallpaperState, RpcError> {
    app.state::<WallpaperHandle>()
        .select(&args.name)
        .map_err(RpcError::from)
}

async fn clear(app: App, _: ()) -> Result<WallpaperState, RpcError> {
    Ok(app.state::<WallpaperHandle>().clear())
}

async fn toggle_rotation_item(
    app: App,
    args: WallpaperNameArgs,
) -> Result<WallpaperState, RpcError> {
    app.state::<WallpaperHandle>()
        .toggle_rotation_item(&args.name)
        .map_err(RpcError::from)
}

async fn set_rotation(app: App, args: WallpaperRotationArgs) -> Result<WallpaperState, RpcError> {
    Ok(app.state::<WallpaperHandle>().set_rotation(args.enabled))
}

async fn next(app: App, _: ()) -> Result<WallpaperState, RpcError> {
    Ok(app.state::<WallpaperHandle>().advance_slideshow())
}

async fn follow_desktop(app: App, args: WallpaperDesktopArgs) -> Result<WallpaperState, RpcError> {
    app.state::<WallpaperHandle>()
        .follow_desktop(args.enabled)
        .await
        .map_err(RpcError::from)
}

async fn probe_desktop(app: App, _: ()) -> Result<WallpaperState, RpcError> {
    Ok(app.state::<WallpaperHandle>().probe_desktop().await)
}

async fn search(app: App, args: WallpaperSearchArgs) -> Result<WallpaperSearchState, RpcError> {
    let query = WallpaperSearchQuery {
        source: args.source,
        query: args.query,
        category: args.category,
        color: args.color,
        adult: args.adult,
    };
    app.state::<WallpaperHandle>()
        .search(query, args.cursor, args.append)
        .await
        .map_err(RpcError::from)
}

async fn set_api_key(app: App, args: WallpaperApiKeyArgs) -> Result<WallpaperState, RpcError> {
    app.state::<WallpaperHandle>()
        .set_api_key(&args.api_key)
        .map_err(RpcError::from)
}

impl From<WallpaperError> for RpcError {
    fn from(error: WallpaperError) -> Self {
        if let WallpaperError::Pick(pick) = error {
            return RpcError::from(pick);
        }
        RpcError::new(error.code(), error.to_string())
    }
}
