use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Value, json};
use voice_chat::{ArgSpec, ArgsSchema};

use super::args::{Args, parse_args};
use super::{Attempt, Tool, ToolEnv, fail, ok, tool_ok};
use crate::exec::port::invoke;

const STATIONS: [&str; 7] = [
    "wave",
    "same_vibe",
    "deep_cuts",
    "adjacent",
    "top_artists",
    "fresh_drops",
    "discover",
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StationArgs {
    station: String,
}

impl Args for StationArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [("station", ArgSpec::choices(&STATIONS[1..]))],
            &["station"],
        )
    }
}

fn first_track(view: &Value, cluster: &str) -> Option<String> {
    let clusters = view.get("page")?.get("clusters")?.as_array()?;
    clusters
        .iter()
        .find(|entry| entry.get("id").and_then(Value::as_str) == Some(cluster))?
        .get("tracks")?
        .as_array()?
        .first()?
        .as_str()
        .map(str::to_owned)
}

struct PlayStationTool;

impl Tool for PlayStationTool {
    fn name(&self) -> &'static str {
        "play_station"
    }

    fn description(&self) -> &'static str {
        "Play one station of the personal wave: same_vibe is close to what the user listens to now, deep_cuts goes deeper into lesser known tracks, adjacent is neighbouring artists, top_artists is the favourite artists, fresh_drops is new releases, discover is new music to explore. The endless wave itself is play_wave."
    }

    fn args(&self) -> ArgsSchema {
        StationArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &[
            "library.home_station",
            "library.play_cluster",
            "library.open",
            "library.close",
        ]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<StationArgs>(raw)?;
        let cluster = parsed.station.as_str();
        let key = json!({ "list": "home_wave" });
        let Some(slice_key) = invoke(env.port, "library.open", json!({ "key": key }))
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
        else {
            return Ok(Some((fail("empty"), args)));
        };
        let view = env.port.wait_slice(&slice_key, &|value| {
            let loading = value
                .get("loading")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            let has_page = value.get("page").is_some_and(|p| !p.is_null());
            let has_err = value.get("error").is_some_and(|e| !e.is_null());
            !loading && (has_page || has_err)
        });
        let start = view.as_ref().and_then(|v| first_track(v, cluster));
        let played = if let Some(start) = start {
            let _ = invoke(
                env.port,
                "library.home_station",
                json!({ "station": cluster }),
            );
            matches!(
                invoke(
                    env.port,
                    "library.play_cluster",
                    json!({ "key": key, "cluster": cluster, "start": start }),
                ),
                Ok(Value::Bool(true))
            )
        } else {
            false
        };
        let _ = invoke(env.port, "library.close", json!({ "key": key }));
        let run = if played { tool_ok(ok()) } else { fail("empty") };
        Ok(Some((run, args)))
    }
}

struct RefreshStationTool;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RefreshArgs {
    station: String,
}

impl Args for RefreshArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object([("station", ArgSpec::choices(&STATIONS))], &["station"])
    }
}

impl Tool for RefreshStationTool {
    fn name(&self) -> &'static str {
        "refresh_station"
    }

    fn description(&self) -> &'static str {
        "Refresh recommendations in a home station without starting playback. Use wave for the personal wave."
    }

    fn args(&self) -> ArgsSchema {
        RefreshArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["ui.home_refresh_station"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<RefreshArgs>(raw)?;
        let result = invoke(
            env.port,
            "ui.home_refresh_station",
            json!({"station":parsed.station}),
        );
        let run = if matches!(result, Ok(Value::Bool(true))) {
            tool_ok(ok())
        } else {
            fail("unavailable")
        };
        Ok(Some((run, args)))
    }
}

pub fn tools() -> Vec<Arc<dyn Tool>> {
    vec![Arc::new(PlayStationTool), Arc::new(RefreshStationTool)]
}
