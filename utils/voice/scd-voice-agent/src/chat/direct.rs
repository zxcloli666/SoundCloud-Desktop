use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use sc_net::wreq;
use scd_keychain::KeychainHandle;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use ts_rs::TS;
use voice_chat::{ChatBody, ChatEvent, anthropic, openai};
use voice_engine::Chat;

use super::llama::LlamaRunner;
use super::session::ChatSink;
use super::stream::{CancelledRing, Patience, Refused, spoken};
use super::turn::ChatRequest;
use crate::types::{VoiceEndpointCompat, VoiceLlmConfig, VoiceLlmSource};

pub const API_KEY_SECRET: &str = "voice-custom-llm-key";
const ANTHROPIC_VERSION: &str = "2023-06-01";
const TEST_TIMEOUT: Duration = Duration::from_secs(20);
const MODELS_TIMEOUT: Duration = Duration::from_secs(12);

pub trait ApiKeyVault: Send + Sync {
    fn load(&self) -> Result<Option<String>, String>;
    fn save(&self, key: &str) -> Result<(), String>;
    fn clear(&self) -> Result<(), String>;
}

pub struct KeychainApiKeyVault(pub KeychainHandle);

impl ApiKeyVault for KeychainApiKeyVault {
    fn load(&self) -> Result<Option<String>, String> {
        let Some(secret) = self
            .0
            .get_secret(API_KEY_SECRET)
            .map_err(|err| err.to_string())?
        else {
            return Ok(None);
        };
        String::from_utf8(secret.to_vec())
            .map(|s| (!s.trim().is_empty()).then_some(s))
            .map_err(|_| "stored api key is not utf-8".to_owned())
    }

    fn save(&self, key: &str) -> Result<(), String> {
        self.0
            .set_secret(API_KEY_SECRET, key.as_bytes())
            .map_err(|err| err.to_string())
    }

    fn clear(&self) -> Result<(), String> {
        self.0
            .delete_secret(API_KEY_SECRET)
            .map_err(|err| err.to_string())
    }
}

#[derive(Default)]
pub struct MemoryApiKeyVault(Mutex<Option<String>>);

impl ApiKeyVault for MemoryApiKeyVault {
    fn load(&self) -> Result<Option<String>, String> {
        Ok(self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone())
    }

    fn save(&self, key: &str) -> Result<(), String> {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(key.to_owned());
        Ok(())
    }

    fn clear(&self) -> Result<(), String> {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = None;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceEndpointTestResult {
    pub ok: bool,
    pub latency_ms: u32,
    pub tools_supported: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceEndpointModelsResult {
    pub models: Vec<String>,
}

pub struct DirectLlm {
    http: wreq::Client,
    llama: Arc<LlamaRunner>,
    keys: Arc<dyn ApiKeyVault>,
}

impl DirectLlm {
    pub fn new(http: wreq::Client, llama: Arc<LlamaRunner>, keys: Arc<dyn ApiKeyVault>) -> Self {
        Self { http, llama, keys }
    }

    pub fn client() -> wreq::Client {
        wreq::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .build()
            .expect("direct http client builds")
    }

    pub fn has_api_key(&self) -> bool {
        self.keys.load().ok().flatten().is_some()
    }

    pub fn set_api_key(&self, key: &str) -> Result<(), String> {
        let trimmed = key.trim();
        if trimmed.is_empty() {
            return self.keys.clear();
        }
        self.keys.save(trimmed)
    }

    pub fn clear_api_key(&self) -> Result<(), String> {
        self.keys.clear()
    }

    pub fn llama(&self) -> &Arc<LlamaRunner> {
        &self.llama
    }

    pub fn resolve_key(&self, inline: Option<&str>) -> Option<String> {
        inline
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .or_else(|| self.keys.load().ok().flatten())
    }

    pub async fn send(
        &self,
        llm: &VoiceLlmConfig,
        sink: Arc<dyn ChatSink>,
        rounds: Arc<CancelledRing>,
        patience: Patience,
        request: ChatRequest,
        tx: mpsc::UnboundedSender<ChatEvent>,
    ) -> Result<(), Refused> {
        let Some((serial, token)) = rounds.begin(&request.id) else {
            let _ = tx.send(ChatEvent::Cancelled);
            return Ok(());
        };
        sink.send_chat(
            request.id.clone(),
            Chat::Open {
                speak: request.speak,
            },
        );
        let id = request.id.clone();
        let result = match llm.source {
            VoiceLlmSource::LocalQwen => {
                match self.llama.ensure_running(&llm.qwen_model, &token).await {
                    Ok((ep, _lease)) => {
                        stream_openai(
                            &self.http,
                            &ep.base_url,
                            &ep.model,
                            Some(&ep.api_key),
                            &request.body,
                            patience,
                            token,
                            |event| {
                                if let Some(step) = spoken(&event) {
                                    sink.send_chat(id.clone(), step);
                                }
                                let _ = tx.send(event);
                            },
                        )
                        .await
                    }
                    Err("cancelled") => {
                        let _ = tx.send(ChatEvent::Cancelled);
                        Ok(())
                    }
                    Err(code) => Err(Refused::new(code)),
                }
            }
            VoiceLlmSource::Endpoint => {
                let ep = &llm.endpoint;
                if ep.base_url.trim().is_empty() || ep.model.trim().is_empty() {
                    Err(Refused::new("endpoint_unconfigured"))
                } else {
                    let key = self.keys.load().ok().flatten();
                    match ep.compat {
                        VoiceEndpointCompat::Openai => {
                            stream_openai(
                                &self.http,
                                &ep.base_url,
                                &ep.model,
                                key.as_deref(),
                                &request.body,
                                patience,
                                token,
                                |event| {
                                    if let Some(step) = spoken(&event) {
                                        sink.send_chat(id.clone(), step);
                                    }
                                    let _ = tx.send(event);
                                },
                            )
                            .await
                        }
                        VoiceEndpointCompat::Claude => {
                            stream_anthropic(
                                &self.http,
                                &ep.base_url,
                                &ep.model,
                                key.as_deref(),
                                &request.body,
                                patience,
                                token,
                                |event| {
                                    if let Some(step) = spoken(&event) {
                                        sink.send_chat(id.clone(), step);
                                    }
                                    let _ = tx.send(event);
                                },
                            )
                            .await
                        }
                    }
                }
            }
        };
        rounds.end(&request.id, serial);
        result
    }

    pub async fn test_endpoint(
        &self,
        compat: VoiceEndpointCompat,
        base_url: &str,
        model: &str,
        inline_key: Option<&str>,
    ) -> VoiceEndpointTestResult {
        let base = base_url.trim();
        let model = model.trim();
        if base.is_empty() {
            return failed_test(0, "empty_url");
        }
        if model.is_empty() {
            return failed_test(0, "empty_model");
        }
        let key = self.resolve_key(inline_key);
        let started = Instant::now();
        let (url, payload, req) = match compat {
            VoiceEndpointCompat::Openai => {
                let url = openai_chat_url(base);
                let payload = json!({
                    "model": model,
                    "messages": [{ "role": "user", "content": "Call the ping tool now." }],
                    "tools": [{
                        "type": "function",
                        "function": {
                            "name": "ping",
                            "description": "Connectivity check",
                            "parameters": { "type": "object", "properties": {} }
                        }
                    }],
                    "max_tokens": 64,
                    "stream": false
                });
                let mut req = self
                    .http
                    .post(&url)
                    .header("content-type", "application/json");
                if let Some(k) = key.as_deref() {
                    req = req.header("authorization", format!("Bearer {k}"));
                }
                (url, payload, req)
            }
            VoiceEndpointCompat::Claude => {
                let url = anthropic_messages_url(base);
                let payload = json!({
                    "model": model,
                    "max_tokens": 64,
                    "messages": [{ "role": "user", "content": "Call the ping tool now." }],
                    "tools": [{
                        "name": "ping",
                        "description": "Connectivity check",
                        "input_schema": { "type": "object", "properties": {} }
                    }],
                    "stream": false
                });
                let mut req = self
                    .http
                    .post(&url)
                    .header("content-type", "application/json")
                    .header("anthropic-version", ANTHROPIC_VERSION);
                if let Some(k) = key.as_deref() {
                    req = req.header("x-api-key", k);
                }
                (url, payload, req)
            }
        };
        let _ = url;
        let sent = req
            .body(payload.to_string())
            .timeout(TEST_TIMEOUT)
            .send()
            .await;
        let latency_ms = started.elapsed().as_millis().min(u32::MAX as u128) as u32;
        let resp = match sent {
            Ok(resp) => resp,
            Err(err) => return failed_test(latency_ms, &err.to_string()),
        };
        let status = resp.status().as_u16();
        let text = resp.text().await.unwrap_or_default();
        if !(200..300).contains(&status) {
            return failed_test(latency_ms, &extract_error(status, &text));
        }
        let parsed: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        let tools_supported = match compat {
            VoiceEndpointCompat::Openai => parsed
                .pointer("/choices/0/message/tool_calls")
                .and_then(Value::as_array)
                .is_some_and(|a| !a.is_empty()),
            VoiceEndpointCompat::Claude => parsed
                .get("content")
                .and_then(Value::as_array)
                .is_some_and(|items| {
                    items
                        .iter()
                        .any(|item| item.get("type").and_then(Value::as_str) == Some("tool_use"))
                }),
        };
        VoiceEndpointTestResult {
            ok: true,
            latency_ms,
            tools_supported,
            error: None,
        }
    }

    pub async fn list_models(
        &self,
        compat: VoiceEndpointCompat,
        base_url: &str,
        inline_key: Option<&str>,
    ) -> Result<Vec<String>, String> {
        let base = base_url.trim();
        if base.is_empty() {
            return Err("empty_url".into());
        }
        let key = self.resolve_key(inline_key);
        let url = models_url(compat, base);
        let mut req = self.http.get(&url).timeout(MODELS_TIMEOUT);
        match compat {
            VoiceEndpointCompat::Openai => {
                if let Some(k) = key.as_deref() {
                    req = req.header("authorization", format!("Bearer {k}"));
                }
            }
            VoiceEndpointCompat::Claude => {
                req = req.header("anthropic-version", ANTHROPIC_VERSION);
                if let Some(k) = key.as_deref() {
                    req = req.header("x-api-key", k);
                }
            }
        }
        let resp = req.send().await.map_err(|err| err.to_string())?;
        let status = resp.status().as_u16();
        let text = resp.text().await.unwrap_or_default();
        if !(200..300).contains(&status) {
            return Err(extract_error(status, &text));
        }
        let value: Value = serde_json::from_str(&text).map_err(|err| err.to_string())?;
        let mut models = Vec::new();
        if let Some(items) = value.get("data").and_then(Value::as_array) {
            for item in items {
                if let Some(id) = item.get("id").and_then(Value::as_str)
                    && !id.is_empty()
                {
                    models.push(id.to_owned());
                }
            }
        } else if let Some(items) = value.get("models").and_then(Value::as_array) {
            for item in items {
                if let Some(name) = item
                    .get("name")
                    .or_else(|| item.get("id"))
                    .and_then(Value::as_str)
                    && !name.is_empty()
                {
                    models.push(name.to_owned());
                }
            }
        }
        models.sort();
        models.dedup();
        Ok(models)
    }
}

fn failed_test(latency_ms: u32, error: &str) -> VoiceEndpointTestResult {
    VoiceEndpointTestResult {
        ok: false,
        latency_ms,
        tools_supported: false,
        error: Some(error.to_owned()),
    }
}

fn extract_error(status: u16, body: &str) -> String {
    if let Ok(val) = serde_json::from_str::<Value>(body)
        && let Some(msg) = val
            .pointer("/error/message")
            .or_else(|| val.get("message"))
            .and_then(Value::as_str)
        && !msg.is_empty()
    {
        return format!("HTTP {status}: {msg}");
    }
    format!("HTTP {status}")
}

fn map_status(status: u16) -> Refused {
    match status {
        401 | 403 => Refused::new("unauthorized"),
        429 => Refused::new("rate_limited"),
        400..=499 => Refused::new("bad_request"),
        500..=599 => Refused::new("unavailable"),
        _ => Refused::NETWORK,
    }
}

fn is_bare_origin(trimmed: &str) -> bool {
    let rest = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed);
    !rest.contains('/')
}

pub fn openai_chat_url(base: &str) -> String {
    let trimmed = base.trim().trim_end_matches('/');
    if trimmed.ends_with("/chat/completions") {
        trimmed.to_owned()
    } else if is_bare_origin(trimmed) {
        format!("{trimmed}/v1/chat/completions")
    } else {
        format!("{trimmed}/chat/completions")
    }
}

pub fn anthropic_messages_url(base: &str) -> String {
    let trimmed = base.trim().trim_end_matches('/');
    if trimmed.ends_with("/messages") {
        trimmed.to_owned()
    } else if trimmed.ends_with("/v1") {
        format!("{trimmed}/messages")
    } else {
        format!("{trimmed}/v1/messages")
    }
}

pub fn models_url(compat: VoiceEndpointCompat, base: &str) -> String {
    let trimmed = base.trim().trim_end_matches('/');
    if trimmed.ends_with("/models") {
        return trimmed.to_owned();
    }
    let root = trimmed
        .strip_suffix("/chat/completions")
        .or_else(|| trimmed.strip_suffix("/messages"))
        .unwrap_or(trimmed);
    match compat {
        VoiceEndpointCompat::Openai => {
            if is_bare_origin(root) {
                format!("{root}/v1/models")
            } else {
                format!("{root}/models")
            }
        }
        VoiceEndpointCompat::Claude => {
            if root.ends_with("/v1") {
                format!("{root}/models")
            } else {
                format!("{root}/v1/models")
            }
        }
    }
}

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
async fn stream_openai(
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
async fn stream_anthropic(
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

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    use super::*;

    async fn mock_http(response: String) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            if let Ok((mut stream, _)) = listener.accept().await {
                let mut buf = [0u8; 4096];
                let _ = stream.read(&mut buf).await;
                let _ = stream.write_all(response.as_bytes()).await;
                let _ = stream.shutdown().await;
            }
        });
        format!("http://{addr}/v1")
    }

    #[test]
    fn url_helpers_normalize_openai_and_anthropic() {
        assert_eq!(
            openai_chat_url("http://127.0.0.1:11434/v1/"),
            "http://127.0.0.1:11434/v1/chat/completions"
        );
        assert_eq!(
            openai_chat_url("https://api.openai.com"),
            "https://api.openai.com/v1/chat/completions"
        );
        assert_eq!(
            openai_chat_url("http://127.0.0.1:11434"),
            "http://127.0.0.1:11434/v1/chat/completions"
        );
        assert_eq!(
            openai_chat_url("https://api.openai.com/v1/chat/completions"),
            "https://api.openai.com/v1/chat/completions"
        );
        assert_eq!(
            anthropic_messages_url("https://api.anthropic.com"),
            "https://api.anthropic.com/v1/messages"
        );
        assert_eq!(
            anthropic_messages_url("https://api.anthropic.com/v1/"),
            "https://api.anthropic.com/v1/messages"
        );
        assert_eq!(
            models_url(VoiceEndpointCompat::Openai, "https://api.openai.com"),
            "https://api.openai.com/v1/models"
        );
        assert_eq!(
            models_url(VoiceEndpointCompat::Openai, "https://openrouter.ai/api/v1"),
            "https://openrouter.ai/api/v1/models"
        );
        assert_eq!(
            models_url(VoiceEndpointCompat::Claude, "https://api.anthropic.com"),
            "https://api.anthropic.com/v1/models"
        );
    }

    #[tokio::test]
    async fn list_models_and_test_endpoint_work_against_mock() {
        let models_body = r#"{"data":[{"id":"qwen3.5:4b"},{"id":"llama3"}]}"#;
        let models_resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{models_body}",
            models_body.len()
        );
        let base = mock_http(models_resp).await;
        let dir = tempfile::tempdir().unwrap();
        let store = Arc::new(voice_models::Store::at(
            dir.path().to_path_buf(),
            "https://example.invalid",
            Arc::new(NoopFetch),
        ));
        let http = DirectLlm::client();
        let llama = LlamaRunner::new(
            store,
            http.clone(),
            &tokio::runtime::Handle::current(),
            Arc::new(|_| {}),
        );
        let direct = DirectLlm::new(http, llama, Arc::new(MemoryApiKeyVault::default()));
        let listed = direct
            .list_models(VoiceEndpointCompat::Openai, &base, None)
            .await
            .unwrap();
        assert_eq!(listed, vec!["llama3", "qwen3.5:4b"]);

        let test_body = r#"{"choices":[{"message":{"tool_calls":[{"id":"1","type":"function","function":{"name":"ping","arguments":"{}"}}]}}]}"#;
        let test_resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{test_body}",
            test_body.len()
        );
        let base2 = mock_http(test_resp).await;
        let tested = direct
            .test_endpoint(
                VoiceEndpointCompat::Openai,
                &base2,
                "qwen3.5:4b",
                Some("sk-test"),
            )
            .await;
        assert!(tested.ok);
        assert!(tested.tools_supported);

        let plain_body = r#"{"choices":[{"message":{"content":"pong"}}]}"#;
        let plain_resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{plain_body}",
            plain_body.len()
        );
        let base3 = mock_http(plain_resp).await;
        let plain = direct
            .test_endpoint(VoiceEndpointCompat::Openai, &base3, "qwen3.5:4b", None)
            .await;
        assert!(plain.ok);
        assert!(!plain.tools_supported);
    }

    struct NoopFetch;

    impl voice_models::Fetch for NoopFetch {
        fn get(&self, _: &str, _: u64) -> Result<voice_models::Response, voice_models::FetchError> {
            Err(voice_models::FetchError::Network("noop".into()))
        }
    }
}
