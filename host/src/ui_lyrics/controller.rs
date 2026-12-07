use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Slice, Store};
use sc_lyrics::Lyrics;
use serde_json::Value;

use super::editor::LyricsEditorController;
use super::types::{LYRICS_SPLIT_DEFAULT, LyricsPanelTab, LyricsPanelView, clamp_split};
use crate::ui_collection::helpers::set_if_changed;
use crate::ui_shell::UI_SHELL_KEY;
use crate::ui_track::TrackController;

const PLAYER_NOW_KEY: &str = "player.now";
const LOCAL_PREFIX: &str = "local:track:";

struct State {
    tab: LyricsPanelTab,
    right_panel_open: bool,
    split_ratio: f64,
    watched_urn: Option<String>,
    wants_comments: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tab: LyricsPanelTab::Lyrics,
            right_panel_open: true,
            split_ratio: LYRICS_SPLIT_DEFAULT,
            watched_urn: None,
            wants_comments: false,
        }
    }
}

#[derive(Clone)]
pub(crate) struct LyricsPanelController {
    state: Arc<Mutex<State>>,
    slice: Arc<Mutex<Option<Slice<LyricsPanelView>>>>,
}

impl LyricsPanelController {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(State::default())),
            slice: Arc::new(Mutex::new(None)),
        }
    }

    pub(crate) fn attach(&self, slice: Slice<LyricsPanelView>) {
        *self.slice.lock().unwrap_or_else(PoisonError::into_inner) = Some(slice);
    }

    pub(crate) fn wants_comments(&self) -> bool {
        self.lock().wants_comments
    }

    pub(crate) fn open_panel(
        &self,
        app: &App,
        tab: Option<LyricsPanelTab>,
        right_panel_open: Option<bool>,
    ) -> LyricsPanelView {
        {
            let mut g = self.lock();
            if let Some(next_tab) = tab {
                g.tab = next_tab;
            }
            if let Some(next_right) = right_panel_open {
                g.right_panel_open = next_right;
            }
        }
        crate::ui_shell::set_lyrics_open_state(app, true);
        self.sync(app)
    }

    pub(crate) fn set_tab(&self, app: &App, tab: LyricsPanelTab) -> LyricsPanelView {
        {
            let mut g = self.lock();
            g.tab = tab;
            g.right_panel_open = true;
        }
        self.sync(app)
    }

    pub(crate) fn set_right_open(&self, app: &App, open: bool) -> LyricsPanelView {
        {
            self.lock().right_panel_open = open;
        }
        self.sync(app)
    }

    pub(crate) fn toggle_right(&self, app: &App) -> LyricsPanelView {
        {
            let mut g = self.lock();
            g.right_panel_open = !g.right_panel_open;
        }
        self.sync(app)
    }

    pub(crate) fn set_split(&self, app: &App, ratio: f64) -> LyricsPanelView {
        {
            self.lock().split_ratio = clamp_split(ratio);
        }
        self.sync(app)
    }

    pub(crate) fn sync(&self, app: &App) -> LyricsPanelView {
        let store = app.store();
        let shell_open = read_shell_lyrics_open(store);
        let urn = read_now_urn(store);
        let is_local = urn.as_deref().is_some_and(|u| u.starts_with(LOCAL_PREFIX));
        let open = shell_open && urn.is_some();

        let cover_box_opacity = read_cover_box_opacity(store);

        let (view, to_close, to_open) = {
            let mut g = self.lock();
            let desired_watch = (open && !is_local).then(|| urn.clone()).flatten();
            let (close, open_next) = if g.watched_urn != desired_watch {
                let prev = g.watched_urn.take();
                g.watched_urn = desired_watch.clone();
                (prev, desired_watch)
            } else {
                (None, None)
            };
            g.wants_comments =
                open && !is_local && g.right_panel_open && g.tab == LyricsPanelTab::Comments;
            let lyrics_key = (!is_local)
                .then(|| urn.as_deref().map(|u| format!("{}{u}", sc_lyrics::FAMILY)))
                .flatten();
            let view = LyricsPanelView {
                open,
                tab: g.tab,
                right_panel_open: g.right_panel_open,
                split_ratio: g.split_ratio,
                cover_box_opacity,
                urn,
                lyrics_key,
                is_local,
            };
            (view, close, open_next)
        };

        let lyrics = app.state::<Lyrics>();
        if let Some(old_urn) = to_close {
            lyrics.close(&old_urn);
            app.state::<LyricsEditorController>()
                .close_for_urn(app, &old_urn);
        }
        if let Some(new_urn) = to_open {
            lyrics.open(&new_urn);
        }
        sync_follow_comments(app);

        if app.drawing()
            && let Some(slice) = self
                .slice
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .as_ref()
        {
            set_if_changed(slice, view.clone());
        }
        view
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub(crate) fn sync_follow_comments(app: &App) {
    let want = app.state::<LyricsPanelController>().wants_comments()
        || app.state::<TrackController>().wants_comments();
    app.state::<Lyrics>().follow_comments(want);
}

fn read_shell_lyrics_open(store: &Store) -> bool {
    store
        .get(UI_SHELL_KEY)
        .and_then(|s| s.value.get("lyricsOpen").and_then(Value::as_bool))
        .unwrap_or(false)
}

fn read_now_urn(store: &Store) -> Option<String> {
    let slice = store.get(PLAYER_NOW_KEY)?;
    slice
        .value
        .get("track")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
}

fn read_cover_box_opacity(store: &Store) -> f64 {
    let place_bg = store.get(sc_settings::SLICE_KEY).is_some_and(|s| {
        s.value
            .get("videoPlace")
            .and_then(Value::as_str)
            .is_some_and(|p| p == "background")
    });
    if !place_bg {
        return 1.0;
    }
    let setting = store
        .get(sc_settings::SLICE_KEY)
        .and_then(|s| s.value.get("videoCoverOpacity").and_then(Value::as_f64))
        .unwrap_or(1.0);
    let curtain = store
        .get(sc_video::NOW_KEY)
        .and_then(|s| {
            s.value
                .pointer("/curtain/coverOpacity")
                .and_then(Value::as_f64)
        })
        .unwrap_or(1.0);
    setting.min(curtain).clamp(0.0, 1.0)
}
