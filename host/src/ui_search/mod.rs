mod actions;
mod args;
mod build;
mod controller;
mod display;
mod entities;
mod link;
mod moments;
mod moments_build;
mod play;
mod sections;
mod state;
mod types;
mod watch;

use sc_app::{App, Builder};
use sc_player::{PREVIEW_ENDED_EVENT, PlayerPreviewEnded, PlayerPreviewKind};
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, run_projection};

pub(crate) use self::actions::run_query;
pub use self::args::{
    SearchGenreArgs, SearchHoverArgs, SearchKindArgs, SearchMomentsStepArgs, SearchMoreArgs,
    SearchMoreScope, SearchMountArgs, SearchPlayArtistArgs, SearchPlayCollectionArgs,
    SearchPlaySource, SearchPlayTrackArgs, SearchQueryArgs, SearchRetryArgs, SearchRetryScope,
    SearchUrnArgs,
};
use self::build::build_header_view;
use self::controller::SearchController;
pub use self::controller::SearchSlices;
pub(crate) use self::display::encode_uri;
use self::display::read_search_state;
pub use self::types::{
    SearchCollectionItem, SearchCollectionKind, SearchCollectionsView, SearchEntityChip,
    SearchEntityKind, SearchGenreChip, SearchHeaderView, SearchLinkStatus, SearchLinkView,
    SearchLyricsView, SearchMomentItem, SearchMomentsStatus, SearchMomentsView, SearchResultKind,
    SearchStateView, SearchStripsView, SearchTrackItem, SearchTracksView,
    UI_SEARCH_COLLECTIONS_KEY, UI_SEARCH_HEADER_KEY, UI_SEARCH_LYRICS_KEY, UI_SEARCH_MOMENTS_KEY,
    UI_SEARCH_STATE_KEY, UI_SEARCH_STRIPS_KEY, UI_SEARCH_TRACKS_KEY,
};
use self::watch::is_search_key;

pub fn register(app: &mut Builder) -> SearchSlices {
    let store = app.store().clone();
    let search = read_search_state(&store);
    let initial_header = build_header_view(&store, &search, SearchResultKind::Tracks, None);
    let slices = SearchSlices {
        header: app.slice(UI_SEARCH_HEADER_KEY, initial_header),
        state: app.slice(UI_SEARCH_STATE_KEY, SearchStateView::default()),
        tracks: app.slice(UI_SEARCH_TRACKS_KEY, SearchTracksView::default()),
        lyrics: app.slice(UI_SEARCH_LYRICS_KEY, SearchLyricsView::default()),
        strips: app.slice(UI_SEARCH_STRIPS_KEY, SearchStripsView::default()),
        collections: app.slice(UI_SEARCH_COLLECTIONS_KEY, SearchCollectionsView::default()),
        moments: app.slice(UI_SEARCH_MOMENTS_KEY, SearchMomentsView::default()),
    };
    app.provide(SearchController::new());
    app.method("ui.search_mount", actions::mount);
    app.method("ui.search_set_kind", actions::set_kind);
    app.method("ui.search_pick_genre", actions::pick_genre);
    app.method("ui.search_pick_history", actions::pick_history);
    app.method("ui.search_more", actions::more);
    app.method("ui.search_retry", actions::retry);
    app.method("ui.search_clear_link", actions::clear_link);
    app.method("ui.search_play_track", play::play_track);
    app.method("ui.search_play_collection", play::play_collection);
    app.method("ui.search_play_artist", play::play_artist);
    app.method("ui.search_hover", play::hover);
    app.method("ui.search_moments_step", moments::moments_step);
    app.method("ui.search_moments_toggle", moments::moments_toggle);
    app.method(
        "ui.search_moments_listen_full",
        moments::moments_listen_full,
    );
    app.method(
        "ui.search_moments_continue_wave",
        moments::moments_continue_wave,
    );
    slices
}

struct Cleanup(SearchController);

impl Drop for Cleanup {
    fn drop(&mut self) {
        self.0.set_mounted(false);
    }
}

pub fn bind(app: &App, slices: SearchSlices) -> AbortHandle {
    let app = app.clone();
    let rt = app.runtime().clone();
    let controller = app.state::<SearchController>().clone();
    controller.attach(slices);
    let drawing = app.watch_drawing();

    rt.spawn(async move {
        let _cleanup = Cleanup(controller.clone());
        let store = app.store().clone();
        let proj_app = app.clone();
        let proj_ctrl = controller.clone();
        let projection = run_projection(store.clone(), drawing, move |batch| {
            let hit = match &batch {
                Batch::All => true,
                Batch::Keys(keys) => {
                    keys.iter().any(|k| is_search_key(k))
                        && (proj_ctrl.is_mounted()
                            || keys.iter().any(|k| k == sc_library::SEARCH_KEY))
                }
            };
            if hit {
                let only_search = matches!(
                    &batch,
                    Batch::Keys(keys)
                        if keys
                            .iter()
                            .filter(|k| is_search_key(k))
                            .all(|k| k.as_str() == sc_library::SEARCH_KEY)
                );
                proj_ctrl.sync_batch(&proj_app, only_search);
            }
        });
        let mut events = store.bus().subscribe_events();
        let preview_end = async move {
            loop {
                match events.recv().await {
                    Ok(ev) if ev.name.as_ref() == PREVIEW_ENDED_EVENT => {
                        if let Ok(ended) =
                            serde_json::from_value::<PlayerPreviewEnded>((*ev.payload).clone())
                            && ended.kind == PlayerPreviewKind::Moment
                            && controller.is_mounted()
                        {
                            moments::on_preview_ended(&app, &controller, &ended.urn);
                        }
                    }
                    Ok(_) | Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => return,
                }
            }
        };
        tokio::join!(projection, preview_end);
    })
    .abort_handle()
}
