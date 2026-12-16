use std::sync::Arc;
use std::time::Duration;

use sc_net::wreq;
use tokio::sync::mpsc;
use voice_chat::ChatEvent;
use voice_engine::Chat;

pub use super::direct_probe::{VoiceEndpointModelsResult, VoiceEndpointTestResult};
use super::direct_stream::{stream_anthropic, stream_openai};
use super::llama::LlamaRunner;
use super::session::ChatSink;
use super::stream::{CancelledRing, Patience, Refused, spoken};
use super::turn::ChatRequest;
pub use super::urls::{anthropic_messages_url, models_url, openai_chat_url};
pub use super::vault::{API_KEY_SECRET, ApiKeyVault, KeychainApiKeyVault, MemoryApiKeyVault};
use crate::types::{VoiceEndpointCompat, VoiceLlmConfig, VoiceLlmSource};

pub struct DirectLlm {
    pub(super) http: wreq::Client,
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
}

#[cfg(test)]
#[path = "direct_tests.rs"]
mod tests;
