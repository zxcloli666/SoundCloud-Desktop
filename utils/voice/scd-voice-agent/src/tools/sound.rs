use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Value, json};
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

use super::args::{Args, parse_args};
use super::{Attempt, Tool, ToolEnv, fail, fail_with, ok, ok_with, tool_ok};
use crate::exec::port::invoke;
use crate::ui_port::{VoiceSoundView, VoiceUiAnswer, VoiceUiAsk, VoiceUiPanel};

pub const SLEEP_MOST: u32 = sc_player::SLEEP_MOST;
pub const SLEEP_WHEN: [&str; 3] = ["minutes", "track_end", "off"];
pub const EFFECTS: [&str; 8] = [
    "off",
    "slowed_reverb",
    "sped_up",
    "eight_d",
    "bass",
    "reverb_room",
    "reverb_hall",
    "reverb_air",
];
pub const SOUND_VIEWS: [&str; 3] = ["all", "equalizer", "effects"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SleepArgs {
    when: String,
    minutes: Option<i64>,
}

impl Args for SleepArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [
                ("when", ArgSpec::choices(&SLEEP_WHEN)),
                ("minutes", ArgSpec::of(ArgType::Integer)),
            ],
            &["when"],
        )
    }
}

struct SleepTimerTool;

impl Tool for SleepTimerTool {
    fn name(&self) -> &'static str {
        "sleep_timer"
    }

    fn description(&self) -> &'static str {
        "Pause the music later with a soft fade: in some minutes, at the end of the current track, or cancel the timer. A running timer is in the context as sleep_timer."
    }

    fn args(&self) -> ArgsSchema {
        SleepArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["sleep.start", "sleep.at_track_end", "sleep.cancel"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<SleepArgs>(raw)?;
        if parsed.when == "off" {
            if invoke(env.port, "sleep.cancel", Value::Null).is_err() {
                return Ok(Some((fail("failed"), args)));
            }
            return Ok(Some((tool_ok(ok()), args)));
        }
        if env.port.view().track.is_none() {
            return Ok(Some((fail("nothing_playing"), args)));
        }
        if parsed.when == "track_end" {
            if invoke(env.port, "sleep.at_track_end", Value::Null).is_err() {
                return Ok(Some((fail("failed"), args)));
            }
            return Ok(Some((tool_ok(ok()), args)));
        }
        let Some(minutes) = parsed
            .minutes
            .filter(|m| *m >= 1 && *m <= i64::from(SLEEP_MOST))
        else {
            return Ok(Some((
                fail_with(
                    "bad_minutes",
                    json!({ "allowed": format!("1-{SLEEP_MOST}") }),
                ),
                args,
            )));
        };
        if invoke(
            env.port,
            "sleep.start",
            json!({ "minutes": minutes as u32 }),
        )
        .is_err()
        {
            return Ok(Some((fail("failed"), args)));
        }
        Ok(Some((
            tool_ok(ok_with(json!({ "minutes": minutes }))),
            args,
        )))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EffectArgs {
    name: String,
    warmth: Option<i64>,
}

impl Args for EffectArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [
                ("name", ArgSpec::choices(&EFFECTS)),
                ("warmth", ArgSpec::of(ArgType::Integer)),
            ],
            &["name"],
        )
    }
}

fn preset_of(name: &str) -> Option<&'static str> {
    match name {
        "slowed_reverb" => Some("slowed_reverb"),
        "sped_up" => Some("sped_up"),
        "eight_d" => Some("eight_d"),
        "bass" => Some("bass"),
        "off" => Some("off"),
        _ => None,
    }
}

fn reverb_space_of(name: &str) -> Option<(f64, f64, f64)> {
    match name {
        "reverb_room" => Some((0.18, 0.11, 0.45)),
        "reverb_hall" => Some((0.28, 0.43, 0.55)),
        "reverb_air" => Some((0.42, 0.86, 0.68)),
        _ => None,
    }
}

struct EffectTool;

impl Tool for EffectTool {
    fn name(&self) -> &'static str {
        "effect"
    }

    fn description(&self) -> &'static str {
        "Turn on a sound effect, pick a reverb space, or turn effects off: slowed_reverb is slower with reverb, sped_up is faster, eight_d circles the sound around the head, bass boosts the bass, reverb_room/reverb_hall/reverb_air apply a room, hall, or airy reverb. Optional warmth (0-100) sets reverb warmth. The current one is in the context as effect."
    }

    fn args(&self) -> ArgsSchema {
        EffectArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["sound.select_effect", "sound.set_fx"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<EffectArgs>(raw)?;
        let warmth = parsed
            .warmth
            .map(|value| (value.clamp(0, 100) as f64) / 100.0);
        if let Some((reverb, room, default_warmth)) = reverb_space_of(&parsed.name) {
            let patch = json!({
                "reverb": reverb,
                "room": room,
                "warmth": warmth.unwrap_or(default_warmth),
            });
            if invoke(env.port, "sound.set_fx", patch).is_err() {
                return Ok(Some((fail("failed"), args)));
            }
            return Ok(Some((tool_ok(ok()), args)));
        }
        let preset = preset_of(&parsed.name).unwrap_or("off");
        if invoke(env.port, "sound.select_effect", json!({ "preset": preset })).is_err() {
            return Ok(Some((fail("failed"), args)));
        }
        if let Some(warmth) = warmth
            && preset != "off"
            && invoke(env.port, "sound.set_fx", json!({ "warmth": warmth })).is_err()
        {
            return Ok(Some((fail("failed"), args)));
        }
        Ok(Some((tool_ok(ok()), args)))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SoundWindowArgs {
    open: bool,
    view: Option<VoiceSoundView>,
}

impl Args for SoundWindowArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [
                ("open", ArgSpec::of(ArgType::Boolean)),
                ("view", ArgSpec::choices(&SOUND_VIEWS)),
            ],
            &["open"],
        )
    }
}

struct SoundWindowTool;

impl Tool for SoundWindowTool {
    fn name(&self) -> &'static str {
        "sound_window"
    }

    fn description(&self) -> &'static str {
        "Open or close the sound settings panel, optionally switching to all, equalizer, or effects."
    }

    fn args(&self) -> ArgsSchema {
        SoundWindowArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["voice.ui_answer"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<SoundWindowArgs>(raw)?;
        match env.port.ui_ask(VoiceUiAsk::OpenPanel {
            panel: VoiceUiPanel::Sound,
            open: parsed.open,
            view: parsed.view,
        }) {
            Ok(VoiceUiAnswer::Ok) => Ok(Some((tool_ok(ok()), args))),
            Ok(VoiceUiAnswer::Fail { reason }) => Ok(Some((fail(&reason), args))),
            Ok(_) => Ok(Some((fail("no_player"), args))),
            Err(error) => Ok(Some((fail(error.reason()), args))),
        }
    }
}

pub fn tools() -> Vec<Arc<dyn Tool>> {
    vec![
        Arc::new(SleepTimerTool),
        Arc::new(EffectTool),
        Arc::new(SoundWindowTool),
    ]
}
