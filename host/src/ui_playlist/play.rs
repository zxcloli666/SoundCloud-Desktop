use std::time::Duration;

use sc_app::App;
use sc_cache::Cache;
use sc_library::{Library, ListKey};
use sc_player::Player;
use sc_rpc::RpcError;
use serde_json::Value;

use super::args::{PlaylistHoverArgs, PlaylistPlayAllArgs, PlaylistPlayTrackArgs, PlaylistUrnArgs};
use super::build_hero::read_playlist;
use super::build_tracks::{raw_track_urns, visible_track_urns};
use super::controller::PlaylistController;
use crate::ui_collection::save::preload_hover_track;
use crate::ui_library::layout::read_list;

const HOVER_DELAY: Duration = Duration::from_millis(120);

pub async fn play_all(app: App, args: PlaylistPlayAllArgs) -> Result<bool, RpcError> {
    let controller = app.state::<PlaylistController>().clone();
    let Some(urn) = controller.current_urn() else {
        return Ok(false);
    };
    let query = controller.query();
    let q = (!query.trim().is_empty()).then_some(query.as_str());
    let key = ListKey::PlaylistTracks { urn };
    Ok(app
        .state::<Library>()
        .toggle_collection_play(&key, q, args.shuffle)
        .await)
}

pub async fn play_track(app: App, args: PlaylistPlayTrackArgs) -> Result<bool, RpcError> {
    let controller = app.state::<PlaylistController>().clone();
    let Some(urn) = controller.current_urn() else {
        return Ok(false);
    };
    let query = controller.query();
    let library = app.state::<Library>().clone();
    let key = ListKey::PlaylistTracks { urn: urn.clone() };
    let tr_list = read_list(app.store(), &key);
    let playlist = read_playlist(app.store(), &urn);
    let raw = raw_track_urns(playlist.as_ref(), &tr_list);
    let visible = visible_track_urns(&library, &urn, &query, &raw);
    let Some(clicked_urn) = visible.get(args.index) else {
        return Ok(false);
    };
    let current = app.store().get(sc_player::NOW_KEY).and_then(|s| {
        s.value
            .get("track")
            .and_then(Value::as_str)
            .map(str::to_owned)
    });
    if current.as_deref() == Some(clicked_urn.as_str()) {
        app.state::<Player>().toggle();
        return Ok(true);
    }
    let q = (!query.trim().is_empty()).then_some(query.as_str());
    Ok(library.play_at(&key, q, args.index).await)
}

pub async fn hover(app: App, args: PlaylistHoverArgs) -> Result<(), RpcError> {
    let controller = app.state::<PlaylistController>().clone();
    let Some(urn) = args.urn.filter(|u| !u.trim().is_empty()) else {
        controller.set_hover_task(None);
        return Ok(());
    };
    let app_bg = app.clone();
    let task = app
        .runtime()
        .spawn(async move {
            tokio::time::sleep(HOVER_DELAY).await;
            preload_hover_track(app_bg.state::<Cache>(), app_bg.store(), &urn);
        })
        .abort_handle();
    controller.set_hover_task(Some(task));
    Ok(())
}

pub async fn play_related(app: App, args: PlaylistUrnArgs) -> Result<bool, RpcError> {
    let key = ListKey::PlaylistTracks { urn: args.urn };
    Ok(app.state::<Library>().play(&key, None, false).await)
}
