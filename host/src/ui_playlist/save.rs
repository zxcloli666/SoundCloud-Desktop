use sc_app::App;
use sc_cache::{Cache, CollectionKind};
use sc_library::{Library, ListKey};
use sc_rpc::RpcError;

use super::args::PlaylistExportArgs;
use super::build_hero::{playlist_scope, read_playlist};
use super::build_tracks::raw_track_urns;
use super::controller::PlaylistController;
use crate::ui_collection::helpers::non_empty;
use crate::ui_collection::save::{CollectionSaveState, start_bulk_cache};
use crate::ui_library::layout::read_list;
use crate::ui_shell::{ToastTone, push_toast};

pub async fn save_cache(app: App, _: ()) -> Result<usize, RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(0);
    };
    let Some(pl) = read_playlist(app.store(), &urn) else {
        return Ok(0);
    };
    let scope = playlist_scope(&urn);
    let tr_list = read_list(app.store(), &ListKey::PlaylistTracks { urn: urn.clone() });
    let raw = if tr_list.more {
        let save_state = app.state::<CollectionSaveState>();
        save_state.set_preparing_scope(Some(scope.clone()));
        super::sync_save(&app);
        let collected = app
            .state::<Library>()
            .collect_tracks(&ListKey::PlaylistTracks { urn: urn.clone() })
            .await;
        save_state.set_preparing_scope(None);
        super::sync_save(&app);
        match collected {
            Ok(tracks) => tracks.into_iter().map(|t| t.urn).collect(),
            Err(_) => raw_track_urns(Some(&pl), &tr_list),
        }
    } else {
        raw_track_urns(Some(&pl), &tr_list)
    };
    let cover = non_empty(pl.artwork_url.as_deref()).or_else(|| {
        raw.first().and_then(|u| {
            app.store()
                .get(&format!("track:{u}"))
                .and_then(|s| non_empty(s.value.get("artwork_url").and_then(|v| v.as_str())))
        })
    });
    start_bulk_cache(
        &app,
        &scope,
        CollectionKind::Playlist,
        &pl.title,
        &pl.user.username,
        cover,
        &raw,
    )
}

pub async fn cancel_cache(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<Cache>().cancel_bulk_cache();
    Ok(())
}

pub async fn export(app: App, args: PlaylistExportArgs) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(false);
    };
    let Some(pl) = read_playlist(app.store(), &urn) else {
        return Ok(false);
    };
    match app
        .state::<Library>()
        .export_pick(
            ListKey::PlaylistTracks { urn },
            &pl.title,
            args.format,
            args.effects,
            args.dialog.unwrap_or_default(),
        )
        .await
    {
        Ok(started) => {
            if started {
                super::sync_save(&app);
            }
            Ok(started)
        }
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
