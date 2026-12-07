use std::sync::Arc;

use scd_settings::{LayoutEntry, LayoutScope, Zone, default_zone, resolve_scope, zone_ids};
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

fn parse_scope(scope: &str) -> LayoutScope {
    if scope == "deck" {
        LayoutScope::Deck
    } else {
        LayoutScope::Player
    }
}

fn read_entries(env: &ToolEnv<'_>, scope: LayoutScope) -> Vec<LayoutEntry> {
    let name = if scope == LayoutScope::Deck {
        "deck"
    } else {
        "player"
    };
    let saved = env
        .port
        .slice("settings.desktop")
        .and_then(|s| s.pointer(&format!("/layouts/{name}")).cloned())
        .and_then(|v| serde_json::from_value::<Vec<LayoutEntry>>(v).ok())
        .unwrap_or_default();
    resolve_scope(scope, &saved, true)
}

fn placement_map(scope: LayoutScope, entries: &[LayoutEntry]) -> Value {
    let placed = zone_ids(scope, entries, false);
    let hidden: Vec<Value> = entries
        .iter()
        .filter(|e| e.hidden)
        .map(|e| Value::String(e.id.clone()))
        .collect();
    let mut zones: Map<String, Value> = Map::new();
    for &z in scope.zones() {
        let list = match z {
            Zone::Title => &placed.title,
            Zone::Left => &placed.left,
            Zone::Before => &placed.before,
            Zone::After => &placed.after,
            Zone::Right => &placed.right,
        };
        zones.insert(
            z.as_str().to_owned(),
            Value::Array(list.iter().cloned().map(Value::String).collect()),
        );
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
        let bar = placement_map(LayoutScope::Player, &read_entries(env, LayoutScope::Player));
        let home = placement_map(LayoutScope::Deck, &read_entries(env, LayoutScope::Deck));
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
        let scope_name = if place == "home" { "deck" } else { "player" };
        let scope = parse_scope(scope_name);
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
        let current_zone = entry.zone.unwrap_or_else(|| default_zone(scope, &entry.id));
        let next_zone = match parsed.zone.as_deref() {
            Some(raw_zone) => {
                let Some(z) = Zone::parse(raw_zone) else {
                    return Ok(Some((fail("bad_zone"), args)));
                };
                if !scope.allows(z) {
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
                if !item.hidden
                    && item.zone.unwrap_or_else(|| default_zone(scope, &item.id)) == next_zone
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
            json!({ "scope": scope_name, "entries": entries }),
        )
        .is_err()
        {
            return Ok(Some((fail("failed"), args)));
        }
        let mut out = json!({
            "place": place,
            "zone": next_zone.as_str(),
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
