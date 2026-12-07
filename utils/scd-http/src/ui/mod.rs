mod boot;
mod boot_routes;
mod embedded;
mod proxy;

use std::io;

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_LENGTH, CONTENT_TYPE, SET_COOKIE};
use axum::http::{HeaderValue, Method};
use axum::response::Response;
use http_body_util::BodyExt;

use crate::state::Shared;
use proxy::DevServer;

pub enum Ui {
    Embedded,
    Dev(DevServer),
}

impl Ui {
    pub fn dev(url: &str) -> io::Result<Self> {
        DevServer::new(url).map(Self::Dev)
    }

    pub fn is_dev(&self) -> bool {
        matches!(self, Self::Dev(_))
    }
}

pub async fn serve(State(shared): State<Shared>, request: Request) -> Response {
    match &shared.ui {
        Ui::Embedded => embedded::serve(&shared, &request),
        Ui::Dev(server) => serve_dev(&shared, server, request).await,
    }
}

async fn serve_dev(shared: &Shared, server: &DevServer, request: Request) -> Response {
    let is_get = request.method() == Method::GET;
    let req_path = request.uri().path().to_owned();
    let req_headers = request.headers().clone();
    let response = server.forward(request).await;
    if !is_get {
        return response;
    }
    let is_html = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("text/html"));
    if !is_html {
        return response;
    }
    let (mut parts, body) = response.into_parts();
    let Ok(collected) = body.collect().await else {
        return Response::from_parts(parts, Body::empty());
    };
    let bytes = collected.to_bytes();
    let Ok(raw_html) = std::str::from_utf8(&bytes) else {
        return Response::from_parts(parts, Body::from(bytes));
    };
    let html_file = match req_path.trim_start_matches('/') {
        "tray.html" => "tray.html",
        "tray-menu.html" => "tray-menu.html",
        _ => "index.html",
    };
    let (html, set_cookie, personalized) =
        boot::enhance_html(shared, &req_headers, &req_path, html_file, raw_html, None);
    if !personalized {
        return Response::from_parts(parts, Body::from(bytes));
    }
    parts.headers.remove(CONTENT_LENGTH);
    parts
        .headers
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    if let Some(cookie) = set_cookie
        && let Ok(val) = HeaderValue::from_str(&cookie)
    {
        parts.headers.append(SET_COOKIE, val);
    }
    Response::from_parts(parts, Body::from(html))
}
