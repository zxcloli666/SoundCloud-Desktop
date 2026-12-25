use std::sync::{Arc, LazyLock};

use serde::Deserialize;
use serde_json::{Value, json};
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

use super::args::{Args, EmptyArgs, parse_args};
use super::lyrics::{LyricsAlignTool, LyricsTool};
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
