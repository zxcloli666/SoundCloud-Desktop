use serde::Deserialize;
use serde_json::{Value, json};
use voice_chat::{ArgSpec, ArgType, ArgsSchema};
use voice_engine::{CommandEvent, DecisionEvent, EntityEvent, ScoredEvent};

use super::args::{Args, EmptyArgs, parse_args};
use super::{Attempt, Tool, ToolEnv, ToolRun, ok};
use crate::exec::execute::{Context, StepKind, execute, intent_of, needs_track};
use crate::history::VoiceEntityKind;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToggleArgs {
    pub on: bool,
}

impl Args for ToggleArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object([("on", ArgSpec::of(ArgType::Boolean))], &["on"])
    }
}

fn entity_kind(kind: &str) -> Option<VoiceEntityKind> {
    match kind {
        "track" => Some(VoiceEntityKind::Track),
        "artist" => Some(VoiceEntityKind::Artist),
        "album" => Some(VoiceEntityKind::Album),
        "playlist" => Some(VoiceEntityKind::Playlist),
        _ => None,
    }
}

pub fn run_intent(env: &mut ToolEnv<'_>, intent: &'static str, number: Option<u32>) -> ToolRun {
    run_intent_entity(env, intent, number, None)
}

pub fn run_intent_entity(
    env: &mut ToolEnv<'_>,
    intent: &'static str,
    number: Option<u32>,
    entity: Option<EntityEvent>,
) -> ToolRun {
    let parsed = intent_of(intent);
    let idle = needs_track(parsed) && env.port.view().track.is_none();
    let kind = entity.as_ref().and_then(|e| entity_kind(e.kind));
    let decision = entity.map(|entity| DecisionEvent::Act {
        pick: ScoredEvent {
            entity,
            score: 1.0,
            said: None,
        },
    });
    let step = CommandEvent {
        group: Some(env.cmd.group.clone().unwrap_or_else(|| env.cmd.id.clone())),
        intent,
        number,
        decision,
        ..env.cmd.clone()
    };
    let mut ctx = Context {
        language: env.language,
        address: None,
        now: env.now,
        stack: env.stack,
        chat: None,
        refused: None,
    };
    let res = execute(&step, env.port, &mut ctx);
    env.undo = env.undo || res.outcome.undo;
    let text = Some(res.outcome.display);
    if res.kind == StepKind::Done {
        ToolRun {
            result: ok(),
            intent: Some(parsed),
            kind,
            text,
        }
    } else {
        ToolRun {
            result: json!({
                "ok": false,
                "reason": if idle { "nothing_playing" } else { "failed" }
            }),
            intent: Some(parsed),
            kind,
            text,
        }
    }
}

pub struct PlainIntent {
    pub name: &'static str,
    pub description: &'static str,
    pub intent: &'static str,
    pub targets: &'static [&'static str],
}

impl Tool for PlainIntent {
    fn name(&self) -> &'static str {
        self.name
    }

    fn description(&self) -> &'static str {
        self.description
    }

    fn args(&self) -> ArgsSchema {
        EmptyArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        self.targets
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (_, args) = parse_args::<EmptyArgs>(raw)?;
        Ok(Some((run_intent(env, self.intent, None), args)))
    }
}
