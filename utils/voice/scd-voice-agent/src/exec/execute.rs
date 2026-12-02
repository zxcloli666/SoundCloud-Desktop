use serde_json::Value;
use voice_engine::{CommandEvent, DecisionEvent, EntityEvent, Outcome};

use super::perform::Run;
use super::port::Port;
use super::undo::{Stack, Step, keeps_queue, revert, scope_of};
use crate::history::VoiceIntent;
use crate::texts::{Reply, ReplyKey, Vars, entity_title, reply};
use crate::types::{VoiceAddress, VoiceLanguage};

pub const TARGETS: [&str; 11] = [
    "library.play",
    "library.like",
    "player.pause",
    "player.resume",
    "player.next",
    "player.prev",
    "player.seek",
    "player.set_volume",
    "player.set_shuffle",
    "player.set_repeat",
    "library.queue",
];

pub const SEEK_SECONDS: u32 = 10;
pub const VOLUME_STEP: u32 = 10;
pub const UNMUTE_FALLBACK: u32 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepKind {
    Done,
    Ask,
    NotFound,
    Failed,
    Ignored,
}

pub struct StepResult {
    pub kind: StepKind,
    pub outcome: Outcome,
    pub intent: VoiceIntent,
    pub entity: Option<EntityEvent>,
    pub refusal: Option<String>,
}

pub struct Context<'a> {
    pub language: VoiceLanguage,
    pub address: Option<VoiceAddress>,
    pub now: i64,
    pub stack: &'a mut Stack,
}

pub fn intent_of(name: &str) -> VoiceIntent {
    serde_json::from_value(Value::String(name.to_owned())).unwrap_or(VoiceIntent::None)
}

fn needs_track(intent: VoiceIntent) -> bool {
    use VoiceIntent::*;
    matches!(
        intent,
        Pause
            | Resume
            | Stop
            | Next
            | Previous
            | SeekForward
            | SeekBackward
            | SeekTo
            | Like
            | Unlike
            | PlaySimilar
    )
}

fn result(
    kind: StepKind,
    said: Reply,
    cmd: &CommandEvent,
    entity: Option<EntityEvent>,
    undo: bool,
) -> StepResult {
    StepResult {
        kind,
        outcome: Outcome {
            ok: kind == StepKind::Done,
            speech: said.speech,
            display: said.display,
            undo,
            ..Outcome::default()
        },
        intent: intent_of(cmd.intent),
        entity,
        refusal: None,
    }
}

fn asked(
    cmd: &CommandEvent,
    ctx: &Context,
    first: &EntityEvent,
    second: Option<&EntityEvent>,
) -> StepResult {
    let title = |entity: &EntityEvent| entity_title(entity.kind, &entity.name, &entity.artist);
    let (key, vars) = match second {
        Some(second) => (
            ReplyKey::Ask,
            Vars {
                first: title(first),
                second: title(second),
                ..Vars::default()
            },
        ),
        None => (
            ReplyKey::AskOne,
            Vars {
                first: title(first),
                ..Vars::default()
            },
        ),
    };
    result(
        StepKind::Ask,
        reply(ctx.language, key, &vars),
        cmd,
        None,
        false,
    )
}

fn undone(cmd: &CommandEvent, port: &dyn Port, ctx: &mut Context) -> StepResult {
    let say = |key| reply(ctx.language, key, &Vars::default());
    let top = ctx
        .stack
        .top_valid(ctx.now, &port.view())
        .map(|entry| entry.id.clone());
    let Some(entry) = top.and_then(|id| ctx.stack.take(&id)) else {
        return result(
            StepKind::Failed,
            say(ReplyKey::NothingToUndo),
            cmd,
            None,
            false,
        );
    };
    revert(entry, port);
    result(StepKind::Done, say(ReplyKey::Undo), cmd, None, false)
}

pub fn execute(cmd: &CommandEvent, port: &dyn Port, ctx: &mut Context) -> StepResult {
    let intent = intent_of(cmd.intent);
    let say = |key| reply(ctx.language, key, &Vars::default());
    if let Some(DecisionEvent::Ask { first, second }) = &cmd.decision {
        let second = second.as_ref().map(|scored| &scored.entity);
        return asked(cmd, ctx, &first.entity, second);
    }
    match intent {
        VoiceIntent::Help => {
            let said = reply(ctx.language, ReplyKey::Help, &Vars::you(ctx.address));
            return result(StepKind::Done, said, cmd, None, false);
        }
        VoiceIntent::None => {
            return result(
                StepKind::Ignored,
                Reply::of("", cmd.heard.clone()),
                cmd,
                None,
                false,
            );
        }
        VoiceIntent::Undo => return undone(cmd, port, ctx),
        _ => {}
    }
    let before = port.view();
    if intent == VoiceIntent::NowPlaying {
        let Some(track) = &before.track else {
            return result(
                StepKind::Failed,
                say(ReplyKey::NothingPlaying),
                cmd,
                None,
                false,
            );
        };
        let vars = Vars {
            name: track.title.clone(),
            artist: track.artist.clone(),
            ..Vars::default()
        };
        let said = reply(ctx.language, ReplyKey::NowPlaying, &vars);
        return result(StepKind::Done, said, cmd, None, false);
    }
    let entity = match &cmd.decision {
        Some(DecisionEvent::Act { pick }) => Some(&pick.entity),
        _ => None,
    };
    if matches!(intent, VoiceIntent::Play | VoiceIntent::QueueAdd) && entity.is_none() {
        let vars = Vars {
            heard: cmd.heard.clone(),
            ..Vars::default()
        };
        let said = reply(ctx.language, ReplyKey::NotFound, &vars);
        return result(StepKind::NotFound, said, cmd, None, false);
    }
    if needs_track(intent) && before.track.is_none() {
        return result(
            StepKind::Failed,
            say(ReplyKey::NothingPlaying),
            cmd,
            None,
            false,
        );
    }
    let scope = scope_of(intent);
    let saved = if keeps_queue(scope) {
        port.saved()
    } else {
        None
    };
    let run = Run {
        cmd,
        entity,
        port,
        before: &before,
        language: ctx.language,
    };
    let Some(done) = run.perform() else {
        let said = say(ReplyKey::Failed);
        return result(StepKind::Failed, said, cmd, entity.cloned(), false);
    };
    if scope.is_empty() {
        return result(StepKind::Done, done, cmd, entity.cloned(), false);
    }
    let after = port.view();
    let id = cmd.group.as_deref().unwrap_or(&cmd.id);
    let step = Step {
        scope,
        before,
        after,
        saved,
    };
    ctx.stack.push(id, step, ctx.now);
    result(StepKind::Done, done, cmd, entity.cloned(), true)
}
