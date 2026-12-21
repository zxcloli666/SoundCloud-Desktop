use std::sync::{Arc, LazyLock};

use serde::Deserialize;
use serde_json::{Value, json};
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

use super::args::{Args, EmptyArgs, parse_args};
use super::pages::open_page_tool;
use super::playlist::AddToPlaylistTool;
use super::settings::{
    SETTING_KEYS, allowed_values, apply_setting, parse_setting, read_settings, settings_hint,
    shown_value,
};
use super::{Attempt, Tool, ToolEnv, fail, fail_with, ok, ok_with, tool_ok};
use crate::exec::port::invoke;

pub use super::playlist::PLACES;

pub const QUEUE_SHOWN: usize = 10;

static SET_SETTING_DESC: LazyLock<String> = LazyLock::new(|| {
    format!(
        "Change one app setting. Switches take on or off. Other values: {}.",
        settings_hint()
    )
});

static APP_ICON_IDS: LazyLock<Vec<&'static str>> =
    LazyLock::new(|| sc_app_icon::preset_ids().collect());

struct GetSettingsTool;

impl Tool for GetSettingsTool {
    fn name(&self) -> &'static str {
        "get_settings"
    }

    fn description(&self) -> &'static str {
        "Read the current values of the settings that set_setting can change."
    }

    fn args(&self) -> ArgsSchema {
        EmptyArgs::schema()
    }

    fn returns(&self) -> bool {
        true
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (_, args) = parse_args::<EmptyArgs>(raw)?;
        let settings = read_settings(env.port);
        Ok(Some((
            tool_ok(ok_with(json!({ "settings": settings }))),
            args,
        )))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SetSettingArgs {
    key: String,
    value: String,
}

impl Args for SetSettingArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [
                ("key", ArgSpec::choices(&SETTING_KEYS)),
                ("value", ArgSpec::of(ArgType::String)),
            ],
            &["key", "value"],
        )
    }
}

struct SetSettingTool;

impl Tool for SetSettingTool {
    fn name(&self) -> &'static str {
        "set_setting"
    }

    fn description(&self) -> &'static str {
        SET_SETTING_DESC.as_str()
    }

    fn args(&self) -> ArgsSchema {
        SetSettingArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &[
            "settings.patch",
            "settings.desktop_patch",
            "settings.desktop_set_perf_mode",
            "sound.set_eq_enabled",
            "sound.apply_eq_preset",
            "voice.patch",
        ]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<SetSettingArgs>(raw)?;
        let Some(value) = parse_setting(&parsed.key, &parsed.value) else {
            return Ok(Some((
                fail_with(
                    "bad_value",
                    json!({ "allowed": allowed_values(&parsed.key) }),
                ),
                args,
            )));
        };
        if apply_setting(env.port, &parsed.key, &value).is_err() {
            return Ok(Some((fail("failed"), args)));
        }
        Ok(Some((
            tool_ok(ok_with(json!({
                "key": parsed.key,
                "value": shown_value(&value),
            }))),
            args,
        )))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AppIconArgs {
    icon: String,
}

impl Args for AppIconArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object([("icon", ArgSpec::choices(&APP_ICON_IDS))], &["icon"])
    }
}

struct AppIconTool;

impl Tool for AppIconTool {
    fn name(&self) -> &'static str {
        "app_icon"
    }

    fn description(&self) -> &'static str {
        "Change the icon of the app itself, the one in the window, the tray and the Dock."
    }

    fn args(&self) -> ArgsSchema {
        AppIconArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["app_icon.set"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<AppIconArgs>(raw)?;
        if invoke(env.port, "app_icon.set", json!({ "id": parsed.icon })).is_err() {
            return Ok(Some((fail("failed"), args)));
        }
        Ok(Some((
            tool_ok(ok_with(json!({ "icon": parsed.icon }))),
            args,
        )))
    }
}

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

struct LyricsTool;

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

struct LyricsAlignTool;

impl Tool for LyricsAlignTool {
    fn name(&self) -> &'static str {
        "lyrics_align"
    }

    fn description(&self) -> &'static str {
        "Sync plain lyrics of the current track to the audio so lines follow playback."
    }

    fn args(&self) -> ArgsSchema {
        EmptyArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["lyrics.align"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (_, args) = parse_args::<EmptyArgs>(raw)?;
        let Some(urn) = env.port.view().urn().map(str::to_owned) else {
            return Ok(Some((fail("nothing_playing"), args)));
        };
        if urn.starts_with("local:tracks:") {
            return Ok(Some((fail("local_track"), args)));
        }
        if let Some(entry) = env.port.slice(&format!("lyrics:{urn}")) {
            if entry.get("status").and_then(Value::as_str) == Some("synced") {
                return Ok(Some((fail("already_synced"), args)));
            }
            if entry.get("align_requesting").and_then(Value::as_bool) == Some(true)
                || entry.get("align_status").and_then(Value::as_str) == Some("queued")
            {
                return Ok(Some((tool_ok(ok_with(json!({ "queued": true }))), args)));
            }
            if entry.get("align_status").and_then(Value::as_str) == Some("unavailable")
                || entry.get("status").and_then(Value::as_str) == Some("none")
            {
                return Ok(Some((fail("unavailable"), args)));
            }
        }
        if invoke(env.port, "lyrics.align", json!({ "urn": urn })).is_err() {
            return Ok(Some((fail("failed"), args)));
        }
        Ok(Some((tool_ok(ok()), args)))
    }
}

struct QueueListTool;

impl Tool for QueueListTool {
    fn name(&self) -> &'static str {
        "queue_list"
    }

    fn description(&self) -> &'static str {
        "Read what plays next: up to 10 upcoming tracks with title and artist."
    }

    fn args(&self) -> ArgsSchema {
        EmptyArgs::schema()
    }

    fn returns(&self) -> bool {
        true
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (_, args) = parse_args::<EmptyArgs>(raw)?;
        let next: Vec<Value> = env
            .port
            .up_next(QUEUE_SHOWN)
            .into_iter()
            .map(|track| json!({ "title": track.title, "artist": track.artist }))
            .collect();
        Ok(Some((tool_ok(ok_with(json!({ "next": next }))), args)))
    }
}

struct QueueClearTool;

impl Tool for QueueClearTool {
    fn name(&self) -> &'static str {
        "queue_clear"
    }

    fn description(&self) -> &'static str {
        "Remove every upcoming track from the queue. The current track keeps playing."
    }

    fn args(&self) -> ArgsSchema {
        EmptyArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["player.queue_clear"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (_, args) = parse_args::<EmptyArgs>(raw)?;
        if invoke(env.port, "player.queue_clear", Value::Null).is_err() {
            return Ok(Some((fail("failed"), args)));
        }
        Ok(Some((tool_ok(ok()), args)))
    }
}

pub fn tools() -> Vec<Arc<dyn Tool>> {
    vec![
        open_page_tool(),
        Arc::new(GetSettingsTool),
        Arc::new(SetSettingTool),
        Arc::new(AppIconTool),
        Arc::new(LyricsTool),
        Arc::new(LyricsAlignTool),
        Arc::new(QueueListTool),
        Arc::new(QueueClearTool),
        Arc::new(AddToPlaylistTool),
    ]
}
