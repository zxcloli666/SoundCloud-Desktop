use std::path::Path;

use sc_app::{Builder, Request, Response};

use crate::custom_assets::{CSS_ASSETS_ROUTE, assets_dir, is_safe_asset_file};
use crate::files::{files_dir, is_served_name};
use crate::fonts::{FONTS_ROUTE, fonts_dir, is_safe_font_file};

pub const THEME_FILES_ROUTE: &str = "theme_files";
pub const THEME_FILES_URL_PREFIX: &str = "/m/theme_files/";
const IMMUTABLE: &str = "public, max-age=31536000, immutable";
const NO_STORE: &str = "no-store";

pub fn register_routes(app: &mut Builder, data_dir: &Path) {
    let theme_dir = files_dir(data_dir);
    let assets = assets_dir(data_dir);
    let fonts = fonts_dir(data_dir);

    app.route(THEME_FILES_ROUTE, move |_, request| {
        let dir = theme_dir.clone();
        async move { serve_dir(&dir, &request, is_served_name, IMMUTABLE).await }
    });
    app.route(CSS_ASSETS_ROUTE, move |_, request| {
        let dir = assets.clone();
        async move { serve_dir(&dir, &request, is_safe_asset_file, NO_STORE).await }
    });
    app.route(FONTS_ROUTE, move |_, request| {
        let dir = fonts.clone();
        async move { serve_dir(&dir, &request, is_safe_font_file, NO_STORE).await }
    });
    app.share(THEME_FILES_ROUTE)
        .share(CSS_ASSETS_ROUTE)
        .share(FONTS_ROUTE);
}

async fn serve_dir(
    dir: &Path,
    request: &Request,
    accept: fn(&str) -> bool,
    cache: &'static str,
) -> Response {
    let name = percent_encoding::percent_decode_str(&request.path)
        .decode_utf8()
        .map(|s| s.into_owned())
        .unwrap_or_default();
    if name.is_empty() || name.contains("..") || name.contains('/') || name.contains('\\') {
        return Response::new(400);
    }
    if !accept(&name) {
        return Response::new(404);
    }
    let path = dir.join(&name);
    let Ok(bytes) = tokio::fs::read(&path).await else {
        return Response::new(404);
    };
    let ct = content_type_for(&name);
    Response::bytes(ct, bytes).header("cache-control", cache)
}

pub fn content_type_for(filename: &str) -> &'static str {
    let lower = filename.to_ascii_lowercase();
    if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else if lower.ends_with(".gif") {
        "image/gif"
    } else if lower.ends_with(".avif") {
        "image/avif"
    } else if lower.ends_with(".svg") {
        "image/svg+xml"
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "image/jpeg"
    } else if lower.ends_with(".woff2") {
        "font/woff2"
    } else if lower.ends_with(".woff") {
        "font/woff"
    } else if lower.ends_with(".ttf") {
        "font/ttf"
    } else if lower.ends_with(".otf") {
        "font/otf"
    } else {
        "application/octet-stream"
    }
}
