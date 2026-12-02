use chrono::{DateTime, Datelike, Local, Timelike, Weekday};
use serde::Serialize;
use serde_json::{Map, Value, json};
use voice_engine::{CommandEvent, EntityEvent};

use crate::exec::view::Repeat;

pub const QUEUE_TAIL: usize = 5;
pub const CANDIDATES_MAX: usize = 5;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Brief {
    pub title: String,
    pub artist: String,
}

#[derive(Debug, Clone)]
pub struct ContextInput {
    pub track: Option<Brief>,
    pub liked: bool,
    pub position: f64,
    pub duration: f64,
    pub playing: bool,
    pub volume: u32,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub next: Vec<Brief>,
    pub candidates: Vec<EntityEvent>,
    pub page: String,
    pub time: String,
    pub weekday: &'static str,
    pub app_language: String,
    pub talking: bool,
}

pub fn candidates_of(cmd: &CommandEvent) -> Vec<EntityEvent> {
    cmd.candidates
        .iter()
        .take(CANDIDATES_MAX)
        .cloned()
        .collect()
}

pub fn weekday_name(weekday: Weekday) -> &'static str {
    match weekday {
        Weekday::Sun => "Sunday",
        Weekday::Mon => "Monday",
        Weekday::Tue => "Tuesday",
        Weekday::Wed => "Wednesday",
        Weekday::Thu => "Thursday",
        Weekday::Fri => "Friday",
        Weekday::Sat => "Saturday",
    }
}

pub fn local_clock(now_ms: i64) -> (String, &'static str) {
    let dt = DateTime::from_timestamp_millis(now_ms)
        .unwrap_or(DateTime::UNIX_EPOCH)
        .with_timezone(&Local);
    let time = format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        dt.year(),
        dt.month(),
        dt.day(),
        dt.hour(),
        dt.minute()
    );
    (time, weekday_name(dt.weekday()))
}

fn entity_ref(entity: &EntityEvent) -> Value {
    json!({
        "kind": entity.kind,
        "name": entity.name,
        "artist": entity.artist,
        "popularity": entity.popularity,
        "id": entity.id,
    })
}

pub fn build_context(input: ContextInput) -> Map<String, Value> {
    let mut map = Map::new();
    let now_playing = input.track.map(|track| {
        json!({
            "title": track.title,
            "artist": track.artist,
            "liked": input.liked,
            "position": input.position.round() as i64,
            "duration": input.duration.round() as i64,
        })
    });
    map.insert("now_playing".into(), now_playing.unwrap_or(Value::Null));
    map.insert("playing".into(), json!(input.playing));
    map.insert("volume".into(), json!(input.volume));
    map.insert("shuffle".into(), json!(input.shuffle));
    map.insert("repeat".into(), json!(input.repeat.name()));
    let queue_next: Vec<Brief> = input.next.into_iter().take(QUEUE_TAIL).collect();
    map.insert(
        "queue_next".into(),
        serde_json::to_value(queue_next).unwrap_or_else(|_| json!([])),
    );
    map.insert("page".into(), json!(input.page));
    map.insert("time".into(), json!(input.time));
    map.insert("weekday".into(), json!(input.weekday));
    map.insert("app_language".into(), json!(input.app_language));
    if input.talking {
        map.insert("talk_mode".into(), json!(true));
    }
    let candidates: Vec<Value> = input
        .candidates
        .iter()
        .take(CANDIDATES_MAX)
        .map(entity_ref)
        .collect();
    if !candidates.is_empty() {
        map.insert("candidates".into(), Value::Array(candidates));
    }
    map
}
