use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Map, Value, json};
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

use super::args::{Args, EmptyArgs, parse_args};
use super::open_rooms::{CODE_LENGTH, OpenRoomEntry, clean_code, pick_open, show_rooms};
use super::{Attempt, Tool, ToolEnv, ToolRun, fail, ok_with, tool_ok};
use crate::exec::port::{Port, invoke};

pub use super::open_rooms::{OpenRoomShown, OpenRoomTrack, ROOMS_SHOWN};

pub const TOGETHER_ACTS: [&str; 5] = ["start", "join", "invite", "visibility", "leave"];

#[derive(Deserialize)]
struct OpenListReply {
    rooms: Vec<OpenRoomEntry>,
    #[serde(default)]
    failed: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TogetherArgs {
    act: String,
    code: Option<String>,
    host: Option<String>,
    open: Option<bool>,
}

impl Args for TogetherArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [
                ("act", ArgSpec::choices(&TOGETHER_ACTS)),
                ("code", ArgSpec::of(ArgType::String)),
                ("host", ArgSpec::of(ArgType::String)),
                ("open", ArgSpec::of(ArgType::Boolean)),
            ],
            &["act"],
        )
    }
}

fn error_code(err: &str) -> &str {
    err.split(':').next().unwrap_or(err).trim()
}

fn map_join_error(err: &str, gone: &'static str) -> &'static str {
    match error_code(err) {
        "not_found" | "closed" | "invalid_code" => gone,
        "full" => "room_full",
        _ => "failed",
    }
}

fn code_from_state(value: &Value) -> Option<String> {
    value
        .get("code")
        .and_then(Value::as_str)
        .filter(|code| !code.is_empty())
        .map(str::to_owned)
}

fn room_result(code: Option<String>, copied: bool) -> ToolRun {
    let mut map = Map::new();
    map.insert(
        "code".into(),
        code.map(Value::String).unwrap_or(Value::Null),
    );
    if copied {
        map.insert("invite_copied".into(), json!(true));
    }
    tool_ok(ok_with(Value::Object(map)))
}

fn run_in_room(port: &dyn Port, act: &str, open: bool, code: String, host: bool) -> ToolRun {
    match act {
        "leave" => {
            if invoke(port, "rooms.leave", Value::Null).is_err() {
                return fail("failed");
            }
            room_result(None, false)
        }
        "visibility" => {
            if !host {
                return fail("not_host");
            }
            if invoke(port, "rooms.set_public", json!({ "public": open })).is_err() {
                return fail("failed");
            }
            room_result(Some(code), false)
        }
        "invite" => {
            let shared = invoke(port, "rooms.share_text", Value::Null)
                .ok()
                .and_then(|v| v.as_str().filter(|s| !s.is_empty()).map(str::to_owned));
            if shared.is_some() {
                room_result(Some(code), true)
            } else {
                fail("failed")
            }
        }
        _ => fail("in_room"),
    }
}

fn run_join(port: &dyn Port, code: &str, host: &str) -> ToolRun {
    if !code.trim().is_empty() {
        let clean = clean_code(code);
        if clean.len() != CODE_LENGTH {
            return fail("bad_code");
        }
        return match invoke(port, "rooms.join", json!({ "code": clean })) {
            Ok(state) => match code_from_state(&state) {
                Some(joined) => room_result(Some(joined), false),
                None => fail("failed"),
            },
            Err(err) => fail(map_join_error(&err, "bad_code")),
        };
    }
    let Ok(raw) = invoke(port, "rooms.open_list", Value::Null) else {
        return fail("failed");
    };
    let Ok(list) = serde_json::from_value::<OpenListReply>(raw) else {
        return fail("failed");
    };
    if list.failed {
        return fail("failed");
    }
    let Some(picked) = pick_open(&list.rooms, host) else {
        return fail("no_open_room");
    };
    if picked.full {
        return fail("room_full");
    }
    match invoke(
        port,
        "rooms.join_open",
        json!({ "host_id": picked.host_id }),
    ) {
        Ok(state) => match code_from_state(&state) {
            Some(joined) => room_result(Some(joined), false),
            None => fail("failed"),
        },
        Err(err) => fail(map_join_error(&err, "no_open_room")),
    }
}

struct TogetherTool;

impl Tool for TogetherTool {
    fn name(&self) -> &'static str {
        "together"
    }

    fn description(&self) -> &'static str {
        "Listen together in a shared room. start opens one and copies the invite, open=true makes it public; join enters by a 6-character code, or the public room of a host from open_rooms, or the busiest public room when neither is given; invite copies the invite; visibility makes the room the user hosts public (open=true) or private; leave exits. The current room is in the context as together."
    }

    fn args(&self) -> ArgsSchema {
        TogetherArgs::schema()
    }

    fn returns(&self) -> bool {
        true
    }

    fn targets(&self) -> &'static [&'static str] {
        &[
            "rooms.create",
            "rooms.join",
            "rooms.join_open",
            "rooms.leave",
            "rooms.set_public",
            "rooms.open_list",
            "rooms.share_text",
        ]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<TogetherArgs>(raw)?;
        let open = parsed.open == Some(true);
        let state = env.port.slice("rooms.state");
        let current = state.as_ref().and_then(code_from_state);
        if let Some(code) = current {
            let host = state
                .as_ref()
                .and_then(|s| s.get("role").and_then(Value::as_str))
                == Some("host");
            return Ok(Some((
                run_in_room(env.port, &parsed.act, open, code, host),
                args,
            )));
        }
        let run = match parsed.act.as_str() {
            "join" => run_join(
                env.port,
                parsed.code.as_deref().unwrap_or(""),
                parsed.host.as_deref().unwrap_or(""),
            ),
            "start" => match invoke(env.port, "rooms.create", json!({ "public": open })) {
                Ok(created) => match code_from_state(&created) {
                    Some(code) => {
                        let _ = invoke(env.port, "rooms.share_text", Value::Null);
                        room_result(Some(code), true)
                    }
                    None => fail("failed"),
                },
                Err(err) => fail(map_join_error(&err, "no_open_room")),
            },
            _ => fail("no_room"),
        };
        Ok(Some((run, args)))
    }
}

struct OpenRoomsTool;

impl Tool for OpenRoomsTool {
    fn name(&self) -> &'static str {
        "open_rooms"
    }

    fn description(&self) -> &'static str {
        "List public listening rooms anyone can join: host name, what plays, listeners and capacity, busiest first. Join one with together act=join and its host."
    }

    fn args(&self) -> ArgsSchema {
        EmptyArgs::schema()
    }

    fn returns(&self) -> bool {
        true
    }

    fn targets(&self) -> &'static [&'static str] {
        &["rooms.open_list"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (_, args) = parse_args::<EmptyArgs>(raw)?;
        let Ok(reply) = invoke(env.port, "rooms.open_list", Value::Null) else {
            return Ok(Some((fail("failed"), args)));
        };
        let Ok(list) = serde_json::from_value::<OpenListReply>(reply) else {
            return Ok(Some((fail("failed"), args)));
        };
        if list.failed {
            return Ok(Some((fail("failed"), args)));
        }
        let rooms = show_rooms(&list.rooms);
        Ok(Some((tool_ok(ok_with(json!({ "rooms": rooms }))), args)))
    }
}

pub fn tools() -> Vec<Arc<dyn Tool>> {
    vec![Arc::new(TogetherTool), Arc::new(OpenRoomsTool)]
}
