use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::types::VoiceLanguage;

pub const WAKE_WINDOW_MS: i64 = 24 * 60 * 60 * 1000;
const HOUR_MS: i64 = 3_600_000;
const HOURS: usize = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WakeMark {
    pub at: i64,
    pub ok: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, TS)]
pub struct VoiceWakeHour {
    pub ok: u32,
    pub bad: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceWake {
    pub names: Vec<String>,
    pub false_today: u32,
    pub hours: Vec<VoiceWakeHour>,
}

pub fn display_names(language: VoiceLanguage, voice: &str) -> Vec<String> {
    let common = match language {
        VoiceLanguage::Ru => "Саунд",
        VoiceLanguage::En => "Sound",
    };
    let own: &[&str] = match (voice, language) {
        ("loli", VoiceLanguage::Ru) => &["Лоля"],
        ("loli", VoiceLanguage::En) => &["Loli"],
        ("moriarty", VoiceLanguage::Ru) => &["Мори", "Мориарти"],
        ("moriarty", VoiceLanguage::En) => &["Mori", "Moriarty"],
        _ => &[],
    };
    let mut names = Vec::with_capacity(1 + own.len());
    names.push(common.to_owned());
    names.extend(own.iter().map(|name| (*name).to_owned()));
    names
}

pub fn prune(marks: &mut Vec<WakeMark>, now: i64) {
    marks.retain(|mark| now - mark.at < WAKE_WINDOW_MS);
}

pub fn view_with_names(marks: &[WakeMark], now: i64, names: Vec<String>) -> VoiceWake {
    let mut hours = vec![VoiceWakeHour::default(); HOURS];
    let mut false_today = 0;
    for mark in marks {
        let age = now - mark.at;
        if !mark.ok && age < WAKE_WINDOW_MS {
            false_today += 1;
        }
        if !(0..WAKE_WINDOW_MS).contains(&age) {
            continue;
        }
        let bin = &mut hours[HOURS - 1 - (age / HOUR_MS) as usize];
        if mark.ok {
            bin.ok += 1;
        } else {
            bin.bad += 1;
        }
    }
    VoiceWake {
        names,
        false_today,
        hours,
    }
}

pub fn marks_from_legacy(raw: &Value, now: i64) -> Vec<WakeMark> {
    let mut marks: Vec<WakeMark> = raw
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| serde_json::from_value(item.clone()).ok())
        .collect();
    prune(&mut marks, now);
    marks
}
