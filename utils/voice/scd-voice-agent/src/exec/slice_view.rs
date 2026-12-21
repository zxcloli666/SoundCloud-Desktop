use serde_json::Value;

use super::view::{Playing, Repeat, RoomView, SleepView, View};
use crate::tools::pages::page_name;

const UP_NEXT_LIMIT: usize = 5;

pub fn page_of(slice: Option<&Value>) -> String {
    let Some(slice) = slice else {
        return String::new();
    };
    if let Some(page) = slice.get("page").and_then(Value::as_str)
        && !page.is_empty()
    {
        return page.to_owned();
    }
    slice
        .get("pathname")
        .and_then(Value::as_str)
        .filter(|path| !path.is_empty())
        .map(page_name)
        .unwrap_or_default()
        .to_owned()
}

pub fn sleep_of(slice: Option<&Value>) -> Option<SleepView> {
    let slice = slice?;
    match slice.get("kind").and_then(Value::as_str)? {
        "track" => Some(SleepView::TrackEnd),
        "time" => slice
            .get("ends_at")
            .and_then(Value::as_i64)
            .map(SleepView::EndsAt),
        _ => None,
    }
}

pub fn effect_of(slice: Option<&Value>) -> Option<String> {
    let slice = slice?;
    if !slice
        .get("enabled")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return None;
    }
    let preset = slice.get("preset").and_then(Value::as_str)?;
    if preset == "off" {
        return None;
    }
    let name = match preset {
        "slowed_reverb" => "slowed_reverb",
        "sped_up" => "sped_up",
        "eight_d" => "eight_d",
        "bass" => "bass",
        _ => "custom",
    };
    Some(name.to_owned())
}

pub fn room_of(slice: Option<&Value>) -> Option<RoomView> {
    let slice = slice?;
    let code = slice
        .get("code")
        .and_then(Value::as_str)
        .filter(|code| !code.is_empty())?
        .to_owned();
    let host = slice.get("role").and_then(Value::as_str) == Some("host");
    let open = slice
        .get("public")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let listeners = slice
        .get("members")
        .and_then(Value::as_array)
        .map(|members| {
            members
                .iter()
                .filter(|member| {
                    member
                        .get("online")
                        .and_then(Value::as_bool)
                        .unwrap_or(false)
                        && member.get("role").and_then(Value::as_str) != Some("host")
                })
                .count()
        })
        .unwrap_or(0);
    Some(RoomView {
        host,
        code,
        listeners,
        open,
    })
}

pub fn track_from_slice(urn: &str, value: Option<&Value>) -> Playing {
    let Some(track) = value else {
        return Playing {
            urn: urn.to_owned(),
            ..Playing::default()
        };
    };
    Playing {
        urn: track
            .get("urn")
            .and_then(Value::as_str)
            .unwrap_or(urn)
            .to_owned(),
        title: track
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        artist: track
            .get("user")
            .and_then(|u| u.get("username"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        duration: track.get("duration").and_then(Value::as_f64).unwrap_or(0.0) / 1000.0,
    }
}

pub fn up_next_from_slices(read: impl Fn(&str) -> Option<Value>, limit: usize) -> Vec<Playing> {
    let Some(queue) = read("player.queue") else {
        return Vec::new();
    };
    let tracks = queue
        .get("tracks")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let start = queue
        .get("index")
        .and_then(Value::as_u64)
        .map_or(0, |index| index as usize + 1);
    tracks
        .iter()
        .skip(start)
        .take(limit)
        .filter_map(Value::as_str)
        .map(|urn| track_from_slice(urn, read(&format!("track:{urn}")).as_ref()))
        .collect()
}

pub fn view_from_slices(read: impl Fn(&str) -> Option<Value>) -> View {
    let now = read("player.now");
    let queue = read("player.queue");
    let clock = read("player.clock");
    let current_urn = now
        .as_ref()
        .and_then(|v| v.get("track"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let track = current_urn
        .as_deref()
        .map(|urn| track_from_slice(urn, read(&format!("track:{urn}")).as_ref()));
    let reaction = current_urn
        .as_deref()
        .and_then(|urn| read(&format!("reaction:{urn}")));
    let liked = reaction
        .as_ref()
        .and_then(|r| r.get("liked"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let disliked = reaction
        .as_ref()
        .and_then(|r| r.get("disliked"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let superliked = reaction
        .as_ref()
        .and_then(|r| r.get("superliked"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let queue_tracks = queue
        .as_ref()
        .and_then(|q| q.get("tracks"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let repeat = match queue
        .as_ref()
        .and_then(|q| q.get("repeat"))
        .and_then(Value::as_str)
    {
        Some("one") => Repeat::One,
        Some("all") => Repeat::All,
        _ => Repeat::Off,
    };
    let app_language = read("settings.core")
        .and_then(|s| s.get("language").and_then(Value::as_str).map(str::to_owned))
        .unwrap_or_else(|| "en".to_owned());
    View {
        track,
        queue: queue_tracks,
        up_next: up_next_from_slices(&read, UP_NEXT_LIMIT),
        position: clock
            .as_ref()
            .and_then(|c| c.get("pos"))
            .and_then(Value::as_f64)
            .unwrap_or(0.0),
        playing: now
            .as_ref()
            .and_then(|n| n.get("playing"))
            .and_then(Value::as_bool)
            .unwrap_or(false),
        volume: now
            .as_ref()
            .and_then(|n| n.get("volume"))
            .and_then(Value::as_u64)
            .unwrap_or(0) as u32,
        muted_volume: now
            .as_ref()
            .and_then(|n| n.get("muted_volume"))
            .and_then(Value::as_u64)
            .unwrap_or(0) as u32,
        rate: now
            .as_ref()
            .and_then(|n| n.get("rate"))
            .and_then(Value::as_f64)
            .unwrap_or(sc_player::RATE_DEFAULT),
        shuffle: queue
            .as_ref()
            .and_then(|q| q.get("shuffle"))
            .and_then(Value::as_bool)
            .unwrap_or(false),
        repeat,
        liked,
        disliked,
        superliked,
        sleep: sleep_of(read("player.sleep").as_ref()),
        effect: effect_of(read("sound.effects").as_ref()),
        room: room_of(read("rooms.state").as_ref()),
        app_language,
        page: page_of(read("ui.route").as_ref()),
    }
}
