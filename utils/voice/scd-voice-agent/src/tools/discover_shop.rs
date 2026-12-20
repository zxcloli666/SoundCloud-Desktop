use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Value, json};
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

use super::args::{Args, EmptyArgs, parse_args};
use super::{Attempt, Tool, ToolEnv, fail, ok, tool_ok};
use crate::exec::port::invoke;
use crate::ui_port::{VoiceUiAnswer, VoiceUiAsk};

const CHART_WINDOWS: [&str; 3] = ["24h", "7d", "30d"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OpenDiscoverChartsArgs {
    window: Option<String>,
    play: Option<bool>,
}

impl Args for OpenDiscoverChartsArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [
                ("window", ArgSpec::choices(&CHART_WINDOWS)),
                ("play", ArgSpec::of(ArgType::Boolean)),
            ],
            &[],
        )
    }
}

struct OpenDiscoverChartsTool;

impl Tool for OpenDiscoverChartsTool {
    fn name(&self) -> &'static str {
        "open_discover_charts"
    }

    fn description(&self) -> &'static str {
        "Open Discover top charts, optionally pick a window (24h, 7d, 30d) and start playing."
    }

    fn args(&self) -> ArgsSchema {
        OpenDiscoverChartsArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &[
            "voice.ui_answer",
            "ui.discover_charts_window",
            "ui.discover_charts_play",
        ]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<OpenDiscoverChartsArgs>(raw)?;
        let answer = env.port.ui_ask(VoiceUiAsk::Navigate {
            to: "/discover".to_owned(),
            query: None,
            section: None,
        });
        match answer {
            Ok(VoiceUiAnswer::Ok) => {}
            Ok(VoiceUiAnswer::Fail { reason }) => return Ok(Some((fail(&reason), args))),
            Ok(_) => return Ok(Some((fail("no_page"), args))),
            Err(error) => return Ok(Some((fail(error.reason()), args))),
        }
        if let Some(window) = parsed.window {
            let _ = invoke(
                env.port,
                "ui.discover_charts_window",
                json!({ "window": window }),
            );
        }
        if parsed.play.unwrap_or(true) {
            let _ = env.port.wait_slice("ui.discover_charts", &|v| {
                !v.get("loading").and_then(Value::as_bool).unwrap_or(true)
            });
            let _ = invoke(env.port, "ui.discover_charts_play", json!({ "index": 0 }));
        }
        Ok(Some((tool_ok(ok()), args)))
    }
}

struct OpenTagShopTool;

impl Tool for OpenTagShopTool {
    fn name(&self) -> &'static str {
        "open_tag_shop"
    }

    fn description(&self) -> &'static str {
        "Open the cosmetic tag shop on the STAR page."
    }

    fn args(&self) -> ArgsSchema {
        EmptyArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["voice.ui_answer"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (_, args) = parse_args::<EmptyArgs>(raw)?;
        let answer = env.port.ui_ask(VoiceUiAsk::Navigate {
            to: "/star?tab=tags".to_owned(),
            query: None,
            section: None,
        });
        match answer {
            Ok(VoiceUiAnswer::Ok) => Ok(Some((tool_ok(ok()), args))),
            Ok(VoiceUiAnswer::Fail { reason }) => Ok(Some((fail(&reason), args))),
            Ok(_) => Ok(Some((fail("no_page"), args))),
            Err(error) => Ok(Some((fail(error.reason()), args))),
        }
    }
}

pub fn tools() -> Vec<Arc<dyn Tool>> {
    vec![Arc::new(OpenDiscoverChartsTool), Arc::new(OpenTagShopTool)]
}
