use axum::body::{Body, Bytes};
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::{HeaderMap, StatusCode};
use http_body_util::BodyExt;
use sc_rpc::RpcError;

pub const BYTES: &str = "application/octet-stream";
pub const JSON_LIMIT: usize = 2 * 1024 * 1024;
const DRAIN_MAX: usize = 256 * 1024 * 1024;

pub fn is_bytes(headers: &HeaderMap) -> bool {
    headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|value| value.trim().eq_ignore_ascii_case(BYTES))
}

pub async fn read(
    headers: &HeaderMap,
    mut body: Body,
    limit: usize,
) -> Result<Bytes, (StatusCode, RpcError)> {
    let declared = declared(headers);
    if declared.is_some_and(|length| length > limit as u64) {
        tokio::spawn(drain(body));
        return Err(too_large(limit));
    }
    let mut taken = Vec::with_capacity(declared.unwrap_or(0) as usize);
    while let Some(frame) = body.frame().await {
        let frame = frame.map_err(|error| {
            let refused = RpcError::new("bad_body", error.to_string());
            (StatusCode::BAD_REQUEST, refused)
        })?;
        let Ok(data) = frame.into_data() else {
            continue;
        };
        if taken.len() + data.len() > limit {
            tokio::spawn(drain(body));
            return Err(too_large(limit));
        }
        taken.extend_from_slice(&data);
    }
    Ok(taken.into())
}

async fn drain(mut body: Body) {
    let mut dropped = 0;
    while dropped < DRAIN_MAX {
        match body.frame().await {
            Some(Ok(frame)) => dropped += frame.data_ref().map_or(0, Bytes::len),
            Some(Err(_)) | None => return,
        }
    }
}

fn declared(headers: &HeaderMap) -> Option<u64> {
    headers.get(CONTENT_LENGTH)?.to_str().ok()?.parse().ok()
}

fn too_large(limit: usize) -> (StatusCode, RpcError) {
    (StatusCode::PAYLOAD_TOO_LARGE, RpcError::too_large(limit))
}
