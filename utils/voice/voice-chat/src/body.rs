use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::{Map, Value, json};

pub const TEXT_MAX: usize = 500;
pub const HISTORY_MAX: usize = 20;
pub const NOTES_MAX: usize = 30;
pub const TOOLS_MAX: usize = 64;
pub const BLOCK_BYTES: usize = 8 * 1024;
pub const RESULTS_MAX: usize = 16;
pub const NAME_MAX: usize = 40;
pub const OWN_MAX: usize = 300;

const SHED_FIRST: [&str; 4] = ["candidates", "queue_next", "screen", "now_playing"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ArgType {
    String,
    Number,
    Integer,
    Boolean,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ArgSpec {
    #[serde(rename = "type")]
    pub kind: ArgType,
    #[serde(rename = "enum", skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<String>>,
}

impl ArgSpec {
    pub fn of(kind: ArgType) -> Self {
        Self {
            kind,
            options: None,
        }
    }

    pub fn choices(options: &[&str]) -> Self {
        Self {
            kind: ArgType::String,
            options: Some(options.iter().map(|value| (*value).to_owned()).collect()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ArgsSchema {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub properties: BTreeMap<String, ArgSpec>,
    pub required: Vec<String>,
}

impl ArgsSchema {
    pub fn empty() -> Self {
        Self {
            kind: "object",
            properties: BTreeMap::new(),
            required: Vec::new(),
        }
    }

    pub fn object(
        properties: impl IntoIterator<Item = (&'static str, ArgSpec)>,
        required: &[&'static str],
    ) -> Self {
        Self {
            kind: "object",
            properties: properties
                .into_iter()
                .map(|(name, spec)| (name.to_owned(), spec))
                .collect(),
            required: required.iter().map(|name| (*name).to_owned()).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub args: ArgsSchema,
    pub returns: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CallResult {
    pub name: String,
    pub args: Map<String, Value>,
    pub result: Value,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChatRole {
    User,
    Assistant,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ListenerBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum RelationBody {
    Preset { preset: String },
    Own { own: String },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ChatBody {
    pub text: String,
    pub persona: String,
    pub language: String,
    pub context: Map<String, Value>,
    pub history: Vec<ChatMessage>,
    pub notes: Vec<String>,
    pub tools: Vec<ToolSpec>,
    pub results: Vec<CallResult>,
    pub quiet: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listener: Option<ListenerBody>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relation: Option<RelationBody>,
}

#[derive(Clone, Debug, Default)]
pub struct ListenerInput {
    pub gender: Option<String>,
    pub name: String,
    pub address: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct RelationInput {
    pub role: Option<String>,
    pub own: String,
}

#[derive(Clone, Debug)]
pub struct BodyInput {
    pub text: String,
    pub persona: String,
    pub language: String,
    pub context: Map<String, Value>,
    pub history: Vec<ChatMessage>,
    pub notes: Vec<String>,
    pub tools: Vec<ToolSpec>,
    pub results: Vec<CallResult>,
    pub quiet: bool,
    pub listener: ListenerInput,
    pub relation: RelationInput,
}

pub fn bytes_of(value: &impl Serialize) -> usize {
    serde_json::to_string(value).map_or(usize::MAX, |text| text.len())
}

pub fn clip(text: &str, max: usize) -> String {
    text.trim().chars().take(max).collect()
}

pub fn one_line(text: &str, max: usize) -> String {
    let flat: String = text
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') {
                ' '
            } else {
                c
            }
        })
        .collect();
    clip(&flat, max).trim().to_owned()
}

fn fit_context(mut context: Map<String, Value>) -> Map<String, Value> {
    for key in SHED_FIRST {
        if bytes_of(&context) <= BLOCK_BYTES {
            return context;
        }
        context.remove(key);
    }
    if bytes_of(&context) <= BLOCK_BYTES {
        context
    } else {
        Map::new()
    }
}

fn fit_results(results: &[CallResult]) -> Vec<CallResult> {
    let start = results.len().saturating_sub(RESULTS_MAX);
    let mut kept: Vec<CallResult> = Vec::new();
    for call in results[start..].iter().rev() {
        let mut next = Vec::with_capacity(kept.len() + 1);
        next.push(call.clone());
        next.extend(kept.iter().cloned());
        if bytes_of(&next) <= BLOCK_BYTES {
            kept = next;
            continue;
        }
        if !kept.is_empty() {
            break;
        }
        kept.insert(
            0,
            CallResult {
                name: call.name.clone(),
                args: call.args.clone(),
                result: json!({ "ok": false, "reason": "too_large" }),
            },
        );
    }
    kept
}

fn even_tail(history: &[ChatMessage]) -> Vec<ChatMessage> {
    let start = history.len().saturating_sub(HISTORY_MAX);
    let mut tail = &history[start..];
    if tail.first().is_some_and(|m| m.role == ChatRole::Assistant) {
        tail = &tail[1..];
    }
    tail.iter()
        .map(|message| ChatMessage {
            role: message.role,
            text: clip(&message.text, TEXT_MAX),
        })
        .collect()
}

fn listener_of(input: &ListenerInput) -> Option<ListenerBody> {
    let name = one_line(&input.name, NAME_MAX);
    let name = (!name.is_empty()).then_some(name);
    if input.gender.is_none() && name.is_none() && input.address.is_none() {
        return None;
    }
    Some(ListenerBody {
        gender: input.gender.clone(),
        name,
        address: input.address.clone(),
    })
}

fn relation_of(input: &RelationInput) -> Option<RelationBody> {
    let role = input.role.as_deref()?;
    if role == "own" {
        let own = one_line(&input.own, OWN_MAX);
        return (!own.is_empty()).then_some(RelationBody::Own { own });
    }
    Some(RelationBody::Preset {
        preset: role.to_owned(),
    })
}

pub fn build_body(input: BodyInput) -> ChatBody {
    let notes_start = input.notes.len().saturating_sub(NOTES_MAX);
    ChatBody {
        text: clip(&input.text, TEXT_MAX),
        persona: input.persona,
        language: input.language,
        context: fit_context(input.context),
        history: even_tail(&input.history),
        notes: input.notes[notes_start..].to_vec(),
        tools: input.tools.into_iter().take(TOOLS_MAX).collect(),
        results: fit_results(&input.results),
        quiet: input.quiet,
        listener: listener_of(&input.listener),
        relation: relation_of(&input.relation),
    }
}
