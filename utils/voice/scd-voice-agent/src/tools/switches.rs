use serde::Deserialize;
use serde_json::Value;
use voice_chat::{ArgSpec, ArgsSchema};

use super::args::{Args, parse_args};
use super::intent::{ToggleArgs, run_intent};
use super::{Attempt, Tool, ToolEnv};

pub(super) struct LikeTool;

impl Tool for LikeTool {
    fn name(&self) -> &'static str {
        "like"
    }

    fn description(&self) -> &'static str {
        "Like the current track, or remove the like with on=false."
    }

    fn args(&self) -> ArgsSchema {
        ToggleArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["library.like"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<ToggleArgs>(raw)?;
        let intent = if parsed.on { "like" } else { "unlike" };
        Ok(Some((run_intent(env, intent, None), args)))
    }
}

pub(super) struct ShuffleTool;

impl Tool for ShuffleTool {
    fn name(&self) -> &'static str {
        "shuffle"
    }

    fn description(&self) -> &'static str {
        "Turn shuffle on or off."
    }

    fn args(&self) -> ArgsSchema {
        ToggleArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["player.set_shuffle"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<ToggleArgs>(raw)?;
        let intent = if parsed.on {
            "shuffle_on"
        } else {
            "shuffle_off"
        };
        Ok(Some((run_intent(env, intent, None), args)))
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum RepeatArg {
    Off,
    One,
    All,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RepeatArgs {
    mode: RepeatArg,
}

impl Args for RepeatArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [("mode", ArgSpec::choices(&["off", "one", "all"]))],
            &["mode"],
        )
    }
}

pub(super) struct RepeatTool;

impl Tool for RepeatTool {
    fn name(&self) -> &'static str {
        "repeat"
    }

    fn description(&self) -> &'static str {
        "Set repeat: off, one (this track) or all (the queue)."
    }

    fn args(&self) -> ArgsSchema {
        RepeatArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["player.set_repeat"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<RepeatArgs>(raw)?;
        let intent = match parsed.mode {
            RepeatArg::Off => "repeat_off",
            RepeatArg::One => "repeat_one",
            RepeatArg::All => "repeat_all",
        };
        Ok(Some((run_intent(env, intent, None), args)))
    }
}
