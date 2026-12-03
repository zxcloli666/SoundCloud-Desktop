mod actions;
mod args;
mod build;
mod controller;
mod types;

use sc_app::{App, Builder, Change};
use sc_library::{EXPORT_KEY, ListKey};
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

pub use self::args::{
    AlbumExportArgs, AlbumHoverArgs, AlbumMountArgs, AlbumPlayAllArgs, AlbumPlayTrackArgs,
};
pub use self::controller::AlbumSlices;
use self::controller::{AlbumController, AlbumDirty};
pub use self::types::{
    AlbumArtistItem, AlbumCastGroup, AlbumCastView, AlbumHeroView, AlbumTracksView,
    UI_ALBUM_CAST_KEY, UI_ALBUM_HERO_KEY, UI_ALBUM_LIKE_KEY, UI_ALBUM_PLAY_KEY, UI_ALBUM_SAVE_KEY,
    UI_ALBUM_TRACKS_KEY,
};
use crate::ui_collection::{CollectionLikeView, CollectionPlayView, CollectionSaveView};

pub fn register(app: &mut Builder) -> AlbumSlices {
    let slices = AlbumSlices {
        hero: app.slice(UI_ALBUM_HERO_KEY, AlbumHeroView::default()),
        like: app.slice(UI_ALBUM_LIKE_KEY, CollectionLikeView::default()),
        play: app.slice(UI_ALBUM_PLAY_KEY, CollectionPlayView::default()),
        cast: app.slice(UI_ALBUM_CAST_KEY, AlbumCastView::default()),
        tracks: app.slice(UI_ALBUM_TRACKS_KEY, AlbumTracksView::default()),
        save: app.slice(UI_ALBUM_SAVE_KEY, CollectionSaveView::default()),
    };
    app.provide(AlbumController::new());
    app.method("ui.album_mount", actions::mount);
    app.method("ui.album_retry", actions::retry);
    app.method("ui.album_play_all", actions::play_all);
    app.method("ui.album_play_track", actions::play_track);
    app.method("ui.album_hover", actions::hover);
    app.method("ui.album_toggle_like", actions::toggle_like);
    app.method("ui.album_save_cache", actions::save_cache);
    app.method("ui.album_cancel_cache", actions::cancel_cache);
    app.method("ui.album_export", actions::export);
    app.method("ui.album_cancel_export", actions::cancel_export);
    slices
}

pub fn bind(app: &App, slices: AlbumSlices) -> AbortHandle {
    let app = app.clone();
    let rt = app.runtime().clone();
    let controller = app.state::<AlbumController>().clone();
    controller.attach(slices);
    let mut bus = app.store().bus().subscribe();

    rt.spawn(async move {
        loop {
            let first = match bus.recv().await {
                Ok(Change::Slice(changed)) => Some(changed.key.to_string()),
                Ok(Change::Event(_)) => continue,
                Err(RecvError::Closed) => return,
                Err(RecvError::Lagged(_)) => None,
            };
            let mut all = first.is_none();
            let mut keys = Vec::new();
            if let Some(k) = first {
                keys.push(k);
            }
            while let Ok(msg) = bus.try_recv() {
                if let Change::Slice(changed) = msg {
                    keys.push(changed.key.to_string());
                }
            }
            if keys.len() > 256 {
                all = true;
            }
            let (Some(id), artist_id, pl_urn) = controller.tracked() else {
                continue;
            };
            let dirty = if all {
                AlbumDirty::all()
            } else {
                classify(&keys, &id, artist_id.as_deref(), pl_urn.as_deref())
            };
            if dirty.any() {
                controller.sync(&app, dirty);
            }
        }
    })
    .abort_handle()
}

fn classify(
    keys: &[String],
    id: &str,
    artist_id: Option<&str>,
    pl_urn: Option<&str>,
) -> AlbumDirty {
    let mut dirty = AlbumDirty::default();
    let album_key = ListKey::Album { id: id.to_owned() }.family_key();
    let star_key = artist_id.map(|a| ListKey::ArtistStar { id: a.to_owned() }.family_key());
    let like_key = pl_urn.map(|u| format!("reaction:{u}"));
    for key in keys {
        if key == sc_player::NOW_KEY {
            dirty.play = true;
        } else if like_key.as_deref() == Some(key.as_str()) {
            dirty.like = true;
        } else if key == &album_key || star_key.as_deref() == Some(key.as_str()) {
            dirty.main = true;
            dirty.play = true;
            dirty.like = true;
            dirty.save = true;
        } else if key == sc_cache::BULK_KEY
            || key == sc_cache::SAVED_KEY
            || key == sc_cache::OFFLINE_KEY
            || key == EXPORT_KEY
        {
            dirty.save = true;
            dirty.main = true;
        }
    }
    dirty
}
