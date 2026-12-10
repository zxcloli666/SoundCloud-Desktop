use std::sync::Mutex;

use scd_voice_agent::{
    Forgot, Kept, NotesPort, Port, Registry, Stack, ToolEnv, TurnCache, VoiceLanguage, add_note,
    drop_note,
};
use serde_json::Value;
use voice_engine::{CommandEvent, Source};

#[derive(Default)]
pub struct FakeNotes(pub Mutex<Vec<String>>);

impl FakeNotes {
    pub fn list(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
}

impl NotesPort for FakeNotes {
    fn remember(&self, text: &str) -> Kept {
        let mut guard = self.0.lock().unwrap();
        let (next, state) = add_note(&guard, text);
        if state == Kept::Ok {
            *guard = next;
        }
        state
    }

    fn forget(&self, text: &str) -> Forgot {
        let mut guard = self.0.lock().unwrap();
        let (next, state) = drop_note(&guard, text);
        if state == Forgot::Ok {
            *guard = next;
        }
        state
    }
}

pub fn cmd() -> CommandEvent {
    CommandEvent {
        id: "turn-1".into(),
        source: Source::Button,
        heard: "сделай".into(),
        normalized: "сделай".into(),
        intent: "none",
        kind_hint: None,
        number: None,
        decision: None,
        chatless: false,
        candidates: Vec::new(),
        group: None,
        step: None,
        steps: None,
    }
}

pub fn run_one(
    registry: &Registry,
    port: &dyn Port,
    notes: &FakeNotes,
    stack: &mut Stack,
    name: &str,
    args: Value,
) -> (scd_voice_agent::Ran, bool, bool, Option<bool>) {
    let mut cache = TurnCache::default();
    let command = cmd();
    let mut env = ToolEnv {
        cmd: &command,
        language: VoiceLanguage::Ru,
        now: 10_000,
        stack,
        cache: &mut cache,
        port,
        notes,
        undo: false,
        ask: false,
        talk: None,
    };
    let ran = registry.run(name, &args, &mut env).unwrap();
    (ran, env.undo, env.ask, env.talk)
}

#[allow(dead_code)]
pub fn voice_tool_label(raw: &str, tool: &str) -> Option<String> {
    let mut key = String::from("vxTool");
    for part in tool.split('_') {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            key.push(first.to_ascii_uppercase());
            key.push_str(chars.as_str());
        }
    }
    let prefix = format!("{key}:");
    for line in raw.lines() {
        let Some(rest) = line.trim().strip_prefix(&prefix) else {
            continue;
        };
        let rest = rest.trim().trim_end_matches(',');
        let quote = rest.chars().next()?;
        if quote != '\'' && quote != '"' {
            return None;
        }
        return rest
            .strip_prefix(quote)?
            .strip_suffix(quote)
            .map(str::to_owned);
    }
    None
}
