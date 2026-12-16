use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use mlua::{Lua, LuaSerdeExt, Table, Value};
use tokio::runtime::Handle;

use crate::backend::{AckItem, AckRequest, BackendPort, ClaimRequest};
use crate::guard::{Denied, Guard};
use crate::state::ProgressUpdate;

use super::types::RunEnv;
use super::wv::register_wv;

const MAX_SLEEP_MS: u64 = 15_000;
const MAX_CLAIM_LIMIT: u32 = 50;

pub(super) struct TrackedLease {
    items: HashMap<(String, i64), ()>,
}

pub(super) fn register_run_api(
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

    register_wv(lua, env, deadline, &guard, denied)?;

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

pub(super) fn defer_unacked(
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
