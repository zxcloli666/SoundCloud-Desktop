use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Slice};
use sc_player::Player;
use scd_lyrics_align::LyricsAlignHandle;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::ui_collection::helpers::set_if_changed;

pub const UI_LYRICS_SYNC_DIALOG_KEY: &str = "ui.lyrics_sync_dialog";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LyricsSyncDialogView {
    pub open: bool,
    pub urn: Option<String>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub pending_start_after_download: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LyricsSyncOpenArgs {
    pub urn: String,
}

#[derive(Default)]
struct Inner {
    view: LyricsSyncDialogView,
    slice: Option<Slice<LyricsSyncDialogView>>,
}

#[derive(Clone)]
pub(crate) struct LyricsSyncDialogController {
    state: Arc<Mutex<Inner>>,
}

impl LyricsSyncDialogController {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(Inner::default())),
        }
    }

    pub(crate) fn attach(&self, slice: Slice<LyricsSyncDialogView>) {
        self.lock().slice = Some(slice);
    }

    pub(crate) fn open(&self, app: &App, urn: String) -> LyricsSyncDialogView {
        let mut g = self.lock();
        g.view.open = true;
        g.view.urn = Some(urn);
        refresh_locked(&mut g, app);
        g.view.clone()
    }

    pub(crate) fn close(&self, app: &App) -> LyricsSyncDialogView {
        let mut g = self.lock();
        g.view.open = false;
        g.view.urn = None;
        g.view.title = None;
        g.view.artist = None;
        g.view.pending_start_after_download = false;
        push_locked(&g, app);
        g.view.clone()
    }

    pub(crate) fn close_if_open(&self, app: &App) -> bool {
        let mut g = self.lock();
        if !g.view.open {
            return false;
        }
        g.view.open = false;
        g.view.urn = None;
        g.view.title = None;
        g.view.artist = None;
        g.view.pending_start_after_download = false;
        push_locked(&g, app);
        true
    }

    pub(crate) fn sync(&self, app: &App) {
        let mut g = self.lock();
        if !g.view.open {
            push_locked(&g, app);
            return;
        }
        refresh_locked(&mut g, app);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn refresh_locked(g: &mut Inner, app: &App) {
    let Some(urn) = g.view.urn.as_deref() else {
        g.view.pending_start_after_download = false;
        push_locked(g, app);
        return;
    };
    let (title, artist) = read_track_meta(app, urn);
    g.view.title = title;
    g.view.artist = artist;
    g.view.pending_start_after_download = app
        .state::<LyricsAlignHandle>()
        .pending_auto_start_urn()
        .as_deref()
        == Some(urn);
    push_locked(g, app);
}

fn push_locked(g: &Inner, app: &App) {
    if !app.drawing() {
        return;
    }
    if let Some(slice) = g.slice.as_ref() {
        set_if_changed(slice, g.view.clone());
    }
}

fn read_track_meta(app: &App, urn: &str) -> (Option<String>, Option<String>) {
    let store = app.store();
    if let Some(slice) = store.get("ui.player_track")
        && slice.value.get("urn").and_then(Value::as_str) == Some(urn)
    {
        let title = non_empty(slice.value.get("title").and_then(Value::as_str));
        let artist = non_empty(slice.value.get("artist").and_then(Value::as_str));
        if title.is_some() || artist.is_some() {
            return (title, artist);
        }
    }
    if let Some(slice) = store.get("ui.track_hero")
        && slice.value.get("urn").and_then(Value::as_str) == Some(urn)
    {
        let title = non_empty(slice.value.get("title").and_then(Value::as_str));
        let artist = non_empty(slice.value.get("artist").and_then(Value::as_str));
        if title.is_some() || artist.is_some() {
            return (title, artist);
        }
    }
    let key = format!("track:{urn}");
    if let Some(slice) = store.get(&key) {
        let title = non_empty(
            slice
                .value
                .pointer("/display/title")
                .and_then(Value::as_str),
        )
        .or_else(|| non_empty(slice.value.get("title").and_then(Value::as_str)));
        let artist = non_empty(
            slice
                .value
                .pointer("/display/artist_line")
                .and_then(Value::as_str),
        )
        .or_else(|| {
            non_empty(
                slice
                    .value
                    .pointer("/user/username")
                    .and_then(Value::as_str),
            )
        });
        if title.is_some() || artist.is_some() {
            return (title, artist);
        }
    }
    let local_key = format!("local_track:{urn}");
    if let Some(slice) = store.get(&local_key) {
        let title = non_empty(slice.value.pointer("/track/title").and_then(Value::as_str))
            .or_else(|| non_empty(slice.value.get("file_name").and_then(Value::as_str)));
        let artist = non_empty(slice.value.get("artist").and_then(Value::as_str)).or_else(|| {
            non_empty(
                slice
                    .value
                    .pointer("/track/user/username")
                    .and_then(Value::as_str),
            )
        });
        if title.is_some() || artist.is_some() {
            return (title, artist);
        }
    }
    let player = app.state::<Player>();
    if let Some(track) = player
        .current()
        .filter(|t| t.urn == urn)
        .or_else(|| player.tracks().into_iter().find(|t| t.urn == urn))
    {
        return (
            non_empty(Some(track.title.as_str())),
            non_empty(Some(track.user.username.as_str())),
        );
    }
    (None, None)
}

fn non_empty(v: Option<&str>) -> Option<String> {
    v.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}
