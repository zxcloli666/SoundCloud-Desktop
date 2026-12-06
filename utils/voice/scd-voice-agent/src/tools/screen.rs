use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Value, json};
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

use super::args::{Args, EmptyArgs, parse_args};
use super::screen_actions::action_tools;
use super::{Attempt, Tool, ToolEnv, fail, ok, ok_with, tool_ok};
use crate::screen::{SCREEN_BYTES, VoiceScroll, clamp_screen};
use crate::ui_port::{VoiceUiAnswer, VoiceUiAsk};

pub use super::screen_actions::ITEM_KINDS;

pub const SCROLLS: [&str; 4] = ["down", "up", "top", "bottom"];

struct ScreenTool;

impl Tool for ScreenTool {
    fn name(&self) -> &'static str {
        "screen"
    }

    fn description(&self) -> &'static str {
        "Read what is visible on the screen right now: page name, title, open dialog, up to 20 tracks with numbers 1..N, and up to 40 interactive controls with refs (c1, c2, ...). Always call this before press, type_text, or play_screen."
    }

    fn args(&self) -> ArgsSchema {
        EmptyArgs::schema()
    }

    fn returns(&self) -> bool {
        true
    }

    fn targets(&self) -> &'static [&'static str] {
        &["voice.ui_answer"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (_, args) = parse_args::<EmptyArgs>(raw)?;
        match env.port.ui_ask(VoiceUiAsk::Screen) {
            Ok(VoiceUiAnswer::Screen { screen }) => {
                let page = env.port.view().page;
                let capped = clamp_screen(screen.with_page(page), SCREEN_BYTES);
                Ok(Some((tool_ok(ok_with(json!({ "screen": capped }))), args)))
            }
            Ok(VoiceUiAnswer::Fail { reason }) => Ok(Some((fail(&reason), args))),
            Ok(_) => Ok(Some((fail("no_page"), args))),
            Err(error) => Ok(Some((fail(error.reason()), args))),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PressArgs {
    #[serde(rename = "ref")]
    target: String,
}

impl Args for PressArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object([("ref", ArgSpec::of(ArgType::String))], &["ref"])
    }
}

struct PressTool;

impl Tool for PressTool {
    fn name(&self) -> &'static str {
        "press"
    }

    fn description(&self) -> &'static str {
        "Click a visible button, link, tab, switch, checkbox, or menu item by its ref from screen."
    }

    fn args(&self) -> ArgsSchema {
        PressArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["voice.ui_answer"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<PressArgs>(raw)?;
        match env.port.ui_ask(VoiceUiAsk::Press {
            target: parsed.target,
        }) {
            Ok(VoiceUiAnswer::Ok) => Ok(Some((tool_ok(ok()), args))),
            Ok(VoiceUiAnswer::Fail { reason }) => Ok(Some((fail(&reason), args))),
            Ok(_) => Ok(Some((fail("unknown_ref"), args))),
            Err(error) => Ok(Some((fail(error.reason()), args))),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TypeArgs {
    #[serde(rename = "ref")]
    target: String,
    text: String,
    #[serde(default)]
    submit: bool,
}

impl Args for TypeArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [
                ("ref", ArgSpec::of(ArgType::String)),
                ("text", ArgSpec::of(ArgType::String)),
                ("submit", ArgSpec::of(ArgType::Boolean)),
            ],
            &["ref", "text"],
        )
    }
}

struct TypeTextTool;

impl Tool for TypeTextTool {
    fn name(&self) -> &'static str {
        "type_text"
    }

    fn description(&self) -> &'static str {
        "Type text into a visible input field by its ref from screen, optionally submitting it."
    }

    fn args(&self) -> ArgsSchema {
        TypeArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["voice.ui_answer"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<TypeArgs>(raw)?;
        match env.port.ui_ask(VoiceUiAsk::Type {
            target: parsed.target,
            text: parsed.text,
            submit: parsed.submit,
        }) {
            Ok(VoiceUiAnswer::Ok) => Ok(Some((tool_ok(ok()), args))),
            Ok(VoiceUiAnswer::Fail { reason }) => Ok(Some((fail(&reason), args))),
            Ok(_) => Ok(Some((fail("not_a_field"), args))),
            Err(error) => Ok(Some((fail(error.reason()), args))),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ScrollArgs {
    to: VoiceScroll,
}

impl Args for ScrollArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object([("to", ArgSpec::choices(&SCROLLS))], &["to"])
    }
}

struct ScrollTool;

impl Tool for ScrollTool {
    fn name(&self) -> &'static str {
        "scroll"
    }

    fn description(&self) -> &'static str {
        "Scroll the current page down, up, to top, or to bottom and read the updated screen."
    }

    fn args(&self) -> ArgsSchema {
        ScrollArgs::schema()
    }

    fn returns(&self) -> bool {
        true
    }

    fn targets(&self) -> &'static [&'static str] {
        &["voice.ui_answer"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<ScrollArgs>(raw)?;
        match env.port.ui_ask(VoiceUiAsk::Scroll { to: parsed.to }) {
            Ok(VoiceUiAnswer::Screen { screen }) => {
                let page = env.port.view().page;
                let capped = clamp_screen(screen.with_page(page), SCREEN_BYTES);
                Ok(Some((tool_ok(ok_with(json!({ "screen": capped }))), args)))
            }
            Ok(VoiceUiAnswer::Fail { reason }) => Ok(Some((fail(&reason), args))),
            Ok(_) => Ok(Some((fail("no_page"), args))),
            Err(error) => Ok(Some((fail(error.reason()), args))),
        }
    }
}

pub fn tools() -> Vec<Arc<dyn Tool>> {
    let mut out: Vec<Arc<dyn Tool>> = vec![
        Arc::new(ScreenTool),
        Arc::new(PressTool),
        Arc::new(TypeTextTool),
        Arc::new(ScrollTool),
    ];
    out.extend(action_tools());
    out
}
