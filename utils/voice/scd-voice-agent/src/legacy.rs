use std::fmt;
use std::fs;
use std::path::Path;

use serde::de::{Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::history::{VoiceHistoryRow, rows_from_legacy};
use crate::normalize::merge_saved;
use crate::notes::notes_from_legacy;
use crate::types::VoiceConfig;
use crate::wake::{WakeMark, marks_from_legacy};

pub const READINGS_CAP: usize = 400;
const SAVED_VERSION: u32 = 2;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reading {
    pub name: String,
    pub said: String,
}

pub struct Imported {
    pub config: VoiceConfig,
    pub history: Vec<VoiceHistoryRow>,
    pub notes: Vec<String>,
    pub wake: Vec<WakeMark>,
    pub readings: Vec<Reading>,
}

#[derive(Default)]
struct Pairs(Vec<(String, String)>);

struct PairsVisitor;

impl<'de> Visitor<'de> for PairsVisitor {
    type Value = Pairs;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a map of readings")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Pairs, A::Error> {
        let mut pairs = Vec::new();
        while let Some((key, value)) = map.next_entry::<String, Value>()? {
            if let Value::String(said) = value {
                pairs.push((key, said));
            }
        }
        Ok(Pairs(pairs))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Pairs, A::Error> {
        while seq.next_element::<IgnoredAny>()?.is_some() {}
        Ok(Pairs::default())
    }

    fn visit_bool<E>(self, _: bool) -> Result<Pairs, E> {
        Ok(Pairs::default())
    }

    fn visit_i64<E>(self, _: i64) -> Result<Pairs, E> {
        Ok(Pairs::default())
    }

    fn visit_u64<E>(self, _: u64) -> Result<Pairs, E> {
        Ok(Pairs::default())
    }

    fn visit_f64<E>(self, _: f64) -> Result<Pairs, E> {
        Ok(Pairs::default())
    }

    fn visit_str<E>(self, _: &str) -> Result<Pairs, E> {
        Ok(Pairs::default())
    }

    fn visit_unit<E>(self) -> Result<Pairs, E> {
        Ok(Pairs::default())
    }
}

impl<'de> Deserialize<'de> for Pairs {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(PairsVisitor)
    }
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct State {
    config: Value,
    history: Value,
    notes: Value,
    wake_log: Value,
    readings: Pairs,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct File {
    state: State,
    version: u32,
}

pub fn import(path: &Path, defaults: &VoiceConfig, now: i64) -> Option<Imported> {
    let bytes = fs::read(path).ok()?;
    let file: File = match serde_json::from_slice(&bytes) {
        Ok(file) => file,
        Err(error) => {
            tracing::warn!(%error, "legacy voice file is broken, starting clean");
            return None;
        }
    };
    let state = file.state;
    let config = merge_saved(defaults, &with_chat(state.config, file.version));
    Some(Imported {
        config,
        history: rows_from_legacy(&state.history),
        notes: notes_from_legacy(&state.notes),
        wake: marks_from_legacy(&state.wake_log, now),
        readings: readings(state.readings),
    })
}

fn with_chat(mut config: Value, version: u32) -> Value {
    if version < SAVED_VERSION
        && let Some(object) = config.as_object_mut()
    {
        object.insert("llm".to_owned(), Value::Bool(true));
    }
    config
}

fn readings(pairs: Pairs) -> Vec<Reading> {
    let skip = pairs.0.len().saturating_sub(READINGS_CAP);
    pairs
        .0
        .into_iter()
        .skip(skip)
        .map(|(name, said)| Reading { name, said })
        .collect()
}
