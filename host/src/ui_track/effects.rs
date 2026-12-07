use std::collections::HashSet;

use sc_app::{App, Store};
use sc_library::{Library, ListKey, ReactionValue};
use sc_waveform::Waveform;

use super::build_comments::build_comments;
use super::build_hero::build_hero;
use super::build_liner::{build_like, build_liner, build_lyrics, build_play};
use super::build_lists::{build_similar, build_sleeve};
use super::build_wave::build_waveform;
use super::controller::{TrackController, TrackSlices};
use super::types::{
    TrackHeroView, TrackLikeView, TrackLinerView, TrackLyricsTab, TrackLyricsView, TrackPlayView,
    TrackWaveformView,
};
use super::types_lists::{TrackCommentsView, TrackSimilarView, TrackSleeveView};
use super::watch::Dirty;
use crate::ui_collection::helpers::set_if_changed;

const WAVE_BARS: usize = 96;

pub(crate) struct PushInput {
    pub bars: Vec<f32>,
    pub bars_loading: bool,
    pub reaction_values: Vec<ReactionValue>,
    pub lyrics_open: bool,
    pub lyrics_tab: TrackLyricsTab,
}

pub(crate) fn clear_all(s: &TrackSlices) {
    set_if_changed(&s.hero, TrackHeroView::default());
    set_if_changed(&s.play, TrackPlayView::default());
    set_if_changed(&s.like, TrackLikeView::default());
    set_if_changed(&s.waveform, TrackWaveformView::default());
    set_if_changed(&s.liner, TrackLinerView::default());
    set_if_changed(&s.lyrics, TrackLyricsView::default());
    set_if_changed(&s.similar, TrackSimilarView::default());
    set_if_changed(&s.comments, TrackCommentsView::default());
    set_if_changed(&s.sleeve, TrackSleeveView::default());
}

pub(crate) fn push_slices(
    s: &TrackSlices,
    store: &Store,
    urn: &str,
    dirty: Dirty,
    input: &PushInput,
) {
    if dirty.hero {
        set_if_changed(&s.hero, build_hero(store, urn));
    }
    if dirty.play {
        set_if_changed(&s.play, build_play(store, urn));
    }
    if dirty.like {
        set_if_changed(&s.like, build_like(store, urn));
    }
    if dirty.waveform {
        set_if_changed(
            &s.waveform,
            build_waveform(
                store,
                urn,
                &input.bars,
                input.bars_loading,
                &input.reaction_values,
            ),
        );
    }
    if dirty.liner {
        set_if_changed(&s.liner, build_liner(store, urn));
    }
    if dirty.lyrics {
        set_if_changed(
            &s.lyrics,
            build_lyrics(store, urn, input.lyrics_open, input.lyrics_tab),
        );
    }
    if dirty.similar {
        set_if_changed(&s.similar, build_similar(store, urn));
    }
    if dirty.comments {
        set_if_changed(&s.comments, build_comments(store, urn));
    }
    if dirty.sleeve {
        set_if_changed(&s.sleeve, build_sleeve(store, urn));
    }
}

pub(crate) fn desired_lists(urn: &str, uploader_urn: Option<&str>) -> HashSet<ListKey> {
    let mut desired = HashSet::from([
        ListKey::Track {
            urn: urn.to_owned(),
        },
        ListKey::Comments {
            urn: urn.to_owned(),
        },
        ListKey::TimedComments {
            urn: urn.to_owned(),
        },
        ListKey::Favoriters {
            urn: urn.to_owned(),
        },
        ListKey::Related {
            urn: urn.to_owned(),
            limit: 10,
        },
        ListKey::SimilarWave {
            urn: urn.to_owned(),
        },
        ListKey::PlaylistsWith {
            urn: urn.to_owned(),
        },
    ]);
    if let Some(u_urn) = uploader_urn {
        desired.insert(ListKey::User {
            urn: u_urn.to_owned(),
        });
    }
    desired
}

pub(crate) struct PendingEffects {
    pub check: bool,
    pub waveform: bool,
    pub reaction_values: bool,
    pub moments_dur: Option<u64>,
    pub refresh_comments: bool,
    pub comment_likes: Vec<String>,
}

pub(crate) fn spawn_effects(
    controller: &TrackController,
    app: &App,
    urn: &str,
    effects: PendingEffects,
) {
    let library = app.state::<Library>();
    if effects.check {
        let lib = library.clone();
        let u = urn.to_owned();
        app.runtime().spawn(async move {
            lib.check(&u).await;
        });
    }
    if effects.waveform {
        fetch_waveform(controller, app, urn.to_owned());
    }
    if effects.reaction_values {
        let this = controller.clone();
        let app_bg = app.clone();
        app.runtime().spawn(async move {
            let vals = app_bg.state::<Library>().reaction_values().await;
            this.set_reaction_values(vals);
            this.sync(
                &app_bg,
                Dirty {
                    waveform: true,
                    ..Default::default()
                },
            );
        });
    }
    if let Some(dur) = effects.moments_dur {
        let lib = library.clone();
        let u = urn.to_owned();
        app.runtime().spawn(async move {
            lib.moments_read(&u, dur, 0).await;
        });
    }
    if effects.refresh_comments {
        library.refresh(&ListKey::Comments {
            urn: urn.to_owned(),
        });
    }
    if !effects.comment_likes.is_empty() {
        let lib = library.clone();
        let u = urn.to_owned();
        let batch = effects.comment_likes;
        app.runtime().spawn(async move {
            lib.comment_likes_read(&u, batch).await;
        });
    }
}

fn fetch_waveform(controller: &TrackController, app: &App, urn: String) {
    let raw_url = app
        .store()
        .get(&format!("track:{urn}"))
        .and_then(|s| {
            s.value
                .get("waveform_url")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        })
        .filter(|u| !u.trim().is_empty());
    let this = controller.clone();
    let app_bg = app.clone();
    let task = app
        .runtime()
        .spawn(async move {
            let bars = match raw_url {
                Some(url) => app_bg
                    .state::<Waveform>()
                    .bars(&url, WAVE_BARS)
                    .await
                    .map(|w| w.bars.into_iter().map(|v| v as f32).collect())
                    .unwrap_or_default(),
                None => Vec::new(),
            };
            if this.finish_waveform(&urn, bars) {
                this.sync(
                    &app_bg,
                    Dirty {
                        waveform: true,
                        ..Default::default()
                    },
                );
            }
        })
        .abort_handle();
    controller.set_waveform_task(task);
}
