use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Slice};
use sc_library::{Library, ListKey, ReactionValue};
use sc_lyrics::Lyrics;
use serde_json::Value;
use tokio::task::AbortHandle;

use super::build_hero::read_track_value;
use super::build_wave::{mobile_available, track_full_duration_ms};
use super::effects::{PendingEffects, PushInput, clear_all, push_slices, spawn_effects};
use super::types::{
    TrackHeroView, TrackLikeView, TrackLinerView, TrackLyricsTab, TrackLyricsView, TrackPlayView,
    TrackWaveformView,
};
use super::types_lists::{TrackCommentsView, TrackSimilarView, TrackSleeveView};
use super::watch::Dirty;
use crate::ui_collection::helpers::non_empty;
use crate::ui_library::layout::read_list;

pub struct TrackSlices {
    pub(crate) hero: Slice<TrackHeroView>,
    pub(crate) play: Slice<TrackPlayView>,
    pub(crate) like: Slice<TrackLikeView>,
    pub(crate) waveform: Slice<TrackWaveformView>,
    pub(crate) liner: Slice<TrackLinerView>,
    pub(crate) lyrics: Slice<TrackLyricsView>,
    pub(crate) similar: Slice<TrackSimilarView>,
    pub(crate) comments: Slice<TrackCommentsView>,
    pub(crate) sleeve: Slice<TrackSleeveView>,
}

#[derive(Default)]
struct State {
    urn: Option<String>,
    uploader_urn: Option<String>,
    lyrics_open: bool,
    lyrics_tab: TrackLyricsTab,
    lyrics_watched: Option<String>,
    opened: HashSet<ListKey>,
    checked: HashSet<String>,
    comment_likes_asked: HashSet<String>,
    moments_asked: HashSet<String>,
    waveform_for: Option<String>,
    waveform_bars: Vec<f32>,
    waveform_loading: bool,
    waveform_task: Option<AbortHandle>,
    reaction_values: Vec<ReactionValue>,
    reaction_values_loaded: bool,
    hover_task: Option<AbortHandle>,
}

#[derive(Clone)]
pub(crate) struct TrackController {
    state: Arc<Mutex<State>>,
    slices: Arc<Mutex<Option<TrackSlices>>>,
}

impl TrackController {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(State::default())),
            slices: Arc::new(Mutex::new(None)),
        }
    }

    pub(crate) fn attach(&self, slices: TrackSlices) {
        *self.slices.lock().unwrap_or_else(PoisonError::into_inner) = Some(slices);
    }

    pub(crate) fn mounted(&self) -> (Option<String>, Option<String>) {
        let g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        (g.urn.clone(), g.uploader_urn.clone())
    }

    pub(crate) fn current_urn(&self) -> Option<String> {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .urn
            .clone()
    }

    pub(crate) fn set_reaction_values(&self, vals: Vec<ReactionValue>) {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .reaction_values = vals;
    }

    pub(crate) fn set_waveform_task(&self, task: AbortHandle) {
        let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(prev) = g.waveform_task.replace(task) {
            prev.abort();
        }
    }

    pub(crate) fn finish_waveform(&self, urn: &str, bars: Vec<f32>) -> bool {
        let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if g.urn.as_deref() == Some(urn) {
            g.waveform_bars = bars;
            g.waveform_loading = false;
            true
        } else {
            false
        }
    }

    pub(crate) fn set_mount(&self, app: &App, urn: Option<String>) {
        let prev_lyrics = {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if g.urn == urn {
                return;
            }
            g.urn = urn;
            g.uploader_urn = None;
            g.lyrics_open = false;
            g.lyrics_tab = TrackLyricsTab::Lyrics;
            g.checked.clear();
            g.comment_likes_asked.clear();
            g.moments_asked.clear();
            g.waveform_for = None;
            g.waveform_bars.clear();
            g.waveform_loading = false;
            if let Some(t) = g.waveform_task.take() {
                t.abort();
            }
            if let Some(t) = g.hover_task.take() {
                t.abort();
            }
            g.lyrics_watched.take()
        };
        if let Some(old_urn) = prev_lyrics {
            let lyrics = app.state::<Lyrics>();
            lyrics.close(&old_urn);
            lyrics.follow_comments(false);
        }
    }

    pub(crate) fn set_lyrics_open(&self, app: &App, open: bool, tab: Option<TrackLyricsTab>) {
        let (urn, prev_watch, cur_tab) = {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            g.lyrics_open = open;
            if let Some(t) = tab {
                g.lyrics_tab = t;
            }
            let prev = if !open { g.lyrics_watched.take() } else { None };
            (g.urn.clone(), prev, g.lyrics_tab)
        };
        let lyrics = app.state::<Lyrics>();
        if let Some(old) = prev_watch {
            lyrics.close(&old);
            lyrics.follow_comments(false);
        }
        if open && let Some(u) = urn {
            let should_open = {
                let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
                if g.lyrics_watched.as_deref() != Some(u.as_str()) {
                    g.lyrics_watched = Some(u.clone());
                    true
                } else {
                    false
                }
            };
            if should_open {
                lyrics.open(&u);
            }
            lyrics.follow_comments(cur_tab == TrackLyricsTab::Comments);
        }
        self.sync(
            app,
            Dirty {
                lyrics: true,
                ..Default::default()
            },
        );
    }

    pub(crate) fn set_hover_task(&self, task: Option<AbortHandle>) {
        let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(prev) = g.hover_task.take() {
            prev.abort();
        }
        g.hover_task = task;
    }

    pub(crate) fn sync(&self, app: &App, dirty: Dirty) {
        let Some(urn) = self.current_urn() else {
            self.sync_opened(app.state::<Library>(), HashSet::new());
            self.clear_slices();
            return;
        };
        let store = app.store();
        let library = app.state::<Library>();

        let track_val = read_track_value(store, &urn);
        let uploader_urn = track_val
            .as_ref()
            .and_then(|v| non_empty(v.pointer("/user/urn").and_then(Value::as_str)));

        let mut desired = HashSet::from([
            ListKey::Track { urn: urn.clone() },
            ListKey::Comments { urn: urn.clone() },
            ListKey::TimedComments { urn: urn.clone() },
            ListKey::Favoriters { urn: urn.clone() },
            ListKey::Related {
                urn: urn.clone(),
                limit: 10,
            },
            ListKey::SimilarWave { urn: urn.clone() },
            ListKey::PlaylistsWith { urn: urn.clone() },
        ]);
        if let Some(u_urn) = &uploader_urn {
            desired.insert(ListKey::User { urn: u_urn.clone() });
        }

        let effects = {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            g.uploader_urn = uploader_urn;
            let check = g.checked.insert(urn.clone());
            let waveform = track_val.is_some() && g.waveform_for.as_deref() != Some(urn.as_str());
            if waveform {
                g.waveform_for = Some(urn.clone());
                g.waveform_loading = true;
            }
            let reaction_values = !g.reaction_values_loaded && mobile_available(store);
            if reaction_values {
                g.reaction_values_loaded = true;
            }
            let dur = track_full_duration_ms(store, &urn);
            let moments_dur =
                (dur > 0 && mobile_available(store) && g.moments_asked.insert(urn.clone()))
                    .then_some(dur);
            let mut comment_likes = Vec::new();
            if mobile_available(store) {
                for c_urn in read_list(store, &ListKey::Comments { urn: urn.clone() }).items {
                    if !c_urn.starts_with("pending:comment:")
                        && g.comment_likes_asked.insert(c_urn.clone())
                    {
                        comment_likes.push(c_urn);
                    }
                }
            }
            PendingEffects {
                check,
                waveform,
                reaction_values,
                moments_dur,
                comment_likes,
            }
        };

        self.sync_opened(library, desired);
        spawn_effects(self, app, &urn, effects);
        self.push_dirty(app, &urn, dirty);
    }

    fn sync_opened(&self, library: &Library, desired: HashSet<ListKey>) {
        let (to_open, to_close) = {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let open: Vec<ListKey> = desired.difference(&g.opened).cloned().collect();
            let close: Vec<ListKey> = g.opened.difference(&desired).cloned().collect();
            g.opened = desired;
            (open, close)
        };
        for key in to_open {
            library.open(key);
        }
        for key in to_close {
            library.close(&key);
        }
    }

    fn clear_slices(&self) {
        let slices = self.slices.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(s) = slices.as_ref() {
            clear_all(s);
        }
    }

    fn push_dirty(&self, app: &App, urn: &str, dirty: Dirty) {
        let slices = self.slices.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(s) = slices.as_ref() else {
            return;
        };
        let input = {
            let g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            PushInput {
                bars: g.waveform_bars.clone(),
                bars_loading: g.waveform_loading,
                reaction_values: g.reaction_values.clone(),
                lyrics_open: g.lyrics_open,
                lyrics_tab: g.lyrics_tab,
            }
        };
        push_slices(s, app.store(), urn, dirty, &input);
    }
}
