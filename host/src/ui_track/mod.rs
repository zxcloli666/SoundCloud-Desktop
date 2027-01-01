mod actions;
mod args;
mod build_comments;
mod build_hero;
mod build_liner;
pub(crate) mod build_lists;
mod build_wave;
mod controller;
mod effects;
pub(crate) mod rich_text;
mod types;
mod types_lists;
mod watch;

use sc_app::{App, Builder};
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, run_projection};

pub use self::args::{
    TrackCommentUrnArgs, TrackEditArgs, TrackHoverArgs, TrackLikeCommentArgs, TrackLyricsOpenArgs,
    TrackMountArgs, TrackPlaySimilarArgs, TrackPostCommentArgs, TrackReactMomentArgs,
    TrackRetryArgs, TrackRetryScope, TrackSaveArgs, TrackSeekArgs, TrackSharingArgs, TrackUrnArg,
};
pub(crate) use self::controller::TrackController;
pub use self::controller::TrackSlices;
pub use self::types::{
    MomentEmojiCount, MomentMarkView, TrackCreditItem, TrackCreditKind, TrackHeroView,
    TrackLikeView, TrackLinerView, TrackLinkItem, TrackLyricsTab, TrackLyricsView, TrackPlayView,
    TrackPrimaryArtist, TrackWaveformView, UI_TRACK_COMMENTS_KEY, UI_TRACK_HERO_KEY,
    UI_TRACK_LIKE_KEY, UI_TRACK_LINER_KEY, UI_TRACK_LYRICS_KEY, UI_TRACK_PLAY_KEY,
    UI_TRACK_SIMILAR_KEY, UI_TRACK_SLEEVE_KEY, UI_TRACK_WAVEFORM_KEY, WaveVoiceDotView,
};
pub use self::types_lists::{
    TrackCommentItem, TrackCommentsView, TrackFavoriterItem, TrackNeighborCardItem,
    TrackRelatedItem, TrackSimilarCardItem, TrackSimilarClusterView, TrackSimilarView,
    TrackSleeveView, TrackUploaderView,
};
use self::watch::{Dirty, classify};

pub fn register(app: &mut Builder) -> TrackSlices {
    let slices = TrackSlices {
        hero: app.slice(UI_TRACK_HERO_KEY, TrackHeroView::default()),
        play: app.slice(UI_TRACK_PLAY_KEY, TrackPlayView::default()),
        like: app.slice(UI_TRACK_LIKE_KEY, TrackLikeView::default()),
        waveform: app.slice(UI_TRACK_WAVEFORM_KEY, TrackWaveformView::default()),
        liner: app.slice(UI_TRACK_LINER_KEY, TrackLinerView::default()),
        lyrics: app.slice(UI_TRACK_LYRICS_KEY, TrackLyricsView::default()),
        similar: app.slice(UI_TRACK_SIMILAR_KEY, TrackSimilarView::default()),
        comments: app.slice(UI_TRACK_COMMENTS_KEY, TrackCommentsView::default()),
        sleeve: app.slice(UI_TRACK_SLEEVE_KEY, TrackSleeveView::default()),
    };
    app.provide(TrackController::new());
    app.method("ui.track_mount", actions::mount);
    app.method("ui.track_retry", actions::retry);
    app.method("ui.track_play", actions::play);
    app.method("ui.track_seek", actions::seek);
    app.method("ui.track_toggle_like", actions::toggle_like);
    app.method("ui.track_toggle_superlike", actions::toggle_superlike);
    app.method("ui.like_track", actions::like_track);
    app.method("ui.superlike_track", actions::superlike_track);
    app.method("ui.track_play_next", actions::play_next);
    app.method("ui.track_save_offline", actions::save_offline);
    app.method("ui.track_download", actions::download);
    app.method("ui.track_save", actions::download);
    app.method("ui.track_download_cover", actions::download_cover);
    app.method("ui.track_react_moment", actions::react_moment);
    app.method("ui.track_set_lyrics_open", actions::set_lyrics_open);
    app.method("ui.track_post_comment", actions::post_comment);
    app.method("ui.track_delete_comment", actions::delete_comment);
    app.method("ui.track_like_comment", actions::like_comment);
    app.method("ui.track_comments_more", actions::comments_more);
    app.method("ui.track_play_similar_wave", actions::play_similar_wave);
    app.method("ui.track_play_similar_item", actions::play_similar_item);
    app.method("ui.track_play_related", actions::play_related);
    app.method("ui.track_hover", actions::hover);
    app.method("ui.track_edit", actions::edit);
    app.method("ui.track_set_sharing", actions::set_sharing);
    app.method("ui.track_delete", actions::delete);
    slices
}

pub fn bind(app: &App, slices: TrackSlices) -> AbortHandle {
    let app = app.clone();
    let rt = app.runtime().clone();
    let controller = app.state::<TrackController>().clone();
    controller.attach(slices);
    let drawing = app.watch_drawing();

    rt.spawn(async move {
        let store = app.store().clone();
        run_projection(store, drawing, move |batch| {
            let (Some(urn), uploader) = controller.mounted() else {
                return;
            };
            let dirty = match &batch {
                Batch::All => Dirty::all(),
                Batch::Keys(keys) => classify(keys, &urn, uploader.as_deref()),
            };
            if dirty.any() {
                controller.sync(&app, dirty);
            }
        })
        .await;
    })
    .abort_handle()
}
