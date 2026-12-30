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
    let (track_urns, session) = {
        let mut g = controller
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if g.track_urns.is_empty() {
            return Ok(());
        }
        if !g.busy.insert(args.playlist.clone()) {
            return Ok(());
        }
        (g.track_urns.clone(), g.session)
    };
    controller.sync(&app);
    let library = app.state::<Library>();
    let res = if track_urns.len() > 1 {
        let place = library.default_playlist_place();
        let added = library
            .add_tracks_to_playlist(&args.playlist, &track_urns, place)
            .await;
        if added.is_ok() {
            app.state::<crate::ui_selection::SelectionController>()
                .clear_if_active();
            controller.close(&app);
        }
        added.map(|_| ())
    } else {
        let track_urn = &track_urns[0];
        let with = read_list(
            app.store(),
            &ListKey::PlaylistsWith {
                urn: track_urn.clone(),
            },
        );
        let inside = with.items.iter().any(|u| u == &args.playlist);
        if inside {
            library
                .remove_from_playlist(&args.playlist, track_urn)
                .await
        } else {
            let place = library.default_playlist_place();
            library
                .add_to_playlist(&args.playlist, track_urn, place)
                .await
        }
    };
    controller.finish(&app, session, Some(&args.playlist));
    res
}

pub async fn create(app: App, args: PickerCreateArgs) -> Result<(), RpcError> {
    let controller = app.state::<PickerController>().clone();
    let (track_urns, session) = {
        let mut g = controller
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if g.track_urns.is_empty() {
            return Ok(());
        }
        if g.creating {
            return Ok(());
        }
        g.creating = true;
        (g.track_urns.clone(), g.session)
    };
    controller.sync(&app);
    let multi = track_urns.len() > 1;
    let res = app
        .state::<Library>()
        .create_playlist(&args.title, args.sharing, &track_urns)
        .await;
    if res.is_ok() && multi {
        app.state::<crate::ui_selection::SelectionController>()
            .clear_if_active();
        controller.close(&app);
    }
    controller.finish(&app, session, None);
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
