use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use mlua::{Lua, LuaSerdeExt, Table, Value};
use tokio::runtime::Handle;

use crate::guard::{Denied, Guard};
use crate::rules::{CloseRules, WindowOpenOptions};
use crate::window::WebViewPort;

use super::types::RunEnv;
use super::wv_fetch::register_wv_fetch;

pub(super) fn register_wv(
    lua: &Lua,
    env: &RunEnv<'_>,
    deadline: Instant,
    guard: &Rc<Guard>,
    denied: &Rc<Cell<Option<Denied>>>,
) -> mlua::Result<()> {
    let wv = lua.create_table()?;
    register_wv_open(
        lua,
        &wv,
        Arc::clone(&env.webview),
        env.runtime.clone(),
        Rc::clone(guard),
        env.allowed_hosts.to_vec(),
        env.page_hosts.to_vec(),
        env.consent_granted,
        Rc::clone(denied),
        deadline,
    )?;
    register_wv_navigate(
        lua,
        &wv,
        Arc::clone(&env.webview),
        env.runtime.clone(),
        Rc::clone(guard),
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
        Rc::clone(guard),
        Rc::clone(denied),
        deadline,
    )?;
    register_wv_close(lua, &wv, Arc::clone(&env.webview), env.runtime.clone())?;
    lua.globals().set("wv", wv)?;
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
