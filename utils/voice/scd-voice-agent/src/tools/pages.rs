use std::sync::Arc;

use serde::Deserialize;
use serde_json::Value;
use voice_chat::{ArgSpec, ArgType, ArgsSchema};

use super::args::{Args, parse_args};
use super::{Attempt, Tool, ToolEnv, fail, ok, tool_ok};
use crate::ui_port::{VoiceUiAnswer, VoiceUiAsk};

pub const PAGES: [&str; 18] = [
    "home",
    "search",
    "library",
    "releases",
    "likes",
    "playlists",
    "following",
    "history",
    "stats",
    "dislikes",
    "superlikes",
    "discover",
    "recap",
    "settings",
    "chats",
    "current_track",
    "current_artist",
    "current_album",
];

pub const SETTINGS_SECTIONS: [&str; 13] = [
    "general",
    "appearance",
    "audio",
    "voice",
    "network",
    "integrations",
    "chats",
    "storage",
    "video",
    "css",
    "account",
    "advanced",
    "about",
];

const STATIC_ROUTES: [(&str, &str); 14] = [
    ("home", "/home"),
    ("search", "/search"),
    ("library", "/library"),
    ("releases", "/library/releases"),
    ("likes", "/library/likes"),
    ("playlists", "/library/playlists"),
    ("following", "/library/following"),
    ("history", "/library/history"),
    ("stats", "/library/stats"),
    ("dislikes", "/library/dislikes"),
    ("superlikes", "/library/superlikes"),
    ("discover", "/discover"),
    ("recap", "/recap"),
    ("chats", "/chats"),
];

pub fn page_name(path: &str) -> &'static str {
    let trimmed = path.trim_end_matches('/');
    let clean = if trimmed.is_empty() { "/" } else { trimmed };
    if let Some((name, _)) = STATIC_ROUTES.iter().find(|(_, route)| *route == clean) {
        return name;
    }
    match clean
        .trim_start_matches('/')
        .split('/')
        .next()
        .unwrap_or("")
    {
        "home" | "" => "home",
        "search" => "search",
        "library" => "library",
        "discover" => "discover",
        "settings" => "settings",
        "chats" => "chats",
        "track" => "track",
        "playlist" => "playlist",
        "album" => "album",
        "artist" | "user" => "artist",
        "offline" => "offline",
        "moments" => "moments",
        "star" => "star",
        "recap" => "recap",
        _ => "other",
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OpenPageArgs {
    page: String,
    query: Option<String>,
    section: Option<String>,
}

impl Args for OpenPageArgs {
    fn schema() -> ArgsSchema {
        ArgsSchema::object(
            [
                ("page", ArgSpec::choices(&PAGES)),
                ("query", ArgSpec::of(ArgType::String)),
                ("section", ArgSpec::choices(&SETTINGS_SECTIONS)),
            ],
            &["page"],
        )
    }
}

fn current_target(env: &ToolEnv<'_>, page: &str) -> Result<String, &'static str> {
    let Some(track) = env.port.view().track else {
        return Err("nothing_playing");
    };
    if page == "current_track" {
        return Ok(format!("/track/{}", encode_segment(&track.urn)));
    }
    let slice = env.port.slice(&format!("track:{}", track.urn));
    if page == "current_artist" {
        if let Some(id) = slice
            .as_ref()
            .and_then(|v| {
                v.pointer("/scd/artist/id")
                    .or_else(|| v.pointer("/user/urn"))
            })
            .and_then(value_id)
        {
            let prefix = if slice
                .as_ref()
                .and_then(|v| v.pointer("/scd/artist/id"))
                .is_some()
            {
                "/artist/"
            } else {
                "/user/"
            };
            return Ok(format!("{prefix}{}", encode_segment(&id)));
        }
        return Err("no_page");
    }
    if let Some(id) = slice
        .as_ref()
        .and_then(|v| v.pointer("/scd/album/id"))
        .and_then(value_id)
    {
        return Ok(format!("/album/{}", encode_segment(&id)));
    }
    Err("no_page")
}

fn value_id(value: &Value) -> Option<String> {
    match value {
        Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_owned()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

pub fn encode_segment(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for byte in raw.as_bytes() {
        let keep = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~');
        if keep {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{:02X}", byte));
        }
    }
    out
}

pub struct OpenPageTool;

impl Tool for OpenPageTool {
    fn name(&self) -> &'static str {
        "open_page"
    }

    fn description(&self) -> &'static str {
        "Open a page in the app: home, search (with optional query), library, releases, likes, playlists, following, history, stats, dislikes, superlikes, discover, recap, settings (with optional section), chats, current_track, current_artist, current_album."
    }

    fn args(&self) -> ArgsSchema {
        OpenPageArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["voice.ui_answer"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (parsed, args) = parse_args::<OpenPageArgs>(raw)?;
        let (to, query, section) = if parsed.page == "settings" {
            ("/settings".to_owned(), None, parsed.section)
        } else if matches!(
            parsed.page.as_str(),
            "current_track" | "current_artist" | "current_album"
        ) {
            match current_target(env, &parsed.page) {
                Ok(route) => (route, None, None),
                Err(reason) => return Ok(Some((fail(reason), args))),
            }
        } else if let Some((_, route)) = STATIC_ROUTES
            .iter()
            .find(|(name, _)| *name == parsed.page.as_str())
        {
            let query = (parsed.page == "search")
                .then_some(parsed.query)
                .flatten()
                .filter(|q| !q.trim().is_empty());
            ((*route).to_owned(), query, None)
        } else {
            return Ok(Some((fail("no_page"), args)));
        };

        let answer = env.port.ui_ask(VoiceUiAsk::Navigate { to, query, section });
        match answer {
            Ok(VoiceUiAnswer::Ok) => Ok(Some((tool_ok(ok()), args))),
            Ok(VoiceUiAnswer::Fail { reason }) => Ok(Some((fail(&reason), args))),
            Ok(_) => Ok(Some((fail("no_page"), args))),
            Err(error) => Ok(Some((fail(error.reason()), args))),
        }
    }
}

pub fn open_page_tool() -> Arc<dyn Tool> {
    Arc::new(OpenPageTool)
}
