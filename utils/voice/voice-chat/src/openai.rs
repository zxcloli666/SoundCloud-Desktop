use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::body::{CallResult, ChatBody, ChatRole};
use crate::event::ChatEvent;
use crate::prompt::{PronunciationStream, build_prompt, format_results};
use crate::sse::{Frame, Parser as SseParser};

pub fn build_request(body: &ChatBody, model: &str, extra_tool_results: &[CallResult]) -> Value {
    let (system, mut direct) = build_prompt(body);
    if !extra_tool_results.is_empty() {
        let extra = format_results(extra_tool_results);
        if let Some(last) = direct.last_mut().filter(|m| m.role == ChatRole::User) {
            last.content.push_str("\n\n");
            last.content.push_str(&extra);
        } else {
            direct.push(crate::prompt::DirectMessage {
                role: ChatRole::User,
                content: extra,
            });
        }
    }

    let mut messages = vec![json!({
        "role": "system",
        "content": system,
    })];
    for msg in direct {
        let role = match msg.role {
            ChatRole::User => "user",
            ChatRole::Assistant => "assistant",
        };
        messages.push(json!({
            "role": role,
            "content": msg.content,
        }));
    }

    let mut req = json!({
        "model": model,
        "messages": messages,
        "stream": true,
        "temperature": 0.7,
        "max_tokens": 512,
    });

    if !body.tools.is_empty() {
        let tools: Vec<Value> = body
            .tools
            .iter()
            .map(|t| {
                json!({
                    "type": "function",
                    "function": {
                        "name": t.name,
                        "description": t.description,
                        "parameters": t.args,
                    }
                })
            })
            .collect();
        req["tools"] = Value::Array(tools);
    }

    req
}

#[derive(Default)]
struct ThinkFilter {
    in_think: bool,
    pending: String,
}

impl ThinkFilter {
    fn push(&mut self, delta: &str) -> String {
        self.pending.push_str(delta);
        let mut out = String::new();
        loop {
            if self.in_think {
                if let Some(idx) = self.pending.find("</think>") {
                    self.pending.drain(..idx + "</think>".len());
                    self.in_think = false;
                } else {
                    let keep = self.pending.len().min("</think>".len().saturating_sub(1));
                    let drop_len = self.pending.len() - keep;
                    if drop_len > 0 {
                        let boundary = floor_char_boundary(&self.pending, drop_len);
                        self.pending.drain(..boundary);
                    }
                    break;
                }
            } else if let Some(idx) = self.pending.find("<think>") {
                out.push_str(&self.pending[..idx]);
                self.pending.drain(..idx + "<think>".len());
                self.in_think = true;
            } else {
                let keep = self.pending.len().min("<think>".len().saturating_sub(1));
                let emit_len = self.pending.len() - keep;
                if emit_len > 0 {
                    let boundary = floor_char_boundary(&self.pending, emit_len);
                    out.push_str(&self.pending[..boundary]);
                    self.pending.drain(..boundary);
                }
                break;
            }
        }
        out
    }

    fn finish(&mut self) -> String {
        if self.in_think {
            self.pending.clear();
            self.in_think = false;
            String::new()
        } else {
            std::mem::take(&mut self.pending)
        }
    }
}

fn floor_char_boundary(s: &str, mut idx: usize) -> usize {
    idx = idx.min(s.len());
    while idx > 0 && !s.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

#[derive(Default)]
struct PendingToolCall {
    name: String,
    args: String,
}

pub struct OpenAiStreamParser {
    sse: SseParser,
    think: ThinkFilter,
    pron: PronunciationStream,
    tool_calls: BTreeMap<usize, PendingToolCall>,
    next_tool_index: usize,
    quiet: bool,
    spoke: bool,
    actions: usize,
    done: bool,
}

impl OpenAiStreamParser {
    pub fn new(quiet: bool) -> Self {
        Self {
            sse: SseParser::default(),
            think: ThinkFilter::default(),
            pron: PronunciationStream::default(),
            tool_calls: BTreeMap::new(),
            next_tool_index: 0,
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
        let data = frame.data.trim();
        if data == "[DONE]" {
            return self.finish_inner();
        }
        let Ok(value) = serde_json::from_str::<Value>(data) else {
            return Vec::new();
        };
        if let Some(err) = value.get("error").filter(|v| !v.is_null()) {
            let code = err
                .get("code")
                .or_else(|| err.get("type"))
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or("provider_failed");
            self.done = true;
            return vec![ChatEvent::error(code)];
        }
        let mut out = Vec::new();
        let Some(choice) = value
            .get("choices")
            .and_then(Value::as_array)
            .and_then(|c| c.first())
        else {
            return out;
        };
        if let Some(delta) = choice.get("delta") {
            if let Some(content) = delta.get("content").and_then(Value::as_str) {
                let visible = self.think.push(content);
                self.emit_text(&visible, &mut out);
            }
            if let Some(calls) = delta.get("tool_calls").and_then(Value::as_array) {
                for call in calls {
                    let index = match call.get("index").and_then(Value::as_u64) {
                        Some(idx) => {
                            let idx = idx as usize;
                            self.next_tool_index = self.next_tool_index.max(idx + 1);
                            idx
                        }
                        None => {
                            let starts_new = call
                                .get("id")
                                .and_then(Value::as_str)
                                .is_some_and(|s| !s.is_empty())
                                || call
                                    .pointer("/function/name")
                                    .and_then(Value::as_str)
                                    .is_some_and(|s| !s.is_empty());
                            if starts_new || self.tool_calls.is_empty() {
                                let idx = self.next_tool_index;
                                self.next_tool_index += 1;
                                idx
                            } else {
                                self.tool_calls.keys().next_back().copied().unwrap_or(0)
                            }
                        }
                    };
                    let entry = self.tool_calls.entry(index).or_default();
                    if let Some(func) = call.get("function") {
                        if let Some(name) = func.get("name").and_then(Value::as_str) {
                            entry.name.push_str(name);
                        }
                        if let Some(args) = func.get("arguments").and_then(Value::as_str) {
                            entry.args.push_str(args);
                        }
                    }
                }
            }
        }
        if choice
            .get("finish_reason")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .is_some()
        {
            let tail = self.think.finish();
            self.emit_text(&tail, &mut out);
            let rest = self.pron.finish();
            self.emit_pieces(rest, &mut out);
            self.flush_tools(&mut out);
        }
        out
    }

    pub fn finish(&mut self) -> Vec<ChatEvent> {
        let mut out = Vec::new();
        for frame in self.sse.finish() {
            out.extend(self.push_frame(&frame));
        }
        out.extend(self.finish_inner());
        out
    }

    fn finish_inner(&mut self) -> Vec<ChatEvent> {
        if self.done {
            return Vec::new();
        }
        self.done = true;
        let mut out = Vec::new();
        let tail = self.think.finish();
        self.emit_text(&tail, &mut out);
        let rest = self.pron.finish();
        self.emit_pieces(rest, &mut out);
        self.flush_tools(&mut out);
        if self.quiet && !self.spoke && self.actions == 0 {
            out.push(ChatEvent::Quiet);
        }
        out.push(ChatEvent::Done);
        out
    }

    fn emit_text(&mut self, text: &str, out: &mut Vec<ChatEvent>) {
        if text.is_empty() {
            return;
        }
        let pieces = self.pron.push(text);
        self.emit_pieces(pieces, out);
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

    fn flush_tools(&mut self, out: &mut Vec<ChatEvent>) {
        let calls = std::mem::take(&mut self.tool_calls);
        for (_, call) in calls {
            if call.name.is_empty() {
                continue;
            }
            let args = if call.args.trim().is_empty() {
                json!({})
            } else {
                serde_json::from_str::<Value>(&call.args).unwrap_or_else(|_| json!({}))
            };
            let args = if args.is_object() { args } else { json!({}) };
            self.actions += 1;
            out.push(ChatEvent::Action {
                name: call.name,
                args,
            });
        }
    }
}
