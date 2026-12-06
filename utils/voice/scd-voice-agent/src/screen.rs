use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const TRACKS_SHOWN: usize = 20;
pub const CONTROLS_SHOWN: usize = 40;
pub const SAME_LABEL_SHOWN: usize = 2;
pub const LABEL_MAX: usize = 48;
pub const VALUE_MAX: usize = 40;
pub const TITLE_MAX: usize = 60;
pub const ARTIST_MAX: usize = 40;
pub const SCREEN_BYTES: usize = 5 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceScroll {
    Down,
    Up,
    Top,
    Bottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceItemKind {
    Track,
    Artist,
    Album,
    Playlist,
    User,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceControlRole {
    Button,
    Link,
    Tab,
    Switch,
    Checkbox,
    Option,
    Menuitem,
    Slider,
    Field,
    Select,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct VoiceScreenControl {
    #[serde(rename = "ref")]
    #[ts(rename = "ref")]
    pub target: String,
    pub role: VoiceControlRole,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub value: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub on: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub current: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct VoiceScreenRow {
    pub n: u32,
    pub title: String,
    pub artist: String,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub playing: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct VoiceDomScreen {
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub dialog: Option<String>,
    #[serde(default)]
    pub tracks: Vec<VoiceScreenRow>,
    #[serde(default)]
    pub controls: Vec<VoiceScreenControl>,
    #[serde(default)]
    pub more_below: bool,
}

impl VoiceDomScreen {
    pub fn with_page(self, page: String) -> VoiceScreen {
        let title = if self.title.trim().is_empty() {
            page.clone()
        } else {
            self.title
        };
        VoiceScreen {
            page,
            title,
            dialog: self.dialog,
            tracks: self.tracks,
            controls: self.controls,
            more_below: self.more_below,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct VoiceScreen {
    pub page: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub dialog: Option<String>,
    #[serde(default)]
    pub tracks: Vec<VoiceScreenRow>,
    #[serde(default)]
    pub controls: Vec<VoiceScreenControl>,
    #[serde(default)]
    pub more_below: bool,
}

pub fn clipped(text: &str, max: usize) -> String {
    let clean = collapse_spaces(text);
    let mut chars = clean.chars();
    let head: String = chars.by_ref().take(max).collect();
    if chars.next().is_none() {
        return head;
    }
    let keep = max.saturating_sub(1);
    let mut out: String = head.chars().take(keep).collect();
    let trimmed = out.trim_end().len();
    out.truncate(trimmed);
    out.push('…');
    out
}

fn collapse_spaces(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for word in text.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

pub fn trim_controls(controls: Vec<VoiceScreenControl>) -> Vec<VoiceScreenControl> {
    let mut counts: HashMap<(VoiceControlRole, String), usize> = HashMap::new();
    let mut out = Vec::with_capacity(controls.len().min(CONTROLS_SHOWN));
    for mut control in controls {
        if out.len() >= CONTROLS_SHOWN {
            break;
        }
        control.label = clipped(&control.label, LABEL_MAX);
        if control.label.is_empty() {
            continue;
        }
        control.value = control
            .value
            .map(|value| clipped(&value, VALUE_MAX))
            .filter(|value| !value.is_empty());
        let key = (control.role, control.label.to_lowercase());
        let seen = counts.entry(key).or_insert(0);
        if *seen >= SAME_LABEL_SHOWN {
            continue;
        }
        *seen += 1;
        out.push(control);
    }
    out
}

pub fn trim_tracks(tracks: Vec<VoiceScreenRow>) -> Vec<VoiceScreenRow> {
    let mut out = Vec::with_capacity(tracks.len().min(TRACKS_SHOWN));
    for (idx, mut row) in tracks.into_iter().take(TRACKS_SHOWN).enumerate() {
        row.n = (idx + 1) as u32;
        row.title = clipped(&row.title, TITLE_MAX);
        row.artist = clipped(&row.artist, ARTIST_MAX);
        out.push(row);
    }
    out
}

pub fn clamp_screen(mut screen: VoiceScreen, max_bytes: usize) -> VoiceScreen {
    screen.title = clipped(&screen.title, TITLE_MAX);
    screen.dialog = screen
        .dialog
        .map(|dialog| clipped(&dialog, LABEL_MAX))
        .filter(|dialog| !dialog.is_empty());
    screen.tracks = trim_tracks(screen.tracks);
    screen.controls = trim_controls(screen.controls);
    fit_bytes(screen, max_bytes)
}

fn fit_bytes(mut screen: VoiceScreen, max_bytes: usize) -> VoiceScreen {
    while json_bytes(&screen) > max_bytes {
        if screen.controls.len() >= screen.tracks.len() && !screen.controls.is_empty() {
            screen.controls.pop();
        } else if !screen.tracks.is_empty() {
            screen.tracks.pop();
        } else {
            break;
        }
    }
    screen
}

fn json_bytes(screen: &VoiceScreen) -> usize {
    serde_json::to_vec(screen).map_or(0, |buf| buf.len())
}
