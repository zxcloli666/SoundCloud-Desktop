use sc_app::App;
use sc_cache::{Cache, CollectionKind};
use sc_library::{Library, ListKey};
use sc_rpc::RpcError;
use sc_settings::{SettingsHandle, TrackSort};
use scd_settings::{DesktopSettings, DesktopSettingsHandle, PinnedPlaylist};

use super::args::{
    PlaylistArrangeArgs, PlaylistDropDupesArgs, PlaylistEditArgs, PlaylistExportArgs,
    PlaylistMountArgs, PlaylistMoveArgs, PlaylistQueryArgs, PlaylistRemoveArgs, PlaylistRetryArgs,
    PlaylistRetryScope, PlaylistSharingArgs, PlaylistSortArgs,
};
use super::build_hero::{playlist_scope, read_playlist};
use super::build_tracks::{build_duplicates, raw_track_urns};
use super::controller::PlaylistController;
use super::types::PlaylistDuplicateGroup;
use super::watch::Dirty;
use crate::ui_collection::helpers::non_empty;
use crate::ui_collection::save::start_bulk_cache;
use crate::ui_library::layout::{read_list, read_slice};

pub async fn mount(app: App, args: PlaylistMountArgs) -> Result<(), RpcError> {
    let controller = app.state::<PlaylistController>().clone();
    let mp3 = app.state::<Cache>().mp3_supported().await;
    controller.set_mp3(mp3);
    controller.set_mount(args.urn);
    controller.sync(&app, Dirty::all());
    Ok(())
}

pub async fn set_query(app: App, args: PlaylistQueryArgs) -> Result<(), RpcError> {
    let controller = app.state::<PlaylistController>().clone();
    controller.set_query(args.query.clone());
    if !args.query.trim().is_empty()
        && let Some(urn) = controller.current_urn()
    {
        let key = ListKey::PlaylistTracks { urn };
        if read_list(app.store(), &key).more {
            app.state::<Library>().more(&key);
        }
    }
    controller.sync(
        &app,
        Dirty {
            tracks: true,
            play: true,
            ..Default::default()
        },
    );
    Ok(())
}

pub async fn set_sort(app: App, args: PlaylistSortArgs) -> Result<(), RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(());
    };
    let sort = args.sort;
    let urn_key = urn.clone();
    app.state::<SettingsHandle>()
        .update(move |s| {
            if sort == TrackSort::Default {
                s.playlist_sorts.remove(&urn_key);
            } else {
                s.playlist_sorts.insert(urn_key, sort);
            }
            Ok(())
        })
        .map_err(|e| RpcError::new("settings", e.to_string()))?;
    if sort != TrackSort::Default {
        let key = ListKey::PlaylistTracks { urn };
        if read_list(app.store(), &key).more {
            app.state::<Library>().more(&key);
        }
    }
    Ok(())
}

pub async fn save_sort(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(false);
    };
    let prev = app.state::<Library>().save_playlist_sort(&urn).await?;
    Ok(!prev.is_empty())
}

pub async fn more(app: App, _: ()) -> Result<(), RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(());
    };
    app.state::<Library>()
        .more(&ListKey::PlaylistTracks { urn });
    Ok(())
}

pub async fn retry(app: App, args: PlaylistRetryArgs) -> Result<(), RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(());
    };
    let library = app.state::<Library>();
    match args.scope {
        PlaylistRetryScope::Playlist => library.refresh(&ListKey::Playlist { urn }),
        PlaylistRetryScope::Tracks => library.refresh(&ListKey::PlaylistTracks { urn }),
    }
    Ok(())
}

pub async fn move_track(app: App, args: PlaylistMoveArgs) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(false);
    };
    app.state::<Library>()
        .move_playlist_track(&urn, args.from, args.to)
        .await
}

pub async fn remove_track(app: App, args: PlaylistRemoveArgs) -> Result<(), RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(());
    };
    app.state::<Library>()
        .remove_from_playlist(&urn, &args.track_urn)
        .await
}

pub async fn arrange(app: App, args: PlaylistArrangeArgs) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(false);
    };
    let prev = app
        .state::<Library>()
        .arrange_playlist(&urn, args.mode)
        .await?;
    Ok(!prev.is_empty())
}

pub async fn duplicates(app: App, _: ()) -> Result<Vec<PlaylistDuplicateGroup>, RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(Vec::new());
    };
    Ok(build_duplicates(app.store(), app.state::<Library>(), &urn))
}

pub async fn drop_duplicates(app: App, args: PlaylistDropDupesArgs) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(false);
    };
    let prev = app
        .state::<Library>()
        .drop_playlist_copies(&urn, &args.indices)
        .await?;
    Ok(!prev.is_empty())
}

pub async fn undo_order(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(false);
    };
    app.state::<Library>().undo_playlist_order(&urn).await
}

pub async fn edit(app: App, args: PlaylistEditArgs) -> Result<(), RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(());
    };
    app.state::<Library>()
        .playlist_details(&urn, &args.title, &args.description)
        .await
}

pub async fn set_sharing(app: App, args: PlaylistSharingArgs) -> Result<(), RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(());
    };
    app.state::<Library>()
        .playlist_sharing(&urn, args.sharing)
        .await
}

pub async fn delete(app: App, _: ()) -> Result<(), RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(());
    };
    app.state::<Library>().delete_playlist(&urn).await
}

pub async fn toggle_like(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(false);
    };
    let library = app.state::<Library>();
    let next = !library.reaction(&urn).liked;
    Ok(library.like_playlist(&urn, next).await)
}

pub async fn toggle_pin(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(false);
    };
    let desktop = read_slice::<DesktopSettings>(app.store(), scd_settings::SLICE_KEY);
    let pinned = desktop.pinned_playlists.iter().any(|p| p.urn == urn);
    let handle = app.state::<DesktopSettingsHandle>();
    if pinned {
        handle.unpin_playlist(&urn);
        return Ok(false);
    }
    let Some(pl) = read_playlist(app.store(), &urn) else {
        return Ok(false);
    };
    let cover = non_empty(pl.artwork_url.as_deref()).or_else(|| {
        pl.tracks
            .iter()
            .find_map(|tr| non_empty(tr.artwork_url.as_deref()))
    });
    handle.pin_playlist(PinnedPlaylist {
        urn: pl.urn,
        title: pl.title,
        artwork_url: cover,
    });
    Ok(true)
}

pub async fn toggle_follow(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(false);
    };
    let Some(pl) = read_playlist(app.store(), &urn) else {
        return Ok(false);
    };
    let library = app.state::<Library>();
    let next = !library.reaction(&pl.user.urn).followed;
    Ok(library.follow(&pl.user.urn, next).await)
}

pub async fn save_cache(app: App, _: ()) -> Result<usize, RpcError> {
    let Some(urn) = app.state::<PlaylistController>().current_urn() else {
        return Ok(0);
    };
    let Some(pl) = read_playlist(app.store(), &urn) else {
        return Ok(0);
    };
    let tr_list = read_list(app.store(), &ListKey::PlaylistTracks { urn: urn.clone() });
    let raw = raw_track_urns(Some(&pl), &tr_list);
    let cover = non_empty(pl.artwork_url.as_deref()).or_else(|| {
        raw.first().and_then(|u| {
            app.store()
                .get(&format!("track:{u}"))
                .and_then(|s| non_empty(s.value.get("artwork_url").and_then(|v| v.as_str())))
        })
    });
    start_bulk_cache(
        app.state::<Cache>(),
        app.store(),
        &playlist_scope(&urn),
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
    app.state::<Library>()
        .export_pick(
            ListKey::PlaylistTracks { urn },
            &pl.title,
            args.format,
            Default::default(),
        )
        .await
}

pub async fn cancel_export(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<Library>().cancel_export();
    Ok(())
}
