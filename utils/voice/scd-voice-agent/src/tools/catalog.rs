use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Value, json};
use voice_chat::{ArgSpec, ArgType, ArgsSchema};
use voice_engine::EntityEvent;

use super::args::{Args, parse_args};
use super::intent::run_intent_entity;
use super::{Attempt, Tool, ToolEnv, ToolRun, fail, ok_with, tool_ok};
use crate::chat::context::entity_ref;

pub const KINDS: [&str; 4] = ["track", "artist", "album", "playlist"];
pub const MATCHES: usize = 5;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ByNameArgs {
    query: String,
    kind: Option<String>,
}

impl Args for ByNameArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [
                ("query", ArgSpec::of(ArgType::String)),
                ("kind", ArgSpec::choices(&KINDS)),
            ],
            &["query"],
        )
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlayFoundArgs {
    kind: String,
    id: String,
    #[serde(default)]
    queue: Option<bool>,
}

impl Args for PlayFoundArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [
                ("kind", ArgSpec::choices(&KINDS)),
                ("id", ArgSpec::of(ArgType::String)),
                ("queue", ArgSpec::of(ArgType::Boolean)),
            ],
            &["kind", "id"],
        )
    }
}

fn brief(entity: &EntityEvent) -> Value {
    json!({
        "kind": entity.kind,
        "name": entity.name,
        "artist": entity.artist,
    })
}

fn kinds_of(kind: Option<&str>) -> Vec<String> {
    match kind {
        Some(kind) => vec![kind.to_owned()],
        None => KINDS.iter().map(|kind| (*kind).to_owned()).collect(),
    }
}

fn start(env: &mut ToolEnv<'_>, entity: EntityEvent, queue: bool) -> ToolRun {
    let field = if queue { "queued" } else { "started" };
    let intent = if queue { "queue_add" } else { "play" };
    let shown = brief(&entity);
    let mut run = run_intent_entity(env, intent, None, Some(entity));
    if run.result.get("ok").and_then(Value::as_bool) == Some(true) {
        run.result = ok_with(json!({ field: shown }));
    }
    run
}

fn repeats(done: Option<&String>, asked_kind: Option<&str>) -> bool {
    let Some(done) = done else {
        return false;
    };
    asked_kind.is_none() || asked_kind == Some(done.as_str())
}

struct ByNameTool {
    queue: bool,
}

impl Tool for ByNameTool {
    fn name(&self) -> &'static str {
        if self.queue { "queue_add" } else { "play" }
    }

    fn description(&self) -> &'static str {
        if self.queue {
            "Find music by name and add the best match to the queue. Returns what was added."
        } else {
            "Find music by name (track, artist, album or playlist) and play the best match. Returns what started."
        }
    }

    fn args(&self) -> ArgsSchema {
        ByNameArgs::schema()
    }

    fn returns(&self) -> bool {
        true
    }

    fn targets(&self) -> &'static [&'static str] {
        if self.queue {
            &["library.queue"]
        } else {
            &["library.play"]
        }
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<ByNameArgs>(raw)?;
        let key = (self.name().to_owned(), parsed.query.trim().to_lowercase());
        if repeats(env.cache.done.get(&key), parsed.kind.as_deref()) {
            return Ok(None);
        }
        let kinds = kinds_of(parsed.kind.as_deref());
        let matches = match env.port.resolve(&parsed.query, &kinds) {
            Ok(matches) => matches,
            Err(_) => return Ok(Some((fail("failed"), args))),
        };
        let Some(best) = matches.into_iter().next() else {
            return Ok(Some((fail("not_found"), args)));
        };
        let best_kind = best.kind.to_owned();
        let run = start(env, best, self.queue);
        if run.result.get("ok").and_then(Value::as_bool) == Some(true) {
            env.cache.done.insert(key, best_kind);
        }
        Ok(Some((run, args)))
    }
}

struct SearchTool;

impl Tool for SearchTool {
    fn name(&self) -> &'static str {
        "search"
    }

    fn description(&self) -> &'static str {
        "Search by name the way the app search does, plus the likes and superlikes of the user matched by how the name sounds. Search the whole phrase when it holds more than one name. Returns up to 5 matches with kind, name, artist and id for play_found. When the artist is found but no title fits, list_tracks with that artist reads their tracks in likes and superlikes."
    }

    fn args(&self) -> ArgsSchema {
        ByNameArgs::schema()
    }

    fn returns(&self) -> bool {
        true
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<ByNameArgs>(raw)?;
        let kinds = kinds_of(parsed.kind.as_deref());
        let matches = match env.port.resolve(&parsed.query, &kinds) {
            Ok(matches) => matches,
            Err(_) => return Ok(Some((fail("failed"), args))),
        };
        let mut shown = Vec::new();
        for entity in matches.into_iter().take(MATCHES) {
            env.cache
                .found
                .insert((entity.kind.to_owned(), entity.id.clone()), entity.clone());
            shown.push(entity_ref(&entity));
        }
        Ok(Some((tool_ok(ok_with(json!({ "matches": shown }))), args)))
    }
}

struct PlayFoundTool;

impl Tool for PlayFoundTool {
    fn name(&self) -> &'static str {
        "play_found"
    }

    fn description(&self) -> &'static str {
        "Play a match by its kind and id. Ids come from search results or from context.candidates. queue=true adds it to the queue instead."
    }

    fn args(&self) -> ArgsSchema {
        PlayFoundArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["library.play", "library.queue"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<PlayFoundArgs>(raw)?;
        let Some(entity) = env.cache.found.get(&(parsed.kind, parsed.id)).cloned() else {
            return Ok(Some((fail("unknown_id"), args)));
        };
        let run = start(env, entity, parsed.queue == Some(true));
        Ok(Some((run, args)))
    }
}

pub fn tools() -> Vec<Arc<dyn Tool>> {
    vec![
        Arc::new(ByNameTool { queue: false }),
        Arc::new(ByNameTool { queue: true }),
        Arc::new(SearchTool),
        Arc::new(PlayFoundTool),
    ]
}
