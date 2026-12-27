use std::time::Duration;

use sc_app::App;
use sc_cache::{Cache, CollectionKind};
use sc_library::{Library, ListKey};
use sc_player::Player;
use sc_rpc::RpcError;
use serde_json::Value;

use super::args::{
    AlbumExportArgs, AlbumHoverArgs, AlbumMountArgs, AlbumPlayAllArgs, AlbumPlayTrackArgs,
};
use super::build::{album_scope, partition_tracks, read_album};
use super::controller::{AlbumController, AlbumDirty};
use crate::ui_collection::helpers::non_empty;
use crate::ui_collection::save::{preload_hover_track, start_bulk_cache};
use crate::ui_library::layout::read_list;
use crate::ui_shell::{ToastTone, push_toast};

const HOVER_DELAY: Duration = Duration::from_millis(120);

pub async fn mount(app: App, args: AlbumMountArgs) -> Result<(), RpcError> {
    let controller = app.state::<AlbumController>().clone();
    let mp3 = app.state::<Cache>().mp3_supported().await;
    controller.set_mp3(mp3);
    controller.set_mount(args.id);
    controller.sync(&app, AlbumDirty::all());
    Ok(())
}

pub async fn retry(app: App, _: ()) -> Result<(), RpcError> {
    let Some(id) = app.state::<AlbumController>().current_id() else {
        return Ok(());
    };
    app.state::<Library>().refresh(&ListKey::Album { id });
    Ok(())
}

pub async fn play_all(app: App, args: AlbumPlayAllArgs) -> Result<bool, RpcError> {
    let Some(id) = app.state::<AlbumController>().current_id() else {
        return Ok(false);
    };
    let key = ListKey::Album { id };
    Ok(app
        .state::<Library>()
        .toggle_collection_play(&key, None, args.shuffle)
        .await)
}

pub async fn play_track(app: App, args: AlbumPlayTrackArgs) -> Result<bool, RpcError> {
    let Some(id) = app.state::<AlbumController>().current_id() else {
        return Ok(false);
    };
    let key = ListKey::Album { id };
    let list = read_list(app.store(), &key);
    let (available, _, _, _) = partition_tracks(app.store(), &list.items);
    let Some(clicked) = available.get(args.index) else {
        return Ok(false);
    };
    let current = app.store().get(sc_player::NOW_KEY).and_then(|s| {
        s.value
            .get("track")
            .and_then(Value::as_str)
            .map(str::to_owned)
    });
    if current.as_deref() == Some(clicked.urn.as_str()) {
        app.state::<Player>().toggle();
        return Ok(true);
    }
    Ok(app.state::<Library>().play_at(&key, None, args.index).await)
}

pub async fn hover(app: App, args: AlbumHoverArgs) -> Result<(), RpcError> {
    let controller = app.state::<AlbumController>().clone();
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

pub async fn toggle_like(app: App, _: ()) -> Result<bool, RpcError> {
    let (_, _, pl_urn) = app.state::<AlbumController>().tracked();
    let Some(urn) = pl_urn else {
        return Ok(false);
    };
    let library = app.state::<Library>();
    let next = !library.reaction(&urn).liked;
    Ok(library.like_playlist(&urn, next).await)
}

pub async fn save_cache(app: App, _: ()) -> Result<usize, RpcError> {
    let Some(id) = app.state::<AlbumController>().current_id() else {
        return Ok(0);
    };
    let list = read_list(app.store(), &ListKey::Album { id: id.clone() });
    let Some(album) = read_album(&list) else {
        return Ok(0);
    };
    let (available, _, _, _) = partition_tracks(app.store(), &list.items);
    let urns: Vec<String> = available.into_iter().map(|t| t.urn).collect();
    let author = album
        .primary_artist
        .as_ref()
        .map(|a| a.name.as_str())
        .unwrap_or_default();
    start_bulk_cache(
        &app,
        &album_scope(&id),
        CollectionKind::Album,
        &album.title,
        author,
        non_empty(album.cover_url.as_deref()),
        &urns,
    )
}

pub async fn cancel_cache(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<Cache>().cancel_bulk_cache();
    Ok(())
}

pub async fn export(app: App, args: AlbumExportArgs) -> Result<bool, RpcError> {
    let Some(id) = app.state::<AlbumController>().current_id() else {
        return Ok(false);
    };
    let list = read_list(app.store(), &ListKey::Album { id: id.clone() });
    let Some(album) = read_album(&list) else {
        return Ok(false);
    };
    match app
        .state::<Library>()
        .export_pick(
            ListKey::Album { id },
            &album.title,
            args.format,
            args.dialog.unwrap_or_default(),
        )
        .await
    {
        Ok(started) => Ok(started),
        Err(err) => {
            push_toast(&app, ToastTone::Bad, "library.export_failed", None);
            Err(err)
        }
    }
}

pub async fn cancel_export(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<Library>().cancel_export();
    Ok(())
}
