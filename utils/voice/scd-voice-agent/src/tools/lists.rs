use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Map, Value, json};
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

use super::args::{Args, parse_args};
use super::list_read::{history_entry, load_list_items, read_all};
use super::{Attempt, Tool, ToolEnv, ToolRun, fail, ok_with, tool_ok};
use crate::exec::port::{Listed, Port, invoke};
use crate::exec::undo::{Scope, Step};
use crate::history::VoiceIntent;

pub const TRACK_LISTS: [&str; 4] = ["queue", "likes", "superlikes", "history"];
pub const SHOWN: usize = 10;
pub const MOST: usize = 30;
pub const SCANNED_QUEUE: usize = 500;
pub const SCANNED_LIKES: usize = 3000;
pub const SCANNED_SUPERLIKES: usize = 3000;
pub const SCANNED_HISTORY: usize = 200;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ListTracksArgs {
    list: String,
    from: Option<f64>,
    count: Option<f64>,
    artist: Option<String>,
}

impl Args for ListTracksArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [
                ("list", ArgSpec::choices(&TRACK_LISTS)),
                ("from", ArgSpec::of(ArgType::Number)),
                ("count", ArgSpec::of(ArgType::Number)),
                ("artist", ArgSpec::of(ArgType::String)),
            ],
            &["list"],
        )
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlayListArgs {
    list: String,
    n: f64,
}

impl Args for PlayListArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [
                ("list", ArgSpec::choices(&TRACK_LISTS)),
                ("n", ArgSpec::of(ArgType::Number)),
            ],
            &["list", "n"],
        )
    }
}

fn scanned(list: &str) -> usize {
    match list {
        "queue" => SCANNED_QUEUE,
        "likes" => SCANNED_LIKES,
        "superlikes" => SCANNED_SUPERLIKES,
        "history" => SCANNED_HISTORY,
        _ => SHOWN,
    }
}

fn plain(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .collect()
}

fn list_tracks(
    port: &dyn Port,
    list: &str,
    from: usize,
    count: usize,
    artist: Option<&str>,
) -> Vec<Listed> {
    let filter = artist.map(plain).filter(|wanted| !wanted.is_empty());
    let start = from.saturating_sub(1);
    if let Some(wanted) = filter {
        let all = read_all(port, list, scanned(list));
        return all
            .into_iter()
            .filter(|row| {
                plain(&row.artist).contains(&wanted) || plain(&row.title).contains(&wanted)
            })
            .skip(start)
            .take(count)
            .collect();
    }
    let want = start.saturating_add(count);
    read_all(port, list, want)
        .into_iter()
        .skip(start)
        .take(count)
        .collect()
}

struct ListTracksTool;

impl Tool for ListTracksTool {
    fn name(&self) -> &'static str {
        "list_tracks"
    }

    fn description(&self) -> &'static str {
        "Read a list of the user with numbers: queue (1 is the next track), likes, superlikes or history (1 is the last played). Returns n, title, artist and id. from and count page through it. artist keeps only the tracks of that artist with their numbers in the whole list: use it when search missed a title the user named for a known artist, then pick the title that sounds like what was heard."
    }

    fn args(&self) -> ArgsSchema {
        ListTracksArgs::schema()
    }

    fn returns(&self) -> bool {
        true
    }

    fn targets(&self) -> &'static [&'static str] {
        &["library.open", "library.more", "library.close"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<ListTracksArgs>(raw)?;
        let from = parsed.from.map(|v| v.round() as i64).unwrap_or(1).max(1) as usize;
        let count = parsed
            .count
            .map(|v| v.round() as i64)
            .unwrap_or(SHOWN as i64)
            .clamp(1, MOST as i64) as usize;
        let tracks = list_tracks(
            env.port,
            &parsed.list,
            from,
            count,
            parsed.artist.as_deref(),
        );
        let mut body = Map::new();
        body.insert("list".into(), json!(parsed.list));
        body.insert("from".into(), json!(from));
        if let Some(artist) = parsed.artist {
            body.insert("artist".into(), json!(artist));
        }
        body.insert("tracks".into(), json!(tracks));
        Ok(Some((tool_ok(ok_with(Value::Object(body))), args)))
    }
}

fn play_list_item(port: &dyn Port, list: &str, at: usize) -> bool {
    if at < 1 {
        return false;
    }
    match list {
        "queue" => {
            let Some(queue) = port.slice("player.queue") else {
                return false;
            };
            let len = queue
                .get("tracks")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            let start = queue
                .get("index")
                .and_then(Value::as_u64)
                .map_or(0, |index| index as usize + 1);
            let index = start + at - 1;
            if index >= len {
                return false;
            }
            invoke(port, "player.play_index", json!({ "index": index })).is_ok()
        }
        "likes" | "superlikes" => {
            let tracks = read_all(port, list, at);
            let Some(track) = tracks.get(at - 1) else {
                return false;
            };
            matches!(
                invoke(
                    port,
                    "library.play",
                    json!({ "key": { "list": list }, "start": track.id }),
                ),
                Ok(Value::Bool(true))
            )
        }
        "history" => {
            let key = json!({ "list": "history" });
            let items = load_list_items(port, key.clone(), at).unwrap_or_default();
            let mut rows = Vec::new();
            for id in items {
                if let Some((row_id, row)) = history_entry(port, &id, rows.len() + 1) {
                    rows.push((row_id, row));
                    if rows.len() >= at {
                        break;
                    }
                }
            }
            let played = rows.get(at - 1).is_some_and(|(row_id, _)| {
                matches!(
                    invoke(
                        port,
                        "library.play",
                        json!({ "key": { "list": "history" }, "start": row_id }),
                    ),
                    Ok(Value::Bool(true))
                )
            });
            let _ = invoke(port, "library.close", json!({ "key": key }));
            played
        }
        _ => false,
    }
}

struct PlayListTool;

impl Tool for PlayListTool {
    fn name(&self) -> &'static str {
        "play_list"
    }

    fn description(&self) -> &'static str {
        "Play the track with number n of a list and go on with the list after it: queue jumps to that upcoming track, likes and superlikes play on from it, history plays that track. A number said with a list (\"the ninth in superlikes\") is n, no need to list it first."
    }

    fn args(&self) -> ArgsSchema {
        PlayListArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &[
            "player.play_index",
            "library.play",
            "library.open",
            "library.more",
            "library.close",
        ]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<PlayListArgs>(raw)?;
        let at = parsed.n.round() as i64;
        if at < 1 {
            return Ok(Some((fail("not_found"), args)));
        }
        let before = env.port.view();
        let saved = env.port.saved();
        if !play_list_item(env.port, &parsed.list, at as usize) {
            return Ok(Some((fail("not_found"), args)));
        }
        let after = env.port.view();
        let title = after.track.as_ref().map(|track| track.title.clone());
        let id = env.cmd.group.as_deref().unwrap_or(&env.cmd.id);
        let step = Step {
            scope: &[Scope::Track],
            before,
            after,
            saved,
        };
        env.stack.push(id, step, env.now);
        env.undo = true;
        let mut body = Map::new();
        if let Some(started) = &title {
            body.insert("started".into(), json!(started));
        }
        Ok(Some((
            ToolRun {
                result: ok_with(Value::Object(body)),
                intent: Some(VoiceIntent::Play),
                kind: None,
                text: title,
            },
            args,
        )))
    }
}

pub fn tools() -> Vec<Arc<dyn Tool>> {
    vec![Arc::new(ListTracksTool), Arc::new(PlayListTool)]
}
