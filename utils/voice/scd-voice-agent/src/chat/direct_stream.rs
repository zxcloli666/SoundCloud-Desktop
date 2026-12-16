use futures_util::StreamExt;
use sc_net::wreq;
use serde_json::Value;
use tokio_util::sync::CancellationToken;
use voice_chat::{ChatBody, ChatEvent, anthropic, openai};

use super::stream::{Patience, Refused};
use super::urls::{ANTHROPIC_VERSION, anthropic_messages_url, map_status, openai_chat_url};

fn is_event_stream(resp: &wreq::Response) -> bool {
    resp.headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .is_none_or(|ct| {
            let low = ct.to_ascii_lowercase();
            low.contains("text/event-stream") || low.contains("text/plain")
        })
}

#[allow(clippy::too_many_arguments)]
pub(super) async fn stream_openai(
    http: &wreq::Client,
    base_url: &str,
    model: &str,
    api_key: Option<&str>,
    body: &ChatBody,
    patience: Patience,
    cancel: CancellationToken,
    mut on_event: impl FnMut(ChatEvent),
) -> Result<(), Refused> {
    let url = openai_chat_url(base_url);
    let payload = openai::build_request(body, model, &[]);
    let mut req = http
        .post(&url)
        .header("content-type", "application/json")
        .header("accept", "text/event-stream");
    if let Some(key) = api_key {
        req = req.header("authorization", format!("Bearer {key}"));
    }
    let resp = tokio::select! {
        () = cancel.cancelled() => {
            on_event(ChatEvent::Cancelled);
            return Ok(());
        }
        res = tokio::time::timeout(patience.answer, req.body(payload.to_string()).send()) => {
            match res {
                Ok(Ok(r)) => r,
                Ok(Err(_)) | Err(_) => return Err(Refused::NETWORK),
            }
        }
    };
    let status = resp.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(map_status(status));
    }
    if !is_event_stream(&resp) {
        let code = resp
            .text()
            .await
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| {
                v.pointer("/error/code")
                    .or_else(|| v.pointer("/error/type"))
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| "provider_failed".to_owned());
        on_event(ChatEvent::error(&code));
        return Ok(());
    }
    let mut parser = openai::OpenAiStreamParser::new(body.quiet);
    let mut stream = resp.bytes_stream();
    loop {
        let next = tokio::select! {
            () = cancel.cancelled() => {
                on_event(ChatEvent::Cancelled);
                return Ok(());
            }
            chunk = tokio::time::timeout(patience.silence, stream.next()) => chunk,
        };
        match next {
            Err(_) => {
                on_event(ChatEvent::error("network"));
                return Err(Refused::NETWORK);
            }
            Ok(None) => {
                for event in parser.finish() {
                    on_event(event);
                }
                return Ok(());
            }
            Ok(Some(Err(_))) => {
                on_event(ChatEvent::error("network"));
                return Err(Refused::NETWORK);
            }
            Ok(Some(Ok(bytes))) => {
                for event in parser.push(&bytes) {
                    let done = matches!(event, ChatEvent::Done | ChatEvent::Error { .. });
                    on_event(event);
                    if done {
                        return Ok(());
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) async fn stream_anthropic(
    http: &wreq::Client,
    base_url: &str,
    model: &str,
    api_key: Option<&str>,
    body: &ChatBody,
    patience: Patience,
    cancel: CancellationToken,
    mut on_event: impl FnMut(ChatEvent),
) -> Result<(), Refused> {
    let url = anthropic_messages_url(base_url);
    let payload = anthropic::build_request(body, model);
    let mut req = http
        .post(&url)
        .header("content-type", "application/json")
        .header("accept", "text/event-stream")
        .header("anthropic-version", ANTHROPIC_VERSION);
    if let Some(key) = api_key {
        req = req.header("x-api-key", key);
    }
    let resp = tokio::select! {
        () = cancel.cancelled() => {
            on_event(ChatEvent::Cancelled);
            return Ok(());
        }
        res = tokio::time::timeout(patience.answer, req.body(payload.to_string()).send()) => {
            match res {
                Ok(Ok(r)) => r,
                Ok(Err(_)) | Err(_) => return Err(Refused::NETWORK),
            }
        }
    };
    let status = resp.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(map_status(status));
    }
    if !is_event_stream(&resp) {
        let code = resp
            .text()
            .await
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| {
                v.pointer("/error/type")
                    .or_else(|| v.pointer("/error/message"))
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| "provider_failed".to_owned());
        on_event(ChatEvent::error(&code));
        return Ok(());
    }
    let mut parser = anthropic::AnthropicStreamParser::new(body.quiet);
    let mut stream = resp.bytes_stream();
    loop {
        let next = tokio::select! {
            () = cancel.cancelled() => {
                on_event(ChatEvent::Cancelled);
                return Ok(());
            }
            chunk = tokio::time::timeout(patience.silence, stream.next()) => chunk,
        };
        match next {
            Err(_) => {
                on_event(ChatEvent::error("network"));
                return Err(Refused::NETWORK);
            }
            Ok(None) => {
                for event in parser.finish() {
                    on_event(event);
                }
                return Ok(());
            }
            Ok(Some(Err(_))) => {
                on_event(ChatEvent::error("network"));
                return Err(Refused::NETWORK);
            }
            Ok(Some(Ok(bytes))) => {
                for event in parser.push(&bytes) {
                    let done = matches!(event, ChatEvent::Done | ChatEvent::Error { .. });
                    on_event(event);
                    if done {
                        return Ok(());
                    }
                }
            }
        }
    }
}
