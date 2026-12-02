use std::sync::Arc;

use serde::Deserialize;
use serde_json::Value;
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

use super::args::{Args, EmptyArgs, parse_args};
use super::{Attempt, Tool, ToolEnv, ok, tool_ok};

struct AskUserTool;

impl Tool for AskUserTool {
    fn name(&self) -> &'static str {
        "ask_user"
    }

    fn description(&self) -> &'static str {
        "Wait for the spoken answer to the question in your reply: the microphone opens right after you finish, no wake word needed. Use it whenever your reply asks the user something."
    }

    fn args(&self) -> ArgsSchema {
        EmptyArgs::schema()
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (_, args) = parse_args::<EmptyArgs>(raw)?;
        env.ask = true;
        Ok(Some((tool_ok(ok()), args)))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TalkModeArgs {
    on: bool,
}

impl Args for TalkModeArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object([("on", ArgSpec::of(ArgType::Boolean))], &["on"])
    }
}

struct TalkModeTool;

impl Tool for TalkModeTool {
    fn name(&self) -> &'static str {
        "talk_mode"
    }

    fn description(&self) -> &'static str {
        "Start or end a conversation. While on, you keep listening after every reply, so the user just talks without the wake word or a button; a long silence ends it. Turn it on when the user wants to chat or keeps talking to you, off when they say goodbye or ask you to stop listening. talk_mode is in the context while on."
    }

    fn args(&self) -> ArgsSchema {
        TalkModeArgs::schema()
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<TalkModeArgs>(raw)?;
        env.talk = Some(parsed.on);
        Ok(Some((tool_ok(ok()), args)))
    }
}

pub fn tools() -> Vec<Arc<dyn Tool>> {
    vec![Arc::new(AskUserTool), Arc::new(TalkModeTool)]
}
