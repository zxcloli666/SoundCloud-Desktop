use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use sc_api::testing::{endpoints, net};
use sc_api::{Api, Session};
use scd_voice_agent::chat::{ChatSink, ChatStep, TurnEnd};
use scd_voice_agent::{ChatRunner, Ran, Sink, Stack, VoiceToolMark};
use serde_json::{Map, Value, json};
use voice_chat::{BodyInput, CallResult, ChatBody, ListenerInput, RelationInput, build_body};
use voice_engine::{Chat, CommandEvent, Outcome, Source};

pub fn command(intent: &'static str, heard: &str, chatless: bool) -> CommandEvent {
    CommandEvent {
        id: "c1".into(),
        source: Source::Button,
        heard: heard.into(),
        normalized: heard.into(),
        intent,
        kind_hint: None,
        number: None,
        decision: None,
        chatless,
        candidates: Vec::new(),
        group: None,
        step: None,
        steps: None,
    }
}

pub fn body_of(text: &str, results: &[CallResult]) -> ChatBody {
    build_body(BodyInput {
        text: text.into(),
        persona: "loli".into(),
        language: "ru".into(),
        context: Map::new(),
        history: Vec::new(),
        notes: Vec::new(),
        tools: Vec::new(),
        results: results.to_vec(),
        quiet: false,
        listener: ListenerInput::default(),
        relation: RelationInput::default(),
    })
}

pub fn blank_body(results: &[CallResult]) -> ChatBody {
    body_of("как дела", results)
}

pub fn ran_of(name: &str, returns: bool) -> Ran {
    Ran {
        name: name.to_owned(),
        args: Map::new(),
        result: json!({ "ok": true }),
        returns,
        mark: VoiceToolMark {
            tool: name.to_owned(),
            ok: true,
            intent: None,
            kind: None,
            text: None,
        },
    }
}

pub fn api_for(dir: &Path, base: &str) -> Api {
    let api = Api::new(net(dir), endpoints(base, base, "http://127.0.0.1:9"));
    api.set_session(Some(Session {
        token: "tok".into(),
        premium: true,
    }));
    api
}

pub fn api_json(status: u16, code: Option<&str>) -> String {
    let mut value = json!({ "statusCode": status, "message": "why", "error": "Reason" });
    if let Some(code) = code {
        value["code"] = Value::String(code.to_owned());
    }
    value.to_string()
}

#[derive(Default)]
pub struct SinkLog(pub Mutex<Vec<(String, String)>>);

impl ChatSink for SinkLog {
    fn send_chat(&self, id: String, step: Chat) {
        let label = match step {
            Chat::Open { speak } => format!("open:{speak}"),
            Chat::Text(text) => format!("text:{text}"),
            Chat::Close => "close".into(),
            Chat::Cut => "cut".into(),
            Chat::Cancel => "cancel".into(),
        };
        self.0.lock().unwrap().push((id, label));
    }
}

pub struct StubChat(pub TurnEnd);

impl ChatRunner for StubChat {
    fn run_chat(&self, _: &CommandEvent, _: &mut Stack) -> ChatStep {
        ChatStep {
            end: self.0.clone(),
            undo: false,
            ask: false,
            talk: None,
        }
    }
}

#[derive(Default)]
pub struct RecordedSink {
    pub done: Mutex<Vec<(String, Outcome)>>,
    pub rereads: Mutex<Vec<String>>,
    pub reread_ok: AtomicBool,
    pub chat_steps: Mutex<Vec<(String, String)>>,
}

impl Sink for RecordedSink {
    fn done(&self, id: &str, outcome: Outcome) {
        self.done.lock().unwrap().push((id.to_owned(), outcome));
    }

    fn reread(&self, id: &str) -> bool {
        self.rereads.lock().unwrap().push(id.to_owned());
        self.reread_ok.load(Ordering::SeqCst)
    }
}

impl ChatSink for RecordedSink {
    fn send_chat(&self, id: String, step: Chat) {
        let name = match step {
            Chat::Open { .. } => "open",
            Chat::Text(_) => "text",
            Chat::Close => "close",
            Chat::Cut => "cut",
            Chat::Cancel => "cancel",
        };
        self.chat_steps.lock().unwrap().push((id, name.to_owned()));
    }
}

pub fn shared<T>(value: T) -> Arc<Mutex<T>> {
    Arc::new(Mutex::new(value))
}
