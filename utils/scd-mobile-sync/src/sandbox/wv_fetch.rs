use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use mlua::{Lua, Table};
use tokio::runtime::Handle;

use crate::guard::{Denied, FetchRequest, Guard};
use crate::window::WebViewPort;

pub(super) fn register_wv_fetch(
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
