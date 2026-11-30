use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use sc_rpc::RpcError;
use serde_json::Value;

use crate::auth::Session;
use crate::state::Shared;

pub async fn call(
    _: Session,
    State(shared): State<Shared>,
    Path(method): Path<String>,
    body: Bytes,
) -> Response {
    let args = if body.is_empty() {
        Value::Null
    } else {
        match serde_json::from_slice(&body) {
            Ok(args) => args,
            Err(error) => return failure(RpcError::bad_args(error)),
        }
    };
    match shared.app.dispatch(&method, args).await {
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
