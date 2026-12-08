use axum::body::Body;
use axum::extract::Request;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, SET_COOKIE};
use axum::http::{Method, StatusCode};
use axum::response::{IntoResponse, Response};
use rust_embed::RustEmbed;

use crate::state::Shared;
use crate::ui::boot;

#[derive(RustEmbed)]
#[folder = "../../ui/dist"]
#[allow_missing = true]
struct Dist;

pub fn serve(shared: &Shared, request: &Request) -> Response {
    if request.method() != Method::GET && request.method() != Method::HEAD {
        return StatusCode::METHOD_NOT_ALLOWED.into_response();
    }
    let req_path = request.uri().path();
    let path = req_path.trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };
    if let Some(response) = file(shared, request, req_path, path) {
        return response;
    }
    let is_file = path
        .rsplit('/')
        .next()
        .is_some_and(|name| name.contains('.'));
    if !is_file && let Some(response) = file(shared, request, req_path, "index.html") {
        return response;
    }
    StatusCode::NOT_FOUND.into_response()
}

fn file(shared: &Shared, request: &Request, req_path: &str, path: &str) -> Option<Response> {
    let file = Dist::get(path)?;
    if matches!(path, "index.html" | "tray.html")
        && let Ok(raw_html) = std::str::from_utf8(file.data.as_ref())
    {
        let manifest = Dist::get(".vite/manifest.json");
        let (html, set_cookie, personalized) = boot::enhance_html(
            shared,
            request.headers(),
            req_path,
            path,
            raw_html,
            manifest.as_ref().map(|m| m.data.as_ref()),
        );
        let cache = if personalized { "no-store" } else { "no-cache" };
        let mut builder = Response::builder()
            .header(CONTENT_TYPE, file.metadata.mimetype())
            .header(CACHE_CONTROL, cache);
        if let Some(cookie) = set_cookie {
            builder = builder.header(SET_COOKIE, cookie);
        }
        return Some(
            builder
                .body(Body::from(html))
                .expect("static html response is valid"),
        );
    }

    let cache = if path.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    let response = Response::builder()
        .header(CONTENT_TYPE, file.metadata.mimetype())
        .header(CACHE_CONTROL, cache)
        .body(Body::from(file.data.into_owned()))
        .expect("static response is valid");
    Some(response)
}

pub fn bundled_font_bytes(prefix: &str) -> Vec<Vec<u8>> {
    let want = format!("assets/{prefix}-");
    let mut out = Vec::new();
    for path in Dist::iter() {
        let s = path.as_ref();
        if s.starts_with(&want)
            && s.contains("-wght-normal")
            && s.ends_with(".woff2")
            && let Some(file) = Dist::get(s)
        {
            out.push(file.data.into_owned());
        }
    }
    out
}
