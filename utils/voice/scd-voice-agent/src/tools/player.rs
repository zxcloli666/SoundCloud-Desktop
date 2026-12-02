use std::sync::Arc;

use serde_json::{Value, json};
use voice_chat::ArgsSchema;

use super::args::{Args, EmptyArgs, parse_args};
use super::intent::PlainIntent;
use super::numeric::{SeekTool, SpeedTool, VolumeTool};
use super::switches::{LikeTool, RepeatTool, ShuffleTool};
use super::{Attempt, Tool, ToolEnv, ToolRun, ok};
use crate::exec::undo::revert;
use crate::history::VoiceIntent;

struct UndoTool;

impl Tool for UndoTool {
    fn name(&self) -> &'static str {
        "undo"
    }

    fn description(&self) -> &'static str {
        "Undo the last thing done by voice: playback, volume, like, shuffle, repeat, queue."
    }

    fn args(&self) -> ArgsSchema {
        EmptyArgs::schema()
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (_, args) = parse_args::<EmptyArgs>(raw)?;
        let top = env
            .stack
            .top_valid(env.now, &env.port.view())
            .map(|entry| entry.id.clone());
        let Some(entry) = top.and_then(|id| env.stack.take(&id)) else {
            return Ok(Some((
                ToolRun {
                    result: json!({ "ok": false, "reason": "nothing_to_undo" }),
                    intent: Some(VoiceIntent::Undo),
                    kind: None,
                    text: None,
                },
                args,
            )));
        };
        revert(entry, env.port);
        Ok(Some((
            ToolRun {
                result: ok(),
                intent: Some(VoiceIntent::Undo),
                kind: None,
                text: None,
            },
            args,
        )))
    }
}

pub fn tools() -> Vec<Arc<dyn Tool>> {
    vec![
        Arc::new(PlainIntent {
            name: "pause",
            description: "Pause playback.",
            intent: "pause",
            targets: &["player.pause"],
        }),
        Arc::new(PlainIntent {
            name: "resume",
            description: "Continue playback.",
            intent: "resume",
            targets: &["player.resume"],
        }),
        Arc::new(PlainIntent {
            name: "next",
            description: "Skip to the next track.",
            intent: "next",
            targets: &["player.next"],
        }),
        Arc::new(PlainIntent {
            name: "previous",
            description: "Go back to the previous track.",
            intent: "previous",
            targets: &["player.prev"],
        }),
        Arc::new(SeekTool),
        Arc::new(VolumeTool),
        Arc::new(LikeTool),
        Arc::new(ShuffleTool),
        Arc::new(RepeatTool),
        Arc::new(SpeedTool),
        Arc::new(PlainIntent {
            name: "play_likes",
            description: "Play the tracks the user liked.",
            intent: "play_likes",
            targets: &["library.play"],
        }),
        Arc::new(PlainIntent {
            name: "play_wave",
            description: "Play the personal endless wave of recommendations.",
            intent: "play_wave",
            targets: &["library.play"],
        }),
        Arc::new(PlainIntent {
            name: "play_similar",
            description: "Play tracks similar to the current one.",
            intent: "play_similar",
            targets: &["library.play"],
        }),
        Arc::new(UndoTool),
    ]
}
