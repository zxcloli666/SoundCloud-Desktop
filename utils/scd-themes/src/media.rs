use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError};

use sc_app::{Builder, Request, Response};

use crate::catalog::{ThemePreview, file_url};
use crate::custom_assets::{CSS_ASSETS_ROUTE, assets_dir, is_safe_asset_file};
use crate::files::{files_dir, is_served_name};
use crate::fonts::{FONTS_ROUTE, fonts_dir, is_safe_font_file};
use crate::manager::ThemesManager;
use crate::mini_player::limits::MINI_PREVIEW_MAX_BYTES;
use crate::rules::{
    AssetType, PREVIEW_MAX_BYTES, is_theme_asset_name, is_theme_id, sniff_asset_type,
};

pub const THEME_FILES_ROUTE: &str = "theme_files";
pub const THEME_FILES_URL_PREFIX: &str = "/m/theme_files/";
pub const THEME_DEV_ROUTE: &str = "theme_dev";
pub const THEME_DEV_URL_PREFIX: &str = "/m/theme_dev/";
pub const THEME_PREVIEWS_ROUTE: &str = "theme_previews";
pub const THEME_PREVIEWS_URL_PREFIX: &str = "/m/theme_previews/";
const IMMUTABLE: &str = "public, max-age=31536000, immutable";
const NO_STORE: &str = "no-store";

pub fn preview_url(id: &str, sha256: &str) -> String {
    let ver = &sha256[..sha256.len().min(12)];
    format!("{THEME_PREVIEWS_URL_PREFIX}{id}?v={ver}")
}

pub fn mini_preview_url(id: &str, sha256: &str) -> String {
    let ver = &sha256[..sha256.len().min(12)];
    format!("{THEME_PREVIEWS_URL_PREFIX}{id}/mini?v={ver}")
}

pub fn mini_preview_game_url(id: &str, sha256: &str) -> String {
    let ver = &sha256[..sha256.len().min(12)];
    format!("{THEME_PREVIEWS_URL_PREFIX}{id}/mini-game?v={ver}")
}

fn previews_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("themes").join("previews")
}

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

pub(crate) fn register_dev_route(app: &mut Builder, dev_dir: &Path) {
    let assets_dir = dev_dir.join("assets");
    app.route(THEME_DEV_ROUTE, move |_, request| {
        let dir = assets_dir.clone();
        async move { serve_dir(&dir, &request, is_theme_asset_name, NO_STORE).await }
    });
    app.share(THEME_DEV_ROUTE);
}

pub(crate) fn register_preview_route(app: &mut Builder, manager: Arc<ThemesManager>) {
    app.route(THEME_PREVIEWS_ROUTE, move |_, request| {
        let manager = Arc::clone(&manager);
        async move { serve_preview(&manager, &request).await }
    });
}

enum PreviewSlot {
    Main,
    Mini,
    MiniGame,
}

fn parse_preview_path(raw: &str) -> Option<(String, PreviewSlot)> {
    let decoded = percent_encoding::percent_decode_str(raw)
        .decode_utf8()
        .ok()?
        .into_owned();
    let (id, slot) = match decoded.split_once('/') {
        None => (decoded, PreviewSlot::Main),
        Some((id, "mini")) => (id.to_owned(), PreviewSlot::Mini),
        Some((id, "mini-game")) => (id.to_owned(), PreviewSlot::MiniGame),
        Some(_) => return None,
    };
    is_theme_id(&id).then_some((id, slot))
}

async fn serve_preview(manager: &ThemesManager, request: &Request) -> Response {
    let Some((id, slot)) = parse_preview_path(&request.path) else {
        return Response::new(400);
    };
    let max_bytes = match slot {
        PreviewSlot::Main => PREVIEW_MAX_BYTES,
        PreviewSlot::Mini | PreviewSlot::MiniGame => MINI_PREVIEW_MAX_BYTES,
    };
    let found: Option<(String, ThemePreview)> = {
        let state = manager.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.catalog.as_ref().and_then(|cat| {
            let theme = cat.themes.iter().find(|t| t.id == id)?;
            let preview = match slot {
                PreviewSlot::Main => Some(theme.preview.clone()),
                PreviewSlot::Mini => theme.mini_preview.clone(),
                PreviewSlot::MiniGame => theme.mini_preview_game.clone(),
            }?;
            Some((theme.rev.clone(), preview))
        })
    };
    let Some((rev, preview)) = found else {
        return Response::new(404);
    };
    let ext = preview
        .path
        .rsplit_once('.')
        .map_or("", |(_, e)| e)
        .to_ascii_lowercase();
    let Some(expected) = AssetType::from_ext(&ext) else {
        return Response::new(404);
    };
    let dir = previews_dir(&manager.data_dir);
    let cached = dir.join(format!("{}.{ext}", preview.sha256));
    if let Ok(bytes) = tokio::fs::read(&cached).await {
        return Response::bytes(content_type_for(&preview.path), bytes)
            .header("cache-control", IMMUTABLE);
    }
    let url = file_url(&manager.raw_base, &rev, &id, &preview.path);
    let Ok(bytes) = manager
        .fetcher
        .fetch(&url, max_bytes, Some(&preview.sha256))
        .await
    else {
        return Response::new(502);
    };
    if sniff_asset_type(&bytes) != Some(expected) {
        return Response::new(502);
    }
    let to_save = bytes.clone();
    let save_dir = dir;
    let save_path = cached;
    let _ = tokio::task::spawn_blocking(move || {
        if std::fs::create_dir_all(&save_dir).is_ok() {
            let tmp = save_path.with_extension("tmp");
            if std::fs::write(&tmp, &to_save).is_ok() {
                let _ = std::fs::rename(&tmp, &save_path);
            }
        }
    })
    .await;
    Response::bytes(content_type_for(&preview.path), bytes).header("cache-control", IMMUTABLE)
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
