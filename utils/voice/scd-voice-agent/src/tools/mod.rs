pub mod account;
mod action_history;
pub mod app;
mod args;
pub mod buttons;
pub mod catalog;
mod discover_shop;
mod intent;
mod list_read;
pub mod lists;
mod lyrics;
mod memory;
mod miniplayer;
mod news;
mod numeric;
pub mod open_rooms;
pub mod pages;
mod player;
mod playlist;
pub mod recognize;
pub mod screen;
mod screen_actions;
pub mod settings;
mod settings_io;
pub mod sound;
pub mod stations;
mod switches;
mod talk;
mod targets;
pub mod taste;
pub mod together;

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::{Map, Value, json};
use voice_chat::{ArgsSchema, TOOLS_MAX, ToolSpec};
use voice_engine::{CommandEvent, EntityEvent};

use crate::exec::Port;
use crate::exec::undo::Stack;
use crate::history::{VoiceEntityKind, VoiceIntent, VoiceToolMark};
use crate::notes::{Forgot, Kept};
use crate::types::VoiceLanguage;

pub use args::{ARG_TEXT_MAX, Args, EmptyArgs, clean_args, parse_args};
pub(crate) use news::read_latest_news;
pub use targets::{EXTRA_TOOL_TARGETS, TOOL_TARGETS, VOICE_TOOL_TARGETS, all_tool_targets};

pub trait NotesPort: Send + Sync {
    fn remember(&self, text: &str) -> Kept;
    fn forget(&self, text: &str) -> Forgot;
}

impl NotesPort for crate::handle::VoiceHandle {
    fn remember(&self, text: &str) -> Kept {
        self.remember_note(text)
    }

    fn forget(&self, text: &str) -> Forgot {
        self.forget_note_by_text(text)
    }
}

#[derive(Debug, Clone, Default)]
pub struct TurnCache {
    pub found: HashMap<(String, String), EntityEvent>,
    pub done: HashMap<(String, String), String>,
}

impl TurnCache {
    pub fn seeded(candidates: &[EntityEvent]) -> Self {
        let mut found = HashMap::new();
        for entity in candidates {
            found.insert((entity.kind.to_owned(), entity.id.clone()), entity.clone());
        }
        Self {
            found,
            done: HashMap::new(),
        }
    }
}

pub struct ToolEnv<'a> {
    pub cmd: &'a CommandEvent,
    pub language: VoiceLanguage,
    pub now: i64,
    pub stack: &'a mut Stack,
    pub cache: &'a mut TurnCache,
    pub port: &'a dyn Port,
    pub notes: &'a dyn NotesPort,
    pub undo: bool,
    pub ask: bool,
    pub talk: Option<bool>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolRun {
    pub result: Value,
    pub intent: Option<VoiceIntent>,
    pub kind: Option<VoiceEntityKind>,
    pub text: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ran {
    pub name: String,
    pub args: Map<String, Value>,
    pub result: Value,
    pub returns: bool,
    pub mark: VoiceToolMark,
}

pub type Attempt = Result<Option<(ToolRun, Map<String, Value>)>, String>;

pub trait Tool: Send + Sync {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn args(&self) -> ArgsSchema;
    fn returns(&self) -> bool {
        false
    }
    fn targets(&self) -> &'static [&'static str] {
        &[]
    }
    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt;
}

pub fn ok() -> Value {
    json!({ "ok": true })
}

pub fn ok_with(extra: Value) -> Value {
    let mut map = extra.as_object().cloned().unwrap_or_default();
    map.insert("ok".to_owned(), Value::Bool(true));
    Value::Object(map)
}

pub fn fail(reason: &str) -> ToolRun {
    ToolRun {
        result: json!({ "ok": false, "reason": reason }),
        intent: None,
        kind: None,
        text: None,
    }
}

pub fn fail_with(reason: &str, extra: Value) -> ToolRun {
    let mut map = extra.as_object().cloned().unwrap_or_default();
    map.insert("ok".to_owned(), Value::Bool(false));
    map.insert("reason".to_owned(), Value::String(reason.to_owned()));
    ToolRun {
        result: Value::Object(map),
        intent: None,
        kind: None,
        text: None,
    }
}

pub fn tool_ok(result: Value) -> ToolRun {
    ToolRun {
        result,
        intent: None,
        kind: None,
        text: None,
    }
}

fn all_tools() -> Vec<Arc<dyn Tool>> {
    let mut all = player::tools();
    all.extend(catalog::tools());
    all.extend(lists::tools());
    all.extend(app::tools());
    all.extend(screen::tools());
    all.extend(sound::tools());
    all.extend(buttons::tools());
    all.extend(stations::tools());
    all.extend(taste::tools());
    all.extend(together::tools());
    all.extend(account::tools());
    all.extend(talk::tools());
    all.extend(memory::tools());
    all.extend(news::tools());
    all.extend(miniplayer::tools());
    all.extend(discover_shop::tools());
    all.extend(action_history::tools());
    all.extend(recognize::tools());
    all
}

pub struct Registry {
    tools: Vec<Arc<dyn Tool>>,
}

impl Registry {
    pub fn new(tools: Vec<Arc<dyn Tool>>) -> Self {
        let mut kept: Vec<Arc<dyn Tool>> = Vec::new();
        for tool in tools {
            if kept.len() >= TOOLS_MAX {
                break;
            }
            if kept.iter().all(|seen| seen.name() != tool.name()) {
                kept.push(tool);
            }
        }
        Self { tools: kept }
    }

    pub fn for_port(port: &dyn Port) -> Self {
        let available = all_tools()
            .into_iter()
            .filter(|tool| tool.targets().iter().all(|method| port.has(method)))
            .collect();
        Self::new(available)
    }

    pub fn standard() -> Self {
        Self::new(all_tools())
    }

    pub fn specs(&self) -> Vec<ToolSpec> {
        self.tools
            .iter()
            .map(|tool| ToolSpec {
                name: tool.name().to_owned(),
                description: tool.description().to_owned(),
                args: tool.args(),
                returns: tool.returns(),
            })
            .collect()
    }

    pub fn names(&self) -> Vec<&'static str> {
        self.tools.iter().map(|tool| tool.name()).collect()
    }

    pub fn crashed(&self, name: &str) -> Ran {
        missed(name, "failed", true)
    }

    pub fn run(&self, name: &str, raw: &Value, env: &mut ToolEnv<'_>) -> Option<Ran> {
        let Some(tool) = self.tools.iter().find(|tool| tool.name() == name) else {
            return Some(missed(name, "unknown_tool", false));
        };
        let (run, args) = match tool.run(raw, env) {
            Ok(Some(ran)) => ran,
            Ok(None) => return None,
            Err(reason) => return Some(missed(name, &reason, true)),
        };
        let ok = run
            .result
            .get("ok")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        Some(Ran {
            name: name.to_owned(),
            args,
            result: run.result,
            returns: tool.returns() || !ok,
            mark: VoiceToolMark {
                tool: name.to_owned(),
                ok,
                intent: run.intent,
                kind: run.kind,
                text: run.text,
            },
        })
    }
}

fn missed(name: &str, reason: &str, returns: bool) -> Ran {
    Ran {
        name: name.to_owned(),
        args: Map::new(),
        result: json!({ "ok": false, "reason": reason }),
        returns,
        mark: VoiceToolMark {
            tool: name.to_owned(),
            ok: false,
            intent: None,
            kind: None,
            text: None,
        },
    }
}
