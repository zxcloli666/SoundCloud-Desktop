use std::sync::PoisonError;

use sc_app::App;
use sc_library::{Library, ListKey, PlaylistPlace};
use sc_rpc::RpcError;
use sc_settings::{PlaylistPlace as SettingsPlace, SettingsHandle};

use super::PickerController;
use super::types::{PickerCreateArgs, PickerPlaceArgs, PickerQueryArgs, PickerToggleArgs};
use crate::ui_library::layout::read_list;

pub async fn close(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<PickerController>().close(&app);
    Ok(())
}

pub async fn set_query(app: App, args: PickerQueryArgs) -> Result<(), RpcError> {
    let controller = app.state::<PickerController>().clone();
    controller
        .state
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .query = args.query.clone();
    if !args.query.trim().is_empty() && read_list(app.store(), &ListKey::MyPlaylists).more {
        app.state::<Library>().more(&ListKey::MyPlaylists);
    }
    controller.sync(&app);
    Ok(())
}

pub async fn more(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<Library>().more(&ListKey::MyPlaylists);
    Ok(())
}

pub async fn toggle(app: App, args: PickerToggleArgs) -> Result<(), RpcError> {
    let controller = app.state::<PickerController>().clone();
    let track_urn = {
        let mut g = controller
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let Some(urn) = g.track_urn.clone() else {
            return Ok(());
        };
        if !g.busy.insert(args.playlist.clone()) {
            return Ok(());
        }
        urn
    };
    controller.sync(&app);
    let with = read_list(
        app.store(),
        &ListKey::PlaylistsWith {
            urn: track_urn.clone(),
        },
    );
    let inside = with.items.iter().any(|u| u == &args.playlist);
    let library = app.state::<Library>();
    let res = if inside {
        library
            .remove_from_playlist(&args.playlist, &track_urn)
            .await
    } else {
        let place = library.default_playlist_place();
        library
            .add_to_playlist(&args.playlist, &track_urn, place)
            .await
    };
    controller
        .state
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .busy
        .remove(&args.playlist);
    controller.sync(&app);
    res
}

pub async fn create(app: App, args: PickerCreateArgs) -> Result<(), RpcError> {
    let controller = app.state::<PickerController>().clone();
    let track_urn = {
        let mut g = controller
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let Some(urn) = g.track_urn.clone() else {
            return Ok(());
        };
        g.creating = true;
        urn
    };
    controller.sync(&app);
    let res = app
        .state::<Library>()
        .create_playlist(&args.title, args.sharing, &[track_urn])
        .await;
    controller
        .state
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .creating = false;
    controller.sync(&app);
    res.map(|_| ())
}

pub async fn set_place(app: App, args: PickerPlaceArgs) -> Result<(), RpcError> {
    let place = match args.place {
        PlaylistPlace::Start => SettingsPlace::Start,
        PlaylistPlace::End => SettingsPlace::End,
    };
    app.state::<SettingsHandle>()
        .update(move |s| {
            s.playlist_place = place;
            Ok(())
        })
        .map(|_| ())
        .map_err(|e| RpcError::new("settings", e.to_string()))
}
