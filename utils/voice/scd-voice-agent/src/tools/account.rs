use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Value, json};
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

use super::args::{Args, parse_args};
use super::{Attempt, Tool, ToolEnv, fail, ok_with, tool_ok};
use crate::exec::port::invoke;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GoPlusArgs {
    on: Option<bool>,
}

impl Args for GoPlusArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object([("on", ArgSpec::of(ArgType::Boolean))], &[])
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
struct MobileSlice {
    loaded: bool,
    #[serde(alias = "uqOptIn")]
    uq_opt_in: bool,
    uq: String,
}

fn read_mobile(port: &dyn crate::exec::Port) -> Option<MobileSlice> {
    let slice = port.slice("link.mobile")?;
    serde_json::from_value::<MobileSlice>(slice).ok()
}

struct GoPlusQualityTool;

impl Tool for GoPlusQualityTool {
    fn name(&self) -> &'static str {
        "go_plus_quality"
    }

    fn description(&self) -> &'static str {
        "Read or change whether the user's own Go+ subscription, linked in Settings as SoundCloud extended access, upgrades tracks to UQ in the background. It is on by default once linked. Without on it only reads the state; on=true or on=false turns it on or off. not_linked, relink_needed and no_go_plus mean there is no such switch: extended access is not linked, must be linked again, or the account has no Go+."
    }

    fn args(&self) -> ArgsSchema {
        GoPlusArgs::schema()
    }

    fn returns(&self) -> bool {
        true
    }

    fn targets(&self) -> &'static [&'static str] {
        &["link.mobile_refresh", "link.mobile_set_uq"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<GoPlusArgs>(raw)?;
        if invoke(env.port, "link.mobile_refresh", Value::Null).is_err() {
            return Ok(Some((fail("failed"), args)));
        }
        let Some(mobile) = read_mobile(env.port).filter(|mobile| mobile.loaded) else {
            return Ok(Some((fail("failed"), args)));
        };
        if mobile.uq != "allowed" {
            let reason = match mobile.uq.as_str() {
                "unavailable" => "unavailable",
                "not_linked" => "not_linked",
                "relink_needed" => "relink_needed",
                "no_go_plus" => "no_go_plus",
                _ => "failed",
            };
            return Ok(Some((fail(reason), args)));
        }
        let Some(desired) = parsed.on else {
            return Ok(Some((
                tool_ok(ok_with(json!({ "on": mobile.uq_opt_in }))),
                args,
            )));
        };
        if desired == mobile.uq_opt_in {
            return Ok(Some((tool_ok(ok_with(json!({ "on": desired }))), args)));
        }
        if invoke(env.port, "link.mobile_set_uq", json!({ "opt_in": desired })).is_err() {
            return Ok(Some((fail("failed"), args)));
        }
        let saved = read_mobile(env.port).is_some_and(|after| after.uq_opt_in == desired);
        let run = if saved {
            tool_ok(ok_with(json!({ "on": desired })))
        } else {
            fail("failed")
        };
        Ok(Some((run, args)))
    }
}

pub fn tools() -> Vec<Arc<dyn Tool>> {
    vec![Arc::new(GoPlusQualityTool)]
}
