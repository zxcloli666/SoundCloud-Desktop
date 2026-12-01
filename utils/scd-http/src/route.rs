use axum::body::Body;
use axum::extract::{Path, RawQuery, State};
use axum::http::header::{CONTENT_SECURITY_POLICY, COOKIE, X_CONTENT_TYPE_OPTIONS};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use sc_app::Request;

use crate::auth::Session;
use crate::state::Shared;

const SANDBOX: &str = "default-src 'none'; img-src data:; style-src 'unsafe-inline'; sandbox";

pub async fn serve(
    Session(scope): Session,
    State(shared): State<Shared>,
    Path(rest): Path<String>,
    RawQuery(query): RawQuery,
    headers: HeaderMap,
) -> Response {
    let (prefix, path) = rest.split_once('/').unwrap_or((&rest, ""));
    if !shared.app.allows(scope, prefix) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let request = Request {
        path: path.to_owned(),
        query: query.unwrap_or_default(),
        headers: forwarded(&headers),
    };
    let answer = shared.app.serve(prefix, request).await;
    let mut response = axum::http::Response::builder().status(answer.status);
    for (name, value) in &answer.headers {
        response = response.header(name, value);
    }
    let body = match answer.body {
        sc_app::Body::Bytes(bytes) => Body::from(bytes),
        sc_app::Body::Stream(chunks) => Body::from_stream(chunks),
    };
    response
        .header(X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(CONTENT_SECURITY_POLICY, SANDBOX)
        .body(body)
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

pub fn forwarded(headers: &HeaderMap) -> Vec<(String, String)> {
    headers
        .iter()
        .filter(|(name, _)| *name != COOKIE)
        .filter_map(|(name, value)| Some((name.to_string(), value.to_str().ok()?.to_owned())))
        .collect()
}
