use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use mlua::{Function, HookTriggers, Lua, LuaOptions, LuaSerdeExt, StdLib, Table, Value, VmState};
use url::Url;

use super::bindings::{TrackedLease, defer_unacked, register_run_api};
use super::types::{RunEnv, RunError, RunResult};

const HOOK_EVERY: u32 = 50_000;
const UNSAFE_GLOBALS: [&str; 15] = [
    "load",
    "loadstring",
    "loadfile",
    "dofile",
    "require",
    "collectgarbage",
    "getmetatable",
    "setmetatable",
    "rawget",
    "rawset",
    "rawequal",
    "rawlen",
    "newproxy",
    "_G",
    "package",
];

pub fn eval_run(env: RunEnv<'_>) -> Result<RunResult, RunError> {
    let deadline = Instant::now() + env.limits.max_time;
    let denied = Rc::new(Cell::new(None));
    let secrets: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let tracked: Rc<RefCell<HashMap<String, TrackedLease>>> = Rc::new(RefCell::new(HashMap::new()));

    let lua =
        make_vm(env.limits.max_memory, deadline, Arc::clone(&env.cancel)).map_err(sandbox_err)?;
    register_pure_helpers(&lua, Rc::clone(&secrets)).map_err(sandbox_err)?;
    register_run_api(&lua, &env, deadline, &denied, &secrets, &tracked).map_err(sandbox_err)?;

    let exec_res = lua
        .load(env.script)
        .set_name("mobile-sync-run")
        .exec()
        .and_then(|_| {
            let run_fn: Function = lua.globals().get("run")?;
            let ctx = lua.create_table()?;
            ctx.set("app_version", env.app_version)?;
            ctx.set("locale", env.locale)?;
            ctx.set("interactive", env.consent_granted)?;
            ctx.set("capabilities", lua.to_value(&capabilities())?)?;
            let val: Value = run_fn.call(ctx)?;
            lua.from_value::<RunResult>(val)
        });

    scrub(&lua);
    defer_unacked(&env.runtime, &env.backend, &tracked);
    let _ = env.runtime.block_on(env.webview.close());

    if env.cancel.load(Ordering::Relaxed) {
        return Err(RunError::Cancelled);
    }
    match (denied.get(), exec_res) {
        (Some(reason), _) => Err(RunError::Denied(reason)),
        (None, Ok(result)) => Ok(result),
        (None, Err(error)) => Err(RunError::Script(first_line(&error.to_string()))),
    }
}

pub(super) fn capabilities() -> Vec<&'static str> {
    vec![
        "wv.open",
        "wv.hidden",
        "wv.navigate",
        "wv.wait_event",
        "wv.fetch",
        "wv.close",
        "backend.claim",
        "backend.ack",
        "ui.progress",
        "close_on.url_matches",
        "close_on.url_leaves_hosts",
        "close_on.on_load",
        "close_on.post_message",
        "close_on.manual_done",
    ]
}

pub(super) fn make_vm(
    max_memory: usize,
    deadline: Instant,
    cancel: Arc<AtomicBool>,
) -> mlua::Result<Lua> {
    let lua = Lua::new_with(
        StdLib::STRING | StdLib::TABLE | StdLib::MATH,
        LuaOptions::default(),
    )?;
    lua.set_memory_limit(max_memory)?;
    for name in UNSAFE_GLOBALS {
        lua.globals().set(name, Value::Nil)?;
    }
    lua.globals()
        .get::<Table>("string")?
        .set("dump", Value::Nil)?;
    lua.set_hook(
        HookTriggers::new().every_nth_instruction(HOOK_EVERY),
        move |_, _| {
            if cancel.load(Ordering::Relaxed) {
                return Err(mlua::Error::RuntimeError("cancelled".into()));
            }
            if Instant::now() >= deadline {
                return Err(mlua::Error::RuntimeError("deadline".into()));
            }
            Ok(VmState::Continue)
        },
    );
    Ok(lua)
}

pub(super) fn register_pure_helpers(
    lua: &Lua,
    secrets: Rc<RefCell<Vec<String>>>,
) -> mlua::Result<()> {
    let globals = lua.globals();
    globals.set(
        "log",
        lua.create_function(move |_, msg: String| {
            let mut safe = msg;
            for secret in secrets.borrow().iter() {
                if !secret.is_empty() {
                    safe = safe.replace(secret, "[redacted]");
                }
            }
            tracing::info!(target: "scd_mobile_sync::lua", "{safe}");
            Ok(())
        })?,
    )?;
    globals.set("json_encode", lua.create_function(json_encode)?)?;
    globals.set("json_decode", lua.create_function(json_decode)?)?;
    globals.set("urlencode", lua.create_function(urlencode)?)?;
    globals.set("b64encode", lua.create_function(b64encode)?)?;
    globals.set("url_parse", lua.create_function(url_parse)?)?;
    Ok(())
}

pub(super) fn scrub(lua: &Lua) {
    let _ = lua.globals().set("wv", Value::Nil);
    let _ = lua.globals().set("backend", Value::Nil);
    let _ = lua.globals().set("ui", Value::Nil);
    let _ = lua.gc_collect();
    let _ = lua.gc_collect();
}

fn json_encode(lua: &Lua, value: Value) -> mlua::Result<mlua::String> {
    let json: serde_json::Value = lua.from_value(value)?;
    let bytes = serde_json::to_vec(&json)
        .map_err(|error| mlua::Error::RuntimeError(format!("json_encode: {error}")))?;
    lua.create_string(bytes)
}

fn json_decode(lua: &Lua, text: mlua::String) -> mlua::Result<Value> {
    let json: serde_json::Value = serde_json::from_slice(&text.as_bytes())
        .map_err(|error| mlua::Error::RuntimeError(format!("json_decode: {error}")))?;
    lua.to_value(&json)
}

fn urlencode(lua: &Lua, text: mlua::String) -> mlua::Result<mlua::String> {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::new();
    for &byte in text.as_bytes().iter() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => {
                out.push('%');
                out.push(HEX[(byte >> 4) as usize] as char);
                out.push(HEX[(byte & 0x0f) as usize] as char);
            }
        }
    }
    lua.create_string(out)
}

fn b64encode(lua: &Lua, text: mlua::String) -> mlua::Result<mlua::String> {
    lua.create_string(STANDARD.encode(text.as_bytes()))
}

fn url_parse(lua: &Lua, raw: String) -> mlua::Result<Value> {
    let Ok(url) = Url::parse(&raw) else {
        return Ok(Value::Nil);
    };
    let out = lua.create_table()?;
    out.set("scheme", url.scheme())?;
    out.set("host", url.host_str().unwrap_or(""))?;
    out.set("path", url.path())?;
    out.set("query", url.query().unwrap_or(""))?;
    Ok(Value::Table(out))
}

pub(super) fn sandbox_err(error: mlua::Error) -> RunError {
    RunError::Sandbox(first_line(&error.to_string()))
}

pub(super) fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or(text).to_owned()
}
