use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Value, json};
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

use super::args::{Args, parse_args};
use super::{Attempt, Tool, ToolEnv, ToolRun, fail, ok, ok_with, tool_ok};
use crate::exec::undo::{Scope, Step};
use crate::history::VoiceIntent;
use crate::screen::VoiceItemKind;
use crate::ui_port::{VoiceUiAnswer, VoiceUiAsk};

pub const ITEM_KINDS: [&str; 5] = ["track", "artist", "album", "playlist", "user"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlayScreenArgs {
    n: i64,
}

impl Args for PlayScreenArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object([("n", ArgSpec::of(ArgType::Integer))], &["n"])
    }
}

struct PlayScreenTool;

impl Tool for PlayScreenTool {
    fn name(&self) -> &'static str {
        "play_screen"
    }

    fn description(&self) -> &'static str {
        "Play a track visible on the screen by its 1-based row number n from screen."
    }

    fn args(&self) -> ArgsSchema {
        PlayScreenArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["voice.ui_answer"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<PlayScreenArgs>(raw)?;
        if parsed.n < 1 || parsed.n > i64::from(u32::MAX) {
            return Ok(Some((fail("not_on_screen"), args)));
        }
        let before = env.port.view();
        let saved = env.port.saved();
        match env
            .port
            .ui_ask(VoiceUiAsk::PlayScreen { n: parsed.n as u32 })
        {
            Ok(VoiceUiAnswer::PlayScreen {
                started,
                title,
                urn,
            }) => {
                if !started {
                    return Ok(Some((fail("not_on_screen"), args)));
                }
                let after = env.port.view();
                env.stack.push(
                    &env.cmd.id,
                    Step {
                        scope: &[Scope::Track],
                        before,
                        after,
                        saved,
                    },
                    env.now,
                );
                env.undo = true;
                let text = (!title.trim().is_empty()).then_some(title.clone());
                Ok(Some((
                    ToolRun {
                        result: ok_with(json!({ "started": title, "urn": urn })),
                        intent: Some(VoiceIntent::Play),
                        kind: None,
                        text,
                    },
                    args,
                )))
            }
            Ok(VoiceUiAnswer::Fail { reason }) => Ok(Some((fail(&reason), args))),
            Ok(_) => Ok(Some((fail("not_on_screen"), args))),
            Err(error) => Ok(Some((fail(error.reason()), args))),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OpenItemArgs {
    kind: VoiceItemKind,
    id: String,
}

impl Args for OpenItemArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [
                ("kind", ArgSpec::choices(&ITEM_KINDS)),
                ("id", ArgSpec::of(ArgType::String)),
            ],
            &["kind", "id"],
        )
    }
}

struct OpenItemTool;

impl Tool for OpenItemTool {
    fn name(&self) -> &'static str {
        "open_item"
    }

    fn description(&self) -> &'static str {
        "Open the page of a track, artist, album, playlist, or user by id."
    }

    fn args(&self) -> ArgsSchema {
        OpenItemArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["voice.ui_answer"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<OpenItemArgs>(raw)?;
        let id = parsed.id.trim().to_owned();
        if id.is_empty() {
            return Ok(Some((fail("no_page"), args)));
        }
        match env.port.ui_ask(VoiceUiAsk::OpenItem {
            item: parsed.kind,
            id,
        }) {
            Ok(VoiceUiAnswer::Ok) => Ok(Some((tool_ok(ok()), args))),
            Ok(VoiceUiAnswer::Fail { reason }) => Ok(Some((fail(&reason), args))),
            Ok(_) => Ok(Some((fail("no_page"), args))),
            Err(error) => Ok(Some((fail(error.reason()), args))),
        }
    }
}

pub fn action_tools() -> Vec<Arc<dyn Tool>> {
    vec![Arc::new(PlayScreenTool), Arc::new(OpenItemTool)]
}
