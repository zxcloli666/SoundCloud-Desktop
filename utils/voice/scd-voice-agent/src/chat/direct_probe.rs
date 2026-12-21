use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::direct::DirectLlm;
use super::urls::{
    ANTHROPIC_VERSION, anthropic_messages_url, extract_error, models_url, openai_chat_url,
};
use crate::types::VoiceEndpointCompat;

const TEST_TIMEOUT: Duration = Duration::from_secs(20);
const MODELS_TIMEOUT: Duration = Duration::from_secs(12);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceEndpointTestResult {
    pub ok: bool,
    #[serde(alias = "latencyMs")]
    pub latency_ms: u32,
    #[serde(alias = "toolsSupported")]
    pub tools_supported: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceEndpointModelsResult {
    pub models: Vec<String>,
}

impl DirectLlm {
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
