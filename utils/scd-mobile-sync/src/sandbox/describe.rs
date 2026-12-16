use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use mlua::{Function, LuaSerdeExt, Value};

use crate::rules::OpenTrigger;

use super::runtime::{
    capabilities, first_line, make_vm, register_pure_helpers, sandbox_err, scrub,
};
use super::types::{DescribeInput, RunError};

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
