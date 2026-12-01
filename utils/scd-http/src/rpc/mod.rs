mod body;

use axum::Json;
use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use sc_rpc::{Raw, RpcError};
use serde_json::Value;

use crate::auth::Session;
use crate::route::forwarded;
use crate::state::Shared;

pub async fn call(
    Session(scope): Session,
    State(shared): State<Shared>,
    Path(method): Path<String>,
    headers: HeaderMap,
    body: Body,
) -> Response {
    if !shared.app.allows(scope, &method) {
        let message = format!("{method} is not shared with this client");
        return refuse(StatusCode::FORBIDDEN, "forbidden", message);
    }
    match (shared.app.bytes_limit(&method), body::is_bytes(&headers)) {
        (Some(limit), true) => bytes(&shared, &method, limit, &headers, body).await,
        (None, false) => json(&shared, &method, &headers, body).await,
        (Some(_), false) => wrong_type(&method, body::BYTES),
        (None, true) => wrong_type(&method, "json"),
    }
}

async fn json(shared: &Shared, method: &str, headers: &HeaderMap, body: Body) -> Response {
    let body = match body::read(headers, body, body::JSON_LIMIT).await {
        Ok(body) => body,
        Err((status, error)) => return (status, Json(error)).into_response(),
    };
    let args = if body.is_empty() {
        Value::Null
    } else {
        match serde_json::from_slice(&body) {
            Ok(args) => args,
            Err(error) => return failure(RpcError::bad_args(error)),
        }
    };
    answer(shared.app.dispatch(method, args).await)
}

async fn bytes(
    shared: &Shared,
    method: &str,
    limit: usize,
    headers: &HeaderMap,
    body: Body,
) -> Response {
    let body = match body::read(headers, body, limit).await {
        Ok(body) => body,
        Err((status, error)) => return (status, Json(error)).into_response(),
    };
    let raw = Raw {
        body,
        headers: forwarded(headers),
    };
    answer(shared.app.dispatch_bytes(method, raw).await)
}

fn answer(result: Result<Value, RpcError>) -> Response {
    match result {
        Ok(out) => Json(out).into_response(),
        Err(error) => failure(error),
    }
}

fn failure(error: RpcError) -> Response {
    let status = match error.code.as_str() {
        RpcError::UNKNOWN_METHOD => StatusCode::NOT_FOUND,
        RpcError::BAD_ARGS => StatusCode::BAD_REQUEST,
        RpcError::INTERNAL => StatusCode::INTERNAL_SERVER_ERROR,
        _ => StatusCode::UNPROCESSABLE_ENTITY,
    };
    (status, Json(error)).into_response()
}

fn wrong_type(method: &str, wanted: &str) -> Response {
    let message = format!("{method} takes {wanted}");
    refuse(
        StatusCode::UNSUPPORTED_MEDIA_TYPE,
        "bad_content_type",
        message,
    )
}

fn refuse(status: StatusCode, code: &str, message: String) -> Response {
    (status, Json(RpcError::new(code, message))).into_response()
}
