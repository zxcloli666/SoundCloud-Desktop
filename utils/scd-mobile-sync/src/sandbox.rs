use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use mlua::{Function, HookTriggers, Lua, LuaOptions, LuaSerdeExt, StdLib, Table, Value, VmState};
use serde::{Deserialize, Serialize};
use tokio::runtime::Handle;
use url::Url;

use crate::backend::{AckItem, AckRequest, BackendPort, ClaimRequest};
use crate::guard::{Denied, FetchRequest, Guard};
use crate::rules::{CloseRules, OpenTrigger, WindowOpenOptions};
use crate::state::{ProgressUpdate, SyncSnapshot};
use crate::window::WebViewPort;

const HOOK_EVERY: u32 = 50_000;
const MAX_SLEEP_MS: u64 = 15_000;
const MAX_CLAIM_LIMIT: u32 = 50;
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

#[derive(Clone, Copy)]
pub struct Limits {
    pub max_calls: u32,
    pub max_time: Duration,
    pub max_memory: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_calls: 256,
            max_time: Duration::from_secs(600),
            max_memory: 32 * 1024 * 1024,
        }
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum RunError {
    #[error("denied: {}", .0.code())]
    Denied(Denied),
    #[error("cancelled")]
    Cancelled,
    #[error("script: {0}")]
    Script(String),
    #[error("sandbox: {0}")]
    Sandbox(String),
}

impl RunError {
    pub fn code(&self) -> &'static str {
        match self {
            RunError::Denied(denied) => denied.code(),
            RunError::Cancelled => "cancelled",
            RunError::Script(_) => "script",
            RunError::Sandbox(_) => "sandbox",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunResult {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub synced: u32,
    #[serde(default)]
    pub failed: u32,
    #[serde(default)]
    pub detail: Option<String>,
}

pub struct DescribeInput<'a> {
    pub app_version: &'a str,
    pub snapshot: &'a SyncSnapshot,
}

pub fn eval_describe(script: &str, input: DescribeInput<'_>) -> Result<OpenTrigger, RunError> {
    let deadline = Instant::now() + Duration::from_secs(3);
    let cancel = Arc::new(AtomicBool::new(false));
    let lua = make_vm(16 * 1024 * 1024, deadline, cancel).map_err(sandbox_err)?;
    register_pure_helpers(&lua, Rc::new(RefCell::new(Vec::new()))).map_err(sandbox_err)?;
    lua.load(script)
        .set_name("mobile-sync-describe")
        .exec()
        .map_err(|error| RunError::Script(first_line(&error.to_string())))?;
    let describe: Function = lua
        .globals()
        .get("describe")
        .map_err(|error| RunError::Script(first_line(&error.to_string())))?;
    let ctx = lua.create_table().map_err(sandbox_err)?;
    ctx.set("app_version", input.app_version)
        .map_err(sandbox_err)?;
    ctx.set(
        "capabilities",
        lua.to_value(&capabilities()).map_err(sandbox_err)?,
    )
    .map_err(sandbox_err)?;
    ctx.set("sync", lua.to_value(input.snapshot).map_err(sandbox_err)?)
        .map_err(sandbox_err)?;
    let out: Value = describe
        .call(ctx)
        .map_err(|error| RunError::Script(first_line(&error.to_string())))?;
    let parsed = lua
        .from_value::<OpenTrigger>(out)
        .map_err(|error| RunError::Script(first_line(&error.to_string())))?;
    scrub(&lua);
    Ok(parsed)
}

pub struct RunEnv<'a> {
    pub script: &'a str,
    pub app_version: &'a str,
    pub locale: &'a str,
    pub allowed_hosts: &'a [String],
    pub page_hosts: &'a [String],
    pub consent_granted: bool,
    pub limits: Limits,
    pub runtime: Handle,
    pub cancel: Arc<AtomicBool>,
    pub backend: Arc<dyn BackendPort>,
    pub webview: Arc<dyn WebViewPort>,
    pub on_progress: Arc<dyn Fn(ProgressUpdate) + Send + Sync>,
}

struct TrackedLease {
    items: HashMap<(String, i64), ()>,
}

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

fn capabilities() -> Vec<&'static str> {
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

fn make_vm(max_memory: usize, deadline: Instant, cancel: Arc<AtomicBool>) -> mlua::Result<Lua> {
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

fn register_pure_helpers(lua: &Lua, secrets: Rc<RefCell<Vec<String>>>) -> mlua::Result<()> {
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

fn register_run_api(
    lua: &Lua,
    env: &RunEnv<'_>,
    deadline: Instant,
    denied: &Rc<Cell<Option<Denied>>>,
    secrets: &Rc<RefCell<Vec<String>>>,
    tracked: &Rc<RefCell<HashMap<String, TrackedLease>>>,
) -> mlua::Result<()> {
    let guard = Rc::new(Guard::new(
        env.allowed_hosts,
        env.page_hosts,
        env.limits.max_calls,
    ));
    let allowed_hosts = env.allowed_hosts.to_vec();
    let page_hosts = env.page_hosts.to_vec();
    let consent_granted = env.consent_granted;

    let wv = lua.create_table()?;
    register_wv_open(
        lua,
        &wv,
        Arc::clone(&env.webview),
        env.runtime.clone(),
        Rc::clone(&guard),
        allowed_hosts,
        page_hosts,
        consent_granted,
        Rc::clone(denied),
        deadline,
    )?;
    register_wv_navigate(
        lua,
        &wv,
        Arc::clone(&env.webview),
        env.runtime.clone(),
        Rc::clone(&guard),
        Rc::clone(denied),
        deadline,
    )?;
    register_wv_wait(
        lua,
        &wv,
        Arc::clone(&env.webview),
        env.runtime.clone(),
        Arc::clone(&env.cancel),
        deadline,
    )?;
    register_wv_fetch(
        lua,
        &wv,
        Arc::clone(&env.webview),
        env.runtime.clone(),
        Rc::clone(&guard),
        Rc::clone(denied),
        deadline,
    )?;
    register_wv_close(lua, &wv, Arc::clone(&env.webview), env.runtime.clone())?;
    lua.globals().set("wv", wv)?;

    let backend = lua.create_table()?;
    register_backend_claim(
        lua,
        &backend,
        Arc::clone(&env.backend),
        env.runtime.clone(),
        Rc::clone(secrets),
        Rc::clone(tracked),
        deadline,
    )?;
    register_backend_ack(
        lua,
        &backend,
        Arc::clone(&env.backend),
        env.runtime.clone(),
        Rc::clone(tracked),
        deadline,
    )?;
    lua.globals().set("backend", backend)?;

    let ui = lua.create_table()?;
    let on_progress = Arc::clone(&env.on_progress);
    ui.set(
        "progress",
        lua.create_function(move |lua, value: Value| {
            let update: ProgressUpdate = lua.from_value(value)?;
            on_progress(update);
            Ok(())
        })?,
    )?;
    lua.globals().set("ui", ui)?;

    let cancel = Arc::clone(&env.cancel);
    let rt = env.runtime.clone();
    lua.globals().set(
        "sleep",
        lua.create_function(move |_, ms: u64| {
            let clamped = ms.min(MAX_SLEEP_MS);
            let mut remaining = clamped;
            while remaining > 0 {
                if cancel.load(Ordering::Relaxed) {
                    return Err(mlua::Error::RuntimeError("cancelled".into()));
                }
                if Instant::now() >= deadline {
                    return Err(mlua::Error::RuntimeError("deadline".into()));
                }
                let step = remaining.min(100);
                rt.block_on(tokio::time::sleep(Duration::from_millis(step)));
                remaining -= step;
            }
            Ok(())
        })?,
    )?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn register_wv_open(
    lua: &Lua,
    wv: &Table,
    webview: Arc<dyn WebViewPort>,
    runtime: Handle,
    guard: Rc<Guard>,
    allowed_hosts: Vec<String>,
    page_hosts: Vec<String>,
    consent_granted: bool,
    denied: Rc<Cell<Option<Denied>>>,
    deadline: Instant,
) -> mlua::Result<()> {
    wv.set(
        "open",
        lua.create_function(move |lua, value: Value| {
            if Instant::now() >= deadline {
                return Err(mlua::Error::RuntimeError("deadline".into()));
            }
            let opts: WindowOpenOptions = lua.from_value(value)?;
            if !consent_granted && opts.visible {
                denied.set(Some(Denied::NoConsent));
                return Err(mlua::Error::RuntimeError(Denied::NoConsent.code().into()));
            }
            if let Err(reason) = guard.check_page(&opts.url) {
                denied.set(Some(reason));
                return Err(mlua::Error::RuntimeError(reason.code().into()));
            }
            let reply = lua.create_table()?;
            match runtime.block_on(webview.open(opts, allowed_hosts.clone(), page_hosts.clone())) {
                Ok(()) => reply.set("ok", true)?,
                Err(error) => {
                    reply.set("ok", false)?;
                    reply.set("error", error.to_string())?;
                }
            }
            Ok(reply)
        })?,
    )
}

fn register_wv_navigate(
    lua: &Lua,
    wv: &Table,
    webview: Arc<dyn WebViewPort>,
    runtime: Handle,
    guard: Rc<Guard>,
    denied: Rc<Cell<Option<Denied>>>,
    deadline: Instant,
) -> mlua::Result<()> {
    wv.set(
        "navigate",
        lua.create_function(move |lua, (url, close_on): (String, Option<Value>)| {
            if Instant::now() >= deadline {
                return Err(mlua::Error::RuntimeError("deadline".into()));
            }
            if let Err(reason) = guard.check_page(&url) {
                denied.set(Some(reason));
                return Err(mlua::Error::RuntimeError(reason.code().into()));
            }
            let parsed_rules = match close_on {
                Some(Value::Nil) | None => None,
                Some(val) => Some(lua.from_value::<CloseRules>(val)?),
            };
            let reply = lua.create_table()?;
            match runtime.block_on(webview.navigate(url, parsed_rules)) {
                Ok(()) => reply.set("ok", true)?,
                Err(error) => {
                    reply.set("ok", false)?;
                    reply.set("error", error.to_string())?;
                }
            }
            Ok(reply)
        })?,
    )
}

fn register_wv_wait(
    lua: &Lua,
    wv: &Table,
    webview: Arc<dyn WebViewPort>,
    runtime: Handle,
    cancel: Arc<AtomicBool>,
    deadline: Instant,
) -> mlua::Result<()> {
    wv.set(
        "wait_event",
        lua.create_function(move |lua, opts: Option<Table>| {
            if cancel.load(Ordering::Relaxed) {
                return Err(mlua::Error::RuntimeError("cancelled".into()));
            }
            if Instant::now() >= deadline {
                return Err(mlua::Error::RuntimeError("deadline".into()));
            }
            let mut timeout_ms: u64 = 180_000;
            let mut close_on: Option<CloseRules> = None;
            if let Some(table) = opts {
                if let Some(t) = table.get::<Option<u64>>("timeout_ms")? {
                    timeout_ms = t;
                }
                if let Some(val) = table.get::<Option<Value>>("close_on")?
                    && !matches!(val, Value::Nil)
                {
                    close_on = Some(lua.from_value::<CloseRules>(val)?);
                }
            }
            let remaining = deadline
                .saturating_duration_since(Instant::now())
                .as_millis() as u64;
            let effective = timeout_ms.min(remaining.max(100));
            let event = runtime
                .block_on(webview.wait_event(close_on, effective))
                .map_err(|error| mlua::Error::RuntimeError(error.to_string()))?;
            lua.to_value(&event)
        })?,
    )
}

fn register_wv_fetch(
    lua: &Lua,
    wv: &Table,
    webview: Arc<dyn WebViewPort>,
    runtime: Handle,
    guard: Rc<Guard>,
    denied: Rc<Cell<Option<Denied>>>,
    deadline: Instant,
) -> mlua::Result<()> {
    wv.set(
        "fetch",
        lua.create_function(move |lua, table: Table| {
            if Instant::now() >= deadline {
                return Err(mlua::Error::RuntimeError("deadline".into()));
            }
            let req = read_fetch_request(&table)?;
            if let Err(reason) = guard.check_fetch(&req) {
                denied.set(Some(reason));
                return Err(mlua::Error::RuntimeError(reason.code().into()));
            }
            let response = runtime
                .block_on(webview.fetch(req))
                .map_err(|error| mlua::Error::RuntimeError(error.to_string()))?;
            let reply = lua.create_table()?;
            reply.set("status", response.status)?;
            reply.set("body", response.body)?;
            let headers = lua.create_table()?;
            for (name, val) in response.headers {
                headers.set(name.to_ascii_lowercase(), val)?;
            }
            reply.set("headers", headers)?;
            if let Some(error) = response.error {
                reply.set("error", error)?;
            }
            Ok(reply)
        })?,
    )
}

fn register_wv_close(
    lua: &Lua,
    wv: &Table,
    webview: Arc<dyn WebViewPort>,
    runtime: Handle,
) -> mlua::Result<()> {
    wv.set(
        "close",
        lua.create_function(move |_, ()| {
            let _ = runtime.block_on(webview.close());
            Ok(())
        })?,
    )
}

fn register_backend_claim(
    lua: &Lua,
    backend_tbl: &Table,
    backend: Arc<dyn BackendPort>,
    runtime: Handle,
    secrets: Rc<RefCell<Vec<String>>>,
    tracked: Rc<RefCell<HashMap<String, TrackedLease>>>,
    deadline: Instant,
) -> mlua::Result<()> {
    backend_tbl.set(
        "claim",
        lua.create_function(move |lua, value: Value| {
            if Instant::now() >= deadline {
                return Err(mlua::Error::RuntimeError("deadline".into()));
            }
            let mut req: ClaimRequest = lua.from_value(value)?;
            req.limit = req.limit.clamp(1, MAX_CLAIM_LIMIT);
            match runtime.block_on(backend.claim(req)) {
                Ok(resp) => {
                    if let Some(auth) = &resp.auth {
                        secrets.borrow_mut().push(auth.access_token.clone());
                    }
                    if let Some(lease_id) = &resp.lease_id
                        && !resp.items.is_empty()
                    {
                        let mut map = tracked.borrow_mut();
                        let entry = map.entry(lease_id.clone()).or_insert_with(|| TrackedLease {
                            items: HashMap::new(),
                        });
                        for item in &resp.items {
                            entry.items.insert((item.id.clone(), item.generation), ());
                        }
                    }
                    lua.to_value(&resp)
                }
                Err(error) => {
                    let reply = lua.create_table()?;
                    reply.set("error", error.to_string())?;
                    Ok(Value::Table(reply))
                }
            }
        })?,
    )
}

fn register_backend_ack(
    lua: &Lua,
    backend_tbl: &Table,
    backend: Arc<dyn BackendPort>,
    runtime: Handle,
    tracked: Rc<RefCell<HashMap<String, TrackedLease>>>,
    deadline: Instant,
) -> mlua::Result<()> {
    backend_tbl.set(
        "ack",
        lua.create_function(move |lua, value: Value| {
            if Instant::now() >= deadline {
                return Err(mlua::Error::RuntimeError("deadline".into()));
            }
            let req: AckRequest = lua.from_value(value)?;
            let lease_id = req.lease_id.clone();
            let acked: HashSet<(String, i64)> = req
                .results
                .iter()
                .map(|r| (r.id.clone(), r.generation))
                .collect();
            let reply = lua.create_table()?;
            match runtime.block_on(backend.ack(req)) {
                Ok(resp) => {
                    if let Some(lease) = tracked.borrow_mut().get_mut(&lease_id) {
                        for key in acked {
                            lease.items.remove(&key);
                        }
                    }
                    reply.set("ok", true)?;
                    reply.set("accepted", resp.accepted)?;
                }
                Err(error) => {
                    reply.set("ok", false)?;
                    reply.set("error", error.to_string())?;
                }
            }
            Ok(reply)
        })?,
    )
}

fn defer_unacked(
    runtime: &Handle,
    backend: &Arc<dyn BackendPort>,
    tracked: &Rc<RefCell<HashMap<String, TrackedLease>>>,
) {
    let leftover: Vec<(String, Vec<AckItem>)> = tracked
        .borrow_mut()
        .drain()
        .filter_map(|(lease_id, lease)| {
            if lease.items.is_empty() {
                return None;
            }
            let results = lease
                .items
                .into_keys()
                .map(|(id, generation)| AckItem {
                    id,
                    generation,
                    status: "deferred".to_owned(),
                    code: None,
                    detail: Some("session_ended".to_owned()),
                })
                .collect();
            Some((lease_id, results))
        })
        .collect();
    for (lease_id, results) in leftover {
        let _ = runtime.block_on(backend.ack(AckRequest { lease_id, results }));
    }
}

fn read_fetch_request(table: &Table) -> mlua::Result<FetchRequest> {
    let mut headers = Vec::new();
    if let Some(given) = table.get::<Option<Table>>("headers")? {
        for pair in given.pairs::<String, String>() {
            headers.push(pair?);
        }
    }
    Ok(FetchRequest {
        url: table.get("url")?,
        method: table
            .get::<Option<String>>("method")?
            .unwrap_or_else(|| "GET".to_owned()),
        headers,
        body: table.get::<Option<String>>("body")?,
        timeout_ms: table.get::<Option<u64>>("timeout_ms")?,
    })
}

fn scrub(lua: &Lua) {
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

fn sandbox_err(error: mlua::Error) -> RunError {
    RunError::Sandbox(first_line(&error.to_string()))
}

fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or(text).to_owned()
}

#[cfg(test)]
#[path = "sandbox_tests.rs"]
mod tests;
