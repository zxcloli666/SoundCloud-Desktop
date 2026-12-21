use serde::Deserialize;
use serde_json::{Map, Value, json};
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

use super::args::{Args, parse_args};
use super::list_read::load_list_items;
use super::{Attempt, Tool, ToolEnv, ToolRun, fail, ok, ok_with, tool_ok};
use crate::exec::port::invoke;

pub const PLACES: [&str; 2] = ["start", "end"];
const LOCAL_PREFIX: &str = "local:tracks:";
const PLAYLISTS_CAP: usize = 500;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AddToPlaylistArgs {
    playlist: Option<String>,
    place: Option<String>,
}

impl Args for AddToPlaylistArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [
                ("playlist", ArgSpec::of(ArgType::String)),
                ("place", ArgSpec::choices(&PLACES)),
            ],
            &[],
        )
    }
}

struct PlaylistEntry {
    urn: String,
    title: String,
}

fn search_key(text: &str) -> String {
    let lowered = text.to_lowercase().replace('ı', "i");
    let stripped: String = lowered
        .nfkd()
        .filter(|ch| !is_combining_mark(*ch))
        .collect();
    stripped.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn pick_by_title<'a>(playlists: &'a [PlaylistEntry], name: &str) -> Option<&'a PlaylistEntry> {
    let wanted = search_key(name);
    let terms: Vec<&str> = wanted.split(' ').filter(|term| !term.is_empty()).collect();
    if terms.is_empty() {
        return None;
    }
    playlists
        .iter()
        .find(|playlist| search_key(&playlist.title) == wanted)
        .or_else(|| {
            playlists
                .iter()
                .find(|playlist| search_key(&playlist.title).starts_with(&wanted))
        })
        .or_else(|| {
            playlists.iter().find(|playlist| {
                let haystack = search_key(&playlist.title);
                terms.iter().all(|term| haystack.contains(term))
            })
        })
}

pub(super) struct AddToPlaylistTool;

impl Tool for AddToPlaylistTool {
    fn name(&self) -> &'static str {
        "add_to_playlist"
    }

    fn description(&self) -> &'static str {
        "Add the current track to a playlist of the user. playlist is the name the user said; without it the picker opens and the user chooses. place puts the track at the start or the end of the playlist, pass it only when the user said where."
    }

    fn args(&self) -> ArgsSchema {
        AddToPlaylistArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &[
            "library.playlist_add",
            "library.open",
            "library.more",
            "library.close",
            "settings.patch",
        ]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<AddToPlaylistArgs>(raw)?;
        let Some(track_urn) = env.port.view().urn().map(str::to_owned) else {
            return Ok(Some((fail("nothing_playing"), args)));
        };
        if track_urn.starts_with(LOCAL_PREFIX) {
            return Ok(Some((fail("local_track"), args)));
        }
        let Some(name) = parsed.playlist.filter(|name| !name.trim().is_empty()) else {
            if let Some(place) = parsed.place
                && invoke(
                    env.port,
                    "settings.patch",
                    json!({ "playlist_place": place }),
                )
                .is_err()
            {
                return Ok(Some((fail("failed"), args)));
            }
            return Ok(Some((tool_ok(ok()), args)));
        };
        let key = json!({ "list": "my_playlists" });
        let Some(urns) = load_list_items(env.port, key.clone(), PLAYLISTS_CAP) else {
            let _ = invoke(env.port, "library.close", json!({ "key": key }));
            return Ok(Some((fail("failed"), args)));
        };
        let playlists: Vec<PlaylistEntry> = urns
            .into_iter()
            .filter_map(|urn| {
                let title = env
                    .port
                    .slice(&format!("playlist:{urn}"))?
                    .get("title")?
                    .as_str()?
                    .to_owned();
                Some(PlaylistEntry { urn, title })
            })
            .collect();
        let _ = invoke(env.port, "library.close", json!({ "key": key }));
        let Some(playlist) = pick_by_title(&playlists, &name) else {
            return Ok(Some((fail("not_found"), args)));
        };
        let mut payload = Map::new();
        payload.insert("playlist".into(), json!(playlist.urn));
        payload.insert("track".into(), json!(track_urn));
        if let Some(place) = parsed.place {
            payload.insert("place".into(), json!(place));
        }
        if invoke(env.port, "library.playlist_add", Value::Object(payload)).is_err() {
            return Ok(Some((fail("failed"), args)));
        }
        Ok(Some((
            ToolRun {
                result: ok_with(json!({ "added": playlist.title })),
                intent: None,
                kind: None,
                text: Some(playlist.title.clone()),
            },
            args,
        )))
    }
}
