use std::sync::Arc;

use serde::Deserialize;
use serde_json::Value;
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

use super::args::{Args, parse_args};
use super::{Attempt, Tool, ToolEnv, fail, ok, tool_ok};
use crate::notes::{Forgot, Kept};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NoteArgs {
    note: String,
}

impl Args for NoteArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object([("note", ArgSpec::of(ArgType::String))], &["note"])
    }
}

struct RememberTool;

impl Tool for RememberTool {
    fn name(&self) -> &'static str {
        "remember"
    }

    fn description(&self) -> &'static str {
        "Keep a short fact the user asked to remember, in one sentence. It comes back in notes. Fails with full when there is no room: one has to be forgotten first."
    }

    fn args(&self) -> ArgsSchema {
        NoteArgs::schema()
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<NoteArgs>(raw)?;
        let state = env.notes.remember(&parsed.note);
        let run = if state == Kept::Ok {
            tool_ok(ok())
        } else {
            fail(state.reason())
        };
        Ok(Some((run, args)))
    }
}

struct ForgetTool;

impl Tool for ForgetTool {
    fn name(&self) -> &'static str {
        "forget"
    }

    fn description(&self) -> &'static str {
        "Drop one remembered fact. Pass the note text as it appears in notes; a part of it works only when it fits a single note."
    }

    fn args(&self) -> ArgsSchema {
        NoteArgs::schema()
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<NoteArgs>(raw)?;
        let state = env.notes.forget(&parsed.note);
        let run = if state == Forgot::Ok {
            tool_ok(ok())
        } else {
            fail(state.reason())
        };
        Ok(Some((run, args)))
    }
}

pub fn tools() -> Vec<Arc<dyn Tool>> {
    vec![Arc::new(RememberTool), Arc::new(ForgetTool)]
}
