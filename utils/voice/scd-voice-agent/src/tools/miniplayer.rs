use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Value, json};
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

use super::args::{Args, parse_args};
use super::intent::ToggleArgs;
use super::{Attempt, Tool, ToolEnv, fail, ok_with, tool_ok};
use crate::exec::port::invoke;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MiniPlayerOpenArgs {
    open: bool,
}

impl Args for MiniPlayerOpenArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object([("open", ArgSpec::of(ArgType::Boolean))], &["open"])
    }
}

fn disabled(env: &ToolEnv<'_>) -> bool {
    env.port
        .slice("settings.desktop")
        .and_then(|v| v.get("disable_mini_player")?.as_bool())
        .unwrap_or(false)
}

struct MiniPlayerTool;

impl Tool for MiniPlayerTool {
    fn name(&self) -> &'static str {
        "mini_player"
    }

    fn description(&self) -> &'static str {
        "Open or close the floating mini player window."
    }

    fn args(&self) -> ArgsSchema {
        MiniPlayerOpenArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["miniplayer.open", "miniplayer.close"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<MiniPlayerOpenArgs>(raw)?;
        if disabled(env) {
            return Ok(Some((fail("mini_player_disabled"), args)));
        }
        let method = if parsed.open {
            "miniplayer.open"
        } else {
            "miniplayer.close"
        };
        if invoke(env.port, method, Value::Null).is_err() {
            return Ok(Some((fail("failed"), args)));
        }
        Ok(Some((
            tool_ok(ok_with(json!({ "open": parsed.open }))),
            args,
        )))
    }
}

struct MiniPlayerGameModeTool;

impl Tool for MiniPlayerGameModeTool {
    fn name(&self) -> &'static str {
        "mini_player_game_mode"
    }

    fn description(&self) -> &'static str {
        "Turn mini player game mode on (always on top, never takes focus) or off (normal window)."
    }

    fn args(&self) -> ArgsSchema {
        ToggleArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["miniplayer.set_mode"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<ToggleArgs>(raw)?;
        if disabled(env) {
            return Ok(Some((fail("mini_player_disabled"), args)));
        }
        let mode = if parsed.on { "game" } else { "normal" };
        if invoke(env.port, "miniplayer.set_mode", json!({ "mode": mode })).is_err() {
            return Ok(Some((fail("failed"), args)));
        }
        Ok(Some((tool_ok(ok_with(json!({ "mode": mode }))), args)))
    }
}

struct MiniPlayerClickThroughTool;

impl Tool for MiniPlayerClickThroughTool {
    fn name(&self) -> &'static str {
        "mini_player_click_through"
    }

    fn description(&self) -> &'static str {
        "Turn mini player click-through on or off. Only works while game mode is active."
    }

    fn args(&self) -> ArgsSchema {
        ToggleArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["miniplayer.set_click_through"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<ToggleArgs>(raw)?;
        if disabled(env) {
            return Ok(Some((fail("mini_player_disabled"), args)));
        }
        if let Err(err) = invoke(
            env.port,
            "miniplayer.set_click_through",
            json!({ "enabled": parsed.on }),
        ) {
            let reason = if err.contains("game mode") {
                "game_mode_required"
            } else {
                "failed"
            };
            return Ok(Some((fail(reason), args)));
        }
        Ok(Some((
            tool_ok(ok_with(json!({ "click_through": parsed.on }))),
            args,
        )))
    }
}

pub fn tools() -> Vec<Arc<dyn Tool>> {
    vec![
        Arc::new(MiniPlayerTool),
        Arc::new(MiniPlayerGameModeTool),
        Arc::new(MiniPlayerClickThroughTool),
    ]
}
