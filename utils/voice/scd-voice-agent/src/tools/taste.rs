use std::sync::Arc;

use serde_json::{Value, json};
use voice_chat::ArgsSchema;

use super::args::{Args, parse_args};
use super::intent::ToggleArgs;
use super::{Attempt, Tool, ToolEnv, fail, ok, tool_ok};
use crate::exec::port::{Port, invoke};

const LOCAL_PREFIX: &str = "local:tracks:";

fn current_remote(port: &dyn Port) -> Result<String, &'static str> {
    let Some(urn) = port.view().urn().map(str::to_owned) else {
        return Err("nothing_playing");
    };
    if urn.starts_with(LOCAL_PREFIX) {
        return Err("local_track");
    }
    Ok(urn)
}

fn reaction_flag(port: &dyn Port, urn: &str, field: &str) -> bool {
    port.slice(&format!("reaction:{urn}"))
        .and_then(|v| v.get(field).and_then(Value::as_bool))
        .unwrap_or(false)
}

fn quota_full(port: &dyn Port) -> bool {
    let Some(quota) = port
        .slice("library.counts")
        .and_then(|v| v.get("superlikes").cloned())
    else {
        return false;
    };
    let used = quota.get("used").and_then(Value::as_u64).unwrap_or(0);
    quota
        .get("limit")
        .and_then(Value::as_u64)
        .is_some_and(|limit| used >= limit)
}

struct DislikeTool;

impl Tool for DislikeTool {
    fn name(&self) -> &'static str {
        "dislike"
    }

    fn description(&self) -> &'static str {
        "Dislike the current track: it is skipped now and kept out of waves and recommendations. on=false removes the dislike of the current track."
    }

    fn args(&self) -> ArgsSchema {
        ToggleArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["library.dislike", "library.set_disliked"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<ToggleArgs>(raw)?;
        let urn = match current_remote(env.port) {
            Ok(urn) => urn,
            Err(reason) => return Ok(Some((fail(reason), args))),
        };
        if !parsed.on {
            if invoke(
                env.port,
                "library.set_disliked",
                json!({ "urn": urn, "on": false }),
            )
            .is_err()
            {
                return Ok(Some((fail("failed"), args)));
            }
            return Ok(Some((tool_ok(ok()), args)));
        }
        if reaction_flag(env.port, &urn, "disliked") {
            return Ok(Some((tool_ok(ok()), args)));
        }
        let done = invoke(env.port, "library.dislike", json!({ "urn": urn }))
            .ok()
            .and_then(|v| v.get("done").and_then(Value::as_bool))
            .unwrap_or(false);
        let run = if done { tool_ok(ok()) } else { fail("failed") };
        Ok(Some((run, args)))
    }
}

struct SuperlikeTool;

impl Tool for SuperlikeTool {
    fn name(&self) -> &'static str {
        "superlike"
    }

    fn description(&self) -> &'static str {
        "Superlike the current track, a stronger like that shapes recommendations most. Superlikes are limited: quota_full means the app now shows the user how to free one. on=false removes the superlike."
    }

    fn args(&self) -> ArgsSchema {
        ToggleArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["library.superlike"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<ToggleArgs>(raw)?;
        let urn = match current_remote(env.port) {
            Ok(urn) => urn,
            Err(reason) => return Ok(Some((fail(reason), args))),
        };
        if reaction_flag(env.port, &urn, "superliked") == parsed.on {
            return Ok(Some((tool_ok(ok()), args)));
        }
        if !parsed.on {
            let ok_off = matches!(
                invoke(
                    env.port,
                    "library.superlike",
                    json!({ "urn": urn, "on": false }),
                ),
                Ok(Value::Bool(true))
            );
            let run = if ok_off {
                tool_ok(ok())
            } else {
                fail("failed")
            };
            return Ok(Some((run, args)));
        }
        let was_full = quota_full(env.port);
        let added = matches!(
            invoke(
                env.port,
                "library.superlike",
                json!({ "urn": urn, "on": true }),
            ),
            Ok(Value::Bool(true))
        );
        if added {
            return Ok(Some((tool_ok(ok()), args)));
        }
        let reason = if was_full || quota_full(env.port) {
            "quota_full"
        } else {
            "failed"
        };
        Ok(Some((fail(reason), args)))
    }
}

pub fn tools() -> Vec<Arc<dyn Tool>> {
    vec![Arc::new(DislikeTool), Arc::new(SuperlikeTool)]
}
