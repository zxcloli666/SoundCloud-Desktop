use std::sync::Arc;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};
use voice_chat::{ArgSpec, ArgsSchema};

use super::args::{Args, parse_args};
use super::{Attempt, Tool, ToolEnv, fail, ok_with, tool_ok};
use crate::exec::port::Port;
use crate::history::VoiceIntent;
use crate::texts::{Reply, ReplyKey, Vars, reply};
use crate::types::VoiceLanguage;

const RECOGNIZE_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RecognizeTrackArgs {
    #[serde(default)]
    source: Option<String>,
}

impl Args for RecognizeTrackArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object([("source", ArgSpec::choices(&["system", "mic"]))], &[])
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RecognizeOutcome {
    Matched {
        title: String,
        artist: String,
        urn: Option<String>,
        source: String,
    },
    NoMatch,
    Error(String),
    Cancelled,
    Timeout,
    Unavailable,
}

fn is_terminal_phase(value: &Value) -> bool {
    matches!(
        value.get("phase").and_then(Value::as_str),
        Some("matched" | "no_match" | "error" | "idle")
    )
}

fn extract_matched(value: &Value) -> Option<RecognizeOutcome> {
    let result = value
        .get("result")
        .or_else(|| value.get("match"))
        .unwrap_or(value);
    let track = result.get("track");
    let title = result
        .get("title")
        .and_then(Value::as_str)
        .or_else(|| track.and_then(|t| t.get("title")).and_then(Value::as_str))
        .unwrap_or("")
        .trim()
        .to_owned();
    let artist = result
        .get("artist")
        .and_then(Value::as_str)
        .or_else(|| {
            track
                .and_then(|t| t.get("user"))
                .and_then(|u| u.get("username"))
                .and_then(Value::as_str)
        })
        .unwrap_or("")
        .trim()
        .to_owned();
    if title.is_empty() && artist.is_empty() {
        return None;
    }
    let urn = result
        .get("urn")
        .and_then(Value::as_str)
        .or_else(|| track.and_then(|t| t.get("urn")).and_then(Value::as_str))
        .map(str::to_owned);
    let source = result
        .get("match_source")
        .or_else(|| result.get("provider"))
        .or_else(|| result.get("source"))
        .and_then(Value::as_str)
        .unwrap_or("soundcloud")
        .to_owned();
    Some(RecognizeOutcome::Matched {
        title,
        artist,
        urn,
        source,
    })
}

pub(crate) fn recognize_now(port: &dyn Port, source: &str) -> RecognizeOutcome {
    if !port.has("recognize.start") {
        return RecognizeOutcome::Unavailable;
    }
    if port
        .call("recognize.start", json!({ "source": source }))
        .is_err()
    {
        return RecognizeOutcome::Unavailable;
    }
    let Some(state) =
        port.wait_slice_timeout("recognize.state", RECOGNIZE_TIMEOUT, &is_terminal_phase)
    else {
        if port.has("recognize.stop") {
            let _ = port.call("recognize.stop", Value::Null);
        }
        return RecognizeOutcome::Timeout;
    };
    match state.get("phase").and_then(Value::as_str) {
        Some("matched") => extract_matched(&state).unwrap_or(RecognizeOutcome::NoMatch),
        Some("no_match") => RecognizeOutcome::NoMatch,
        Some("idle") => RecognizeOutcome::Cancelled,
        Some("error") => {
            let code = state
                .get("error_code")
                .and_then(Value::as_str)
                .or_else(|| {
                    state.get("error").and_then(|err| {
                        err.as_str()
                            .or_else(|| err.get("code").and_then(Value::as_str))
                    })
                })
                .unwrap_or("failed")
                .to_owned();
            RecognizeOutcome::Error(code)
        }
        _ => RecognizeOutcome::NoMatch,
    }
}

pub(crate) fn run_quick(port: &dyn Port, language: VoiceLanguage) -> (bool, Reply) {
    match recognize_now(port, "system") {
        RecognizeOutcome::Matched { title, artist, .. } => {
            let vars = Vars {
                name: title,
                artist,
                ..Vars::default()
            };
            (true, reply(language, ReplyKey::RecognizeMatched, &vars))
        }
        RecognizeOutcome::NoMatch => (
            false,
            reply(language, ReplyKey::RecognizeNoMatch, &Vars::default()),
        ),
        RecognizeOutcome::Unavailable
        | RecognizeOutcome::Error(_)
        | RecognizeOutcome::Cancelled
        | RecognizeOutcome::Timeout => (
            false,
            reply(language, ReplyKey::RecognizeUnavailable, &Vars::default()),
        ),
    }
}

struct RecognizeTrackTool;

impl Tool for RecognizeTrackTool {
    fn name(&self) -> &'static str {
        "recognize_track"
    }

    fn description(&self) -> &'static str {
        "Listen to system audio or microphone to identify the currently playing track (Shazam-style). source is 'system' (default) or 'mic'."
    }

    fn args(&self) -> ArgsSchema {
        RecognizeTrackArgs::schema()
    }

    fn returns(&self) -> bool {
        true
    }

    fn targets(&self) -> &'static [&'static str] {
        &["recognize.start", "recognize.stop"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<RecognizeTrackArgs>(raw)?;
        let source = parsed.source.as_deref().unwrap_or("system");
        let run = match recognize_now(env.port, source) {
            RecognizeOutcome::Matched {
                title,
                artist,
                urn,
                source,
            } => {
                let mut res = tool_ok(ok_with(json!({
                    "matched": true,
                    "title": title,
                    "artist": artist,
                    "urn": urn,
                    "source": source,
                })));
                res.intent = Some(VoiceIntent::Recognize);
                res.text = Some(if artist.is_empty() {
                    title
                } else {
                    format!("{artist} - {title}")
                });
                res
            }
            RecognizeOutcome::NoMatch => {
                let mut res = tool_ok(ok_with(json!({
                    "matched": false,
                    "reason": "no_match",
                })));
                res.intent = Some(VoiceIntent::Recognize);
                res
            }
            RecognizeOutcome::Error(code) => fail(&code),
            RecognizeOutcome::Cancelled => fail("cancelled"),
            RecognizeOutcome::Timeout => fail("timeout"),
            RecognizeOutcome::Unavailable => fail("unavailable"),
        };
        Ok(Some((run, args)))
    }
}

pub fn tools() -> Vec<Arc<dyn Tool>> {
    vec![Arc::new(RecognizeTrackTool)]
}
