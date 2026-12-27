use serde::Deserialize;
use serde_json::{Value, json};
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

use super::args::{Args, parse_args};
use super::{Attempt, Tool, ToolEnv, fail, ok, ok_with, tool_ok};
use crate::exec::port::invoke;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LyricsArgs {
    open: bool,
}

impl Args for LyricsArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object([("open", ArgSpec::of(ArgType::Boolean))], &["open"])
    }
}

pub(super) struct LyricsTool;

impl Tool for LyricsTool {
    fn name(&self) -> &'static str {
        "lyrics"
    }

    fn description(&self) -> &'static str {
        "Open or close the lyrics panel of the current track."
    }

    fn args(&self) -> ArgsSchema {
        LyricsArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["lyrics.open", "lyrics.close"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<LyricsArgs>(raw)?;
        if parsed.open {
            let Some(urn) = env.port.view().urn().map(str::to_owned) else {
                return Ok(Some((fail("nothing_playing"), args)));
            };
            if invoke(env.port, "lyrics.open", json!({ "urn": urn })).is_err() {
                return Ok(Some((fail("failed"), args)));
            }
            return Ok(Some((tool_ok(ok()), args)));
        }
        let active = env
            .port
            .slice("lyrics.active")
            .and_then(|v| v.get("track").and_then(Value::as_str).map(str::to_owned));
        let urn = active.or_else(|| env.port.view().urn().map(str::to_owned));
        if let Some(urn) = urn
            && invoke(env.port, "lyrics.close", json!({ "urn": urn })).is_err()
        {
            return Ok(Some((fail("failed"), args)));
        }
        Ok(Some((tool_ok(ok()), args)))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LyricsAlignArgs {
    #[serde(default)]
    mode: Option<String>,
}

impl Args for LyricsAlignArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object([("mode", ArgSpec::choices(&["local", "server"]))], &[])
    }
}

pub(super) struct LyricsAlignTool;

impl Tool for LyricsAlignTool {
    fn name(&self) -> &'static str {
        "lyrics_align"
    }

    fn description(&self) -> &'static str {
        "Sync plain or line-synced lyrics of the current track to the audio on this PC (local) or on the server (STAR)."
    }

    fn args(&self) -> ArgsSchema {
        LyricsAlignArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["lyrics.align", "lyrics_align.start"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<LyricsAlignArgs>(raw)?;
        let Some(urn) = env.port.view().urn().map(str::to_owned) else {
            return Ok(Some((fail("nothing_playing"), args)));
        };
        let mode = parsed.mode.as_deref();
        if urn.starts_with("local:tracks:") && mode != Some("local") {
            return Ok(Some((fail("local_track"), args)));
        }
        let entry = env.port.slice(&format!("lyrics:{urn}"));
        let status = entry
            .as_ref()
            .and_then(|e| e.get("status").and_then(Value::as_str));
        let is_synced = status == Some("synced");
        let has_words = entry.as_ref().is_some_and(entry_has_words);
        if status == Some("none") {
            return Ok(Some((fail("unavailable"), args)));
        }
        if is_synced && has_words {
            return Ok(Some((fail("already_synced"), args)));
        }
        let local_ready = env
            .port
            .slice("lyrics_align.model")
            .and_then(|v| v.get("state").and_then(Value::as_str).map(|s| s == "ready"))
            .unwrap_or(false);
        let local_busy = env.port.slice("lyrics_align.jobs").is_some_and(|v| {
            let active = v
                .pointer("/active/urn")
                .and_then(Value::as_str)
                .is_some_and(|u| u == urn);
            let queued = v
                .get("queued")
                .and_then(Value::as_array)
                .is_some_and(|arr| arr.iter().any(|item| item.as_str() == Some(urn.as_str())));
            active || queued
        });
        let server_queued = entry.as_ref().is_some_and(|e| {
            e.get("align_requesting").and_then(Value::as_bool) == Some(true)
                || e.get("align_status").and_then(Value::as_str) == Some("queued")
        });
        let server_unavailable = entry
            .as_ref()
            .is_some_and(|e| e.get("align_status").and_then(Value::as_str) == Some("unavailable"));
        let is_own = entry
            .as_ref()
            .and_then(|e| e.get("own").and_then(Value::as_bool))
            .unwrap_or(false);

        let use_local = match mode {
            Some("local") => {
                if local_busy {
                    return Ok(Some((tool_ok(ok_with(json!({ "queued": true }))), args)));
                }
                if !local_ready {
                    return Ok(Some((fail("model_missing"), args)));
                }
                true
            }
            Some("server") => {
                if is_synced {
                    return Ok(Some((fail("already_synced"), args)));
                }
                if server_queued {
                    return Ok(Some((tool_ok(ok_with(json!({ "queued": true }))), args)));
                }
                if server_unavailable || is_own {
                    return Ok(Some((fail("unavailable"), args)));
                }
                false
            }
            _ => {
                if is_synced {
                    if local_busy {
                        return Ok(Some((tool_ok(ok_with(json!({ "queued": true }))), args)));
                    }
                    if !local_ready {
                        return Ok(Some((fail("already_synced"), args)));
                    }
                    true
                } else if local_busy || server_queued {
                    return Ok(Some((tool_ok(ok_with(json!({ "queued": true }))), args)));
                } else if is_own {
                    if !local_ready {
                        return Ok(Some((fail("model_missing"), args)));
                    }
                    true
                } else if server_unavailable {
                    if !local_ready {
                        return Ok(Some((fail("unavailable"), args)));
                    }
                    true
                } else {
                    false
                }
            }
        };
        let method = if use_local {
            "lyrics_align.start"
        } else {
            "lyrics.align"
        };
        if invoke(env.port, method, json!({ "urn": urn })).is_err() {
            return Ok(Some((fail("failed"), args)));
        }
        Ok(Some((tool_ok(ok()), args)))
    }
}

fn entry_has_words(entry: &Value) -> bool {
    entry.get("has_words").and_then(Value::as_bool) == Some(true)
        || entry
            .get("lines")
            .and_then(Value::as_array)
            .is_some_and(|lines| {
                lines
                    .iter()
                    .any(|line| line.get("words").and_then(Value::as_bool) == Some(true))
            })
}
