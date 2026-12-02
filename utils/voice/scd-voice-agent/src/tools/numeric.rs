use sc_player::{RATE_DEFAULT, clamp_rate};
use serde::Deserialize;
use serde_json::{Value, json};
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

use super::args::{Args, parse_args};
use super::intent::run_intent;
use super::{Attempt, Tool, ToolEnv, fail, ok_with, tool_ok};
use crate::exec::port::invoke;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum SeekMode {
    Forward,
    Backward,
    To,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SeekArgs {
    mode: SeekMode,
    seconds: f64,
}

impl Args for SeekArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [
                ("mode", ArgSpec::choices(&["forward", "backward", "to"])),
                ("seconds", ArgSpec::of(ArgType::Number)),
            ],
            &["mode", "seconds"],
        )
    }
}

pub(super) struct SeekTool;

impl Tool for SeekTool {
    fn name(&self) -> &'static str {
        "seek"
    }

    fn description(&self) -> &'static str {
        "Move within the current track: forward or backward by seconds, or to a position."
    }

    fn args(&self) -> ArgsSchema {
        SeekArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["player.seek"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<SeekArgs>(raw)?;
        let intent = match parsed.mode {
            SeekMode::Forward => "seek_forward",
            SeekMode::Backward => "seek_backward",
            SeekMode::To => "seek_to",
        };
        let seconds = parsed.seconds.round().max(0.0) as u32;
        Ok(Some((run_intent(env, intent, Some(seconds)), args)))
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum VolumeMode {
    Set,
    Up,
    Down,
    Mute,
    Unmute,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct VolumeArgs {
    mode: VolumeMode,
    value: Option<f64>,
}

impl Args for VolumeArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [
                (
                    "mode",
                    ArgSpec::choices(&["set", "up", "down", "mute", "unmute"]),
                ),
                ("value", ArgSpec::of(ArgType::Number)),
            ],
            &["mode"],
        )
    }
}

pub(super) struct VolumeTool;

impl Tool for VolumeTool {
    fn name(&self) -> &'static str {
        "volume"
    }

    fn description(&self) -> &'static str {
        "Change the volume. set needs value 0-200 (100 is normal); up and down take an optional step."
    }

    fn args(&self) -> ArgsSchema {
        VolumeArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["player.set_volume", "player.toggle_mute"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<VolumeArgs>(raw)?;
        let value = parsed.value.map(|v| v.round().abs() as u32);
        if matches!(parsed.mode, VolumeMode::Set) && value.is_none() {
            return Ok(Some((fail("bad_args:value"), args)));
        }
        let intent = match parsed.mode {
            VolumeMode::Set => "volume_set",
            VolumeMode::Up => "volume_up",
            VolumeMode::Down => "volume_down",
            VolumeMode::Mute => "mute",
            VolumeMode::Unmute => "unmute",
        };
        Ok(Some((run_intent(env, intent, value), args)))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SpeedArgs {
    rate: f64,
}

impl Args for SpeedArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object([("rate", ArgSpec::of(ArgType::Number))], &["rate"])
    }
}

pub(super) struct SpeedTool;

impl Tool for SpeedTool {
    fn name(&self) -> &'static str {
        "speed"
    }

    fn description(&self) -> &'static str {
        "Set the playback speed of the music, 0.5 to 2 (1 is normal)."
    }

    fn args(&self) -> ArgsSchema {
        SpeedArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["player.set_rate", "player.reset_rate"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<SpeedArgs>(raw)?;
        let clamped = clamp_rate(parsed.rate);
        let sent = if (clamped - RATE_DEFAULT).abs() < f64::EPSILON {
            invoke(env.port, "player.reset_rate", Value::Null)
        } else {
            invoke(env.port, "player.set_rate", json!({ "rate": clamped }))
        };
        if sent.is_err() {
            return Ok(Some((fail("failed"), args)));
        }
        Ok(Some((tool_ok(ok_with(json!({ "rate": clamped }))), args)))
    }
}
