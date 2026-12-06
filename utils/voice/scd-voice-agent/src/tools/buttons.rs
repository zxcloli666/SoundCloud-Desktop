use std::sync::Arc;

use scd_settings::{LayoutEntry, Zone};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

use super::args::{Args, EmptyArgs, parse_args};
use super::{Attempt, Tool, ToolEnv, fail, ok_with, tool_ok};
use crate::exec::port::invoke;

pub const BUTTON_PLACES: [&str; 2] = ["bar", "home"];
pub const BUTTON_ACTS: [&str; 3] = ["show", "hide", "move"];
pub const ZONES: [&str; 5] = ["title", "left", "before", "after", "right"];
pub const PLAYER_IDS: [&str; 15] = [
    "like",
    "dislike",
    "addToPlaylist",
    "album",
    "block",
    "quality",
    "more",
    "shuffle",
    "repeat",
    "together",
    "mic",
    "sound",
    "lyrics",
    "queue",
    "volume",
];

fn default_zone(id: &str) -> Zone {
    match id {
        "like" | "dislike" | "addToPlaylist" | "album" | "block" | "quality" | "more" => Zone::Left,
        "shuffle" => Zone::Before,
        "repeat" => Zone::After,
        _ => Zone::Right,
    }
}

fn default_hidden(id: &str) -> bool {
    matches!(
        id,
        "dislike" | "addToPlaylist" | "album" | "block" | "quality" | "mic"
    )
}

fn zone_name(zone: Zone) -> &'static str {
    match zone {
        Zone::Title => "title",
        Zone::Left => "left",
        Zone::Before => "before",
        Zone::After => "after",
        Zone::Right => "right",
    }
}

fn parse_zone(raw: &str) -> Option<Zone> {
    match raw {
        "title" => Some(Zone::Title),
        "left" => Some(Zone::Left),
        "before" => Some(Zone::Before),
        "after" => Some(Zone::After),
        "right" => Some(Zone::Right),
        _ => None,
    }
}

fn read_entries(env: &ToolEnv<'_>, scope: &str) -> Vec<LayoutEntry> {
    let saved = env
        .port
        .slice("settings.desktop")
        .and_then(|s| s.pointer(&format!("/layouts/{scope}")).cloned())
        .and_then(|v| serde_json::from_value::<Vec<LayoutEntry>>(v).ok())
        .unwrap_or_default();
    let mut out = Vec::with_capacity(PLAYER_IDS.len());
    for entry in saved {
        if PLAYER_IDS.contains(&entry.id.as_str())
            && out.iter().all(|seen: &LayoutEntry| seen.id != entry.id)
        {
            out.push(entry);
        }
    }
    for id in PLAYER_IDS {
        if out.iter().all(|entry| entry.id != id) {
            out.push(LayoutEntry {
                id: id.to_owned(),
                hidden: default_hidden(id),
                zone: Some(default_zone(id)),
            });
        }
    }
    out
}

fn placement_map(entries: &[LayoutEntry]) -> Value {
    let mut zones: Map<String, Value> = Map::new();
    let mut hidden: Vec<Value> = Vec::new();
    for z in ZONES {
        zones.insert(z.to_owned(), Value::Array(Vec::new()));
    }
    for entry in entries {
        if entry.hidden {
            hidden.push(Value::String(entry.id.clone()));
            continue;
        }
        let z = zone_name(entry.zone.unwrap_or_else(|| default_zone(&entry.id)));
        if let Some(Value::Array(list)) = zones.get_mut(z) {
            list.push(Value::String(entry.id.clone()));
        }
    }
    zones.insert("hidden".to_owned(), Value::Array(hidden));
    Value::Object(zones)
}

struct PlayerButtonsTool;

impl Tool for PlayerButtonsTool {
    fn name(&self) -> &'static str {
        "player_buttons"
    }

    fn description(&self) -> &'static str {
        "Read which player buttons are shown, hidden, and in which zone on the bottom bar and on the home player."
    }

    fn args(&self) -> ArgsSchema {
        EmptyArgs::schema()
    }

    fn returns(&self) -> bool {
        true
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (_, args) = parse_args::<EmptyArgs>(raw)?;
        let bar = placement_map(&read_entries(env, "player"));
        let home = placement_map(&read_entries(env, "deck"));
        Ok(Some((
            tool_ok(ok_with(json!({ "bar": bar, "home": home }))),
            args,
        )))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlayerButtonArgs {
    button: String,
    act: String,
    place: Option<String>,
    zone: Option<String>,
    position: Option<i64>,
}

impl Args for PlayerButtonArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [
                ("button", ArgSpec::choices(&PLAYER_IDS)),
                ("act", ArgSpec::choices(&BUTTON_ACTS)),
                ("place", ArgSpec::choices(&BUTTON_PLACES)),
                ("zone", ArgSpec::choices(&ZONES)),
                ("position", ArgSpec::of(ArgType::Integer)),
            ],
            &["button", "act"],
        )
    }
}

struct PlayerButtonTool;

impl Tool for PlayerButtonTool {
    fn name(&self) -> &'static str {
        "player_button"
    }

    fn description(&self) -> &'static str {
        "Show, hide, or move a player button on the bottom bar or home deck."
    }

    fn args(&self) -> ArgsSchema {
        PlayerButtonArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["settings.desktop_set_layout"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<PlayerButtonArgs>(raw)?;
        if !PLAYER_IDS.contains(&parsed.button.as_str()) {
            return Ok(Some((fail("no_button"), args)));
        }
        let place = parsed.place.as_deref().unwrap_or_else(|| {
            if env.port.view().page == "home" {
                "home"
            } else {
                "bar"
            }
        });
        let scope = if place == "home" { "deck" } else { "player" };
        if let Some(pos) = parsed.position
            && pos < 1
        {
            return Ok(Some((fail("bad_position"), args)));
        }
        let mut entries = read_entries(env, scope);
        let Some(pos_idx) = entries.iter().position(|e| e.id == parsed.button) else {
            return Ok(Some((fail("no_button"), args)));
        };
        let mut entry = entries.remove(pos_idx);
        let current_zone = entry.zone.unwrap_or_else(|| default_zone(&entry.id));
        let next_zone = match parsed.zone.as_deref() {
            Some(raw_zone) => {
                let Some(z) = parse_zone(raw_zone) else {
                    return Ok(Some((fail("bad_zone"), args)));
                };
                if scope == "player" && z == Zone::Title {
                    return Ok(Some((fail("bad_zone"), args)));
                }
                z
            }
            None => current_zone,
        };
        if parsed.act == "move" && parsed.zone.is_none() && parsed.position.is_none() {
            return Ok(Some((fail("no_zone"), args)));
        }
        entry.hidden = parsed.act == "hide";
        entry.zone = Some(next_zone);

        let target_index = if let Some(pos) = parsed.position {
            let mut count = 0usize;
            let mut insert_at = entries.len();
            for (idx, item) in entries.iter().enumerate() {
                if !item.hidden && item.zone.unwrap_or_else(|| default_zone(&item.id)) == next_zone
                {
                    count += 1;
                    if count == pos as usize {
                        insert_at = idx;
                        break;
                    }
                }
            }
            insert_at
        } else {
            pos_idx.min(entries.len())
        };
        entries.insert(target_index, entry.clone());

        if invoke(
            env.port,
            "settings.desktop_set_layout",
            json!({ "scope": scope, "entries": entries }),
        )
        .is_err()
        {
            return Ok(Some((fail("failed"), args)));
        }
        let mut out = json!({
            "place": place,
            "zone": zone_name(next_zone),
            "hidden": entry.hidden,
        });
        if let Some(pos) = parsed.position {
            out["position"] = json!(pos);
        }
        Ok(Some((tool_ok(ok_with(out)), args)))
    }
}

pub fn tools() -> Vec<Arc<dyn Tool>> {
    vec![Arc::new(PlayerButtonsTool), Arc::new(PlayerButtonTool)]
}
