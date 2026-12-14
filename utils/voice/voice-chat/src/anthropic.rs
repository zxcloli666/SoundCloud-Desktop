use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::body::{ChatBody, ChatRole};
use crate::event::ChatEvent;
use crate::prompt::{PronunciationStream, build_prompt};
use crate::sse::{Frame, Parser as SseParser};

pub fn build_request(body: &ChatBody, model: &str) -> Value {
    let (system, direct) = build_prompt(body);
    let messages: Vec<Value> = direct
        .into_iter()
        .map(|msg| {
            let role = match msg.role {
                ChatRole::User => "user",
                ChatRole::Assistant => "assistant",
            };
            json!({
                "role": role,
                "content": msg.content,
            })
        })
        .collect();

    let mut req = json!({
        "model": model,
        "system": system,
        "messages": messages,
        "max_tokens": 1024,
        "stream": true,
    });

    if !body.tools.is_empty() {
        let tools: Vec<Value> = body
            .tools
            .iter()
            .map(|t| {
                json!({
                    "name": t.name,
                    "description": t.description,
                    "input_schema": t.args,
                })
            })
            .collect();
        req["tools"] = Value::Array(tools);
    }

    req
}

enum BlockKind {
    Text,
    Thinking,
    ToolUse {
        name: String,
        initial: Option<Value>,
        json: String,
    },
}

pub struct AnthropicStreamParser {
    sse: SseParser,
    pron: PronunciationStream,
    blocks: BTreeMap<usize, BlockKind>,
    quiet: bool,
    spoke: bool,
    actions: usize,
    done: bool,
}

impl AnthropicStreamParser {
    pub fn new(quiet: bool) -> Self {
        Self {
            sse: SseParser::default(),
            pron: PronunciationStream::default(),
            blocks: BTreeMap::new(),
            quiet,
            spoke: false,
            actions: 0,
            done: false,
        }
    }

    pub fn push(&mut self, bytes: &[u8]) -> Vec<ChatEvent> {
        let mut events = Vec::new();
        for frame in self.sse.push(bytes) {
            events.extend(self.push_frame(&frame));
        }
        events
    }

    pub fn push_frame(&mut self, frame: &Frame) -> Vec<ChatEvent> {
        if self.done {
            return Vec::new();
        }
        let Ok(value) = serde_json::from_str::<Value>(&frame.data) else {
            return Vec::new();
        };
        let kind = value
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or(frame.event.as_str());
        let index = value.get("index").and_then(Value::as_u64).unwrap_or(0) as usize;
        let mut out = Vec::new();
        match kind {
            "content_block_start" => {
                if let Some(block) = value.get("content_block") {
                    match block.get("type").and_then(Value::as_str) {
                        Some("text") => {
                            self.blocks.insert(index, BlockKind::Text);
                        }
                        Some("thinking") => {
                            self.blocks.insert(index, BlockKind::Thinking);
                        }
                        Some("tool_use") => {
                            let name = block
                                .get("name")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_owned();
                            let initial = block
                                .get("input")
                                .filter(|v| v.as_object().is_some_and(|o| !o.is_empty()))
                                .cloned();
                            self.blocks.insert(
                                index,
                                BlockKind::ToolUse {
                                    name,
                                    initial,
                                    json: String::new(),
                                },
                            );
                        }
                        _ => {
                            self.blocks.remove(&index);
                        }
                    }
                }
            }
            "content_block_delta" => {
                if let Some(delta) = value.get("delta") {
                    match delta.get("type").and_then(Value::as_str) {
                        Some("text_delta") => {
                            if let Some(text) = delta.get("text").and_then(Value::as_str) {
                                let pieces = self.pron.push(text);
                                self.emit_pieces(pieces, &mut out);
                            }
                        }
                        Some("input_json_delta") => {
                            let target = if self.blocks.contains_key(&index) {
                                self.blocks.get_mut(&index)
                            } else {
                                self.blocks.values_mut().next_back()
                            };
                            if let Some(BlockKind::ToolUse { json, .. }) = target
                                && let Some(part) =
                                    delta.get("partial_json").and_then(Value::as_str)
                            {
                                json.push_str(part);
                            }
                        }
                        _ => {}
                    }
                }
            }
            "content_block_stop" => {
                if let Some(block) = self.blocks.remove(&index) {
                    self.finish_block(block, &mut out);
                } else {
                    self.stop_all_blocks(&mut out);
                }
            }
            "message_stop" => {
                self.stop_all_blocks(&mut out);
                self.done = true;
                if self.quiet && !self.spoke && self.actions == 0 {
                    out.push(ChatEvent::Quiet);
                }
                out.push(ChatEvent::Done);
            }
            "error" => {
                self.done = true;
                let code = value
                    .get("error")
                    .and_then(|e| e.get("type").or_else(|| e.get("message")))
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .unwrap_or("provider_failed");
                out.push(ChatEvent::error(code));
            }
            _ => {}
        }
        out
    }

    pub fn finish(&mut self) -> Vec<ChatEvent> {
        let mut out = Vec::new();
        for frame in self.sse.finish() {
            out.extend(self.push_frame(&frame));
        }
        if self.done {
            return out;
        }
        self.done = true;
        self.stop_all_blocks(&mut out);
        if self.quiet && !self.spoke && self.actions == 0 {
            out.push(ChatEvent::Quiet);
        }
        out.push(ChatEvent::Done);
        out
    }

    fn stop_all_blocks(&mut self, out: &mut Vec<ChatEvent>) {
        let blocks = std::mem::take(&mut self.blocks);
        for (_, block) in blocks {
            self.finish_block(block, out);
        }
    }

    fn finish_block(&mut self, block: BlockKind, out: &mut Vec<ChatEvent>) {
        match block {
            BlockKind::Text => {
                let rest = self.pron.finish();
                self.emit_pieces(rest, out);
            }
            BlockKind::ToolUse {
                name,
                initial,
                json,
            } => {
                if !name.is_empty() {
                    let args = if !json.trim().is_empty() {
                        serde_json::from_str::<Value>(&json).unwrap_or_else(|_| json!({}))
                    } else if let Some(init) = initial {
                        init
                    } else {
                        json!({})
                    };
                    let args = if args.is_object() { args } else { json!({}) };
                    self.actions += 1;
                    out.push(ChatEvent::Action { name, args });
                }
            }
            BlockKind::Thinking => {}
        }
    }

    fn emit_pieces(&mut self, pieces: Vec<(String, Option<String>)>, out: &mut Vec<ChatEvent>) {
        for (text, spoken) in pieces {
            if !self.spoke && text.trim().is_empty() && spoken.is_none() {
                continue;
            }
            self.spoke = true;
            out.push(ChatEvent::Say { text, spoken });
        }
    }
}
