use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Value, json};
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

use super::args::{Args, parse_args};
use super::{Attempt, Tool, ToolEnv, fail, ok, ok_with, tool_ok};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ActionHistoryArgs {
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    limit: Option<u32>,
}

impl Args for ActionHistoryArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [
                ("mode", ArgSpec::of(ArgType::String)),
                ("limit", ArgSpec::of(ArgType::Integer)),
            ],
            &[],
        )
    }
}

struct ActionHistoryTool;

impl Tool for ActionHistoryTool {
    fn name(&self) -> &'static str {
        "action_history"
    }

    fn description(&self) -> &'static str {
        "Read recent library action history (likes, unlikes, superlikes, dislikes, follows, playlist changes, comments) or clear it. mode is 'recent' (default) or 'clear'; limit is 1..50 (default 20)."
    }

    fn args(&self) -> ArgsSchema {
        ActionHistoryArgs::schema()
    }

    fn returns(&self) -> bool {
        true
    }

    fn targets(&self) -> &'static [&'static str] {
        &[
            "library.action_history_refresh",
            "library.action_history_clear",
        ]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<ActionHistoryArgs>(raw)?;
        let mode = parsed.mode.as_deref().unwrap_or("recent");
        match mode {
            "clear" => {
                let run = match env.port.call("library.action_history_clear", json!(null)) {
                    Ok(_) => tool_ok(ok()),
                    Err(_) => fail("unavailable"),
                };
                Ok(Some((run, args)))
            }
            "recent" => {
                let limit = parsed.limit.unwrap_or(20).clamp(1, 50);
                if env
                    .port
                    .call("library.action_history_refresh", json!({ "limit": limit }))
                    .is_err()
                {
                    return Ok(Some((fail("unavailable"), args)));
                }
                let items = env
                    .port
                    .slice("library.action_history")
                    .and_then(|value| value.get("items").cloned())
                    .unwrap_or_else(|| json!([]));
                let count = items.as_array().map_or(0, Vec::len);
                Ok(Some((
                    tool_ok(ok_with(json!({ "count": count, "items": items }))),
                    args,
                )))
            }
            _ => Ok(Some((fail("invalid_mode"), args))),
        }
    }
}

pub fn tools() -> Vec<Arc<dyn Tool>> {
    vec![Arc::new(ActionHistoryTool)]
}
