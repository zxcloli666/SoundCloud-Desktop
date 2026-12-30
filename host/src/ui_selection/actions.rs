use std::time::{SystemTime, UNIX_EPOCH};

use sc_app::App;
use sc_cache::Cache;
use sc_library::Library;
use sc_model::Track;
use sc_player::Player;
use sc_rpc::RpcError;

use crate::ui_picker::PickerController;
use crate::ui_shell::{ToastTone, push_toast};

use super::SelectionController;
use super::lists::{list_id_from_key, resolve_tracks};
use super::types::{SelectionClickArgs, SelectionExportArgs};

fn shuffle_tracks(items: &mut [Track]) {
    let mut state = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0x9e37_79b9_7f4a_7c15, |d| d.as_nanos() as u64);
    if state == 0 {
        state = 0x9e37_79b9_7f4a_7c15;
    }
    for i in (1..items.len()).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let j = (state as usize) % (i + 1);
        items.swap(i, j);
    }
}

pub(crate) async fn selection_click(app: App, args: SelectionClickArgs) -> Result<bool, RpcError> {
    let list_id = list_id_from_key(&args.key);
    Ok(app
        .state::<SelectionController>()
        .click(app.store(), list_id, &args.urn, args.mode))
}

pub(crate) async fn selection_clear(app: App, _: ()) -> Result<bool, RpcError> {
    Ok(app.state::<SelectionController>().clear_if_active())
}

pub(crate) async fn selection_shuffle(app: App, _: ()) -> Result<usize, RpcError> {
    let urns = app.state::<SelectionController>().take_urns();
    let mut tracks = resolve_tracks(app.store(), app.state::<Cache>(), &urns);
    if tracks.is_empty() {
        return Ok(0);
    }
    shuffle_tracks(&mut tracks);
    let count = tracks.len();
    let first = tracks[0].clone();
    app.state::<Player>().play(first, Some(tracks), None);
    Ok(count)
}

pub(crate) async fn selection_queue_next(app: App, _: ()) -> Result<usize, RpcError> {
    let urns = app.state::<SelectionController>().take_urns();
    let tracks = resolve_tracks(app.store(), app.state::<Cache>(), &urns);
    if tracks.is_empty() {
        return Ok(0);
    }
    let count = tracks.len();
    let player = app.state::<Player>();
    if player.now().track.is_none() {
        let first = tracks[0].clone();
        player.play(first, Some(tracks), None);
    } else {
        player.add_next(tracks);
        push_toast(
            &app,
            ToastTone::Ok,
            "selection.queued_next",
            Some(count.to_string()),
        );
    }
    Ok(count)
}

pub(crate) async fn selection_queue_end(app: App, _: ()) -> Result<usize, RpcError> {
    let urns = app.state::<SelectionController>().take_urns();
    let tracks = resolve_tracks(app.store(), app.state::<Cache>(), &urns);
    if tracks.is_empty() {
        return Ok(0);
    }
    let count = tracks.len();
    let player = app.state::<Player>();
    if player.now().track.is_none() {
        let first = tracks[0].clone();
        player.play(first, Some(tracks), None);
    } else {
        player.add_end(tracks);
        push_toast(
            &app,
            ToastTone::Ok,
            "selection.queued_end",
            Some(count.to_string()),
        );
    }
    Ok(count)
}

pub(crate) async fn selection_open_picker(app: App, _: ()) -> Result<bool, RpcError> {
    let urns: Vec<String> = app
        .state::<SelectionController>()
        .peek_urns()
        .into_iter()
        .filter(|u| !sc_local::is_local_urn(u))
        .collect();
    if urns.is_empty() {
        return Ok(false);
    }
    app.state::<PickerController>().open_many(&app, urns);
    Ok(true)
}

pub(crate) async fn selection_export(
    app: App,
    args: SelectionExportArgs,
) -> Result<bool, RpcError> {
    let urns = app.state::<SelectionController>().peek_urns();
    if urns.is_empty() {
        return Ok(false);
    }
    match app
        .state::<Library>()
        .export_tracks_pick(
            "selection",
            "Selected",
            urns,
            args.format,
            args.effects,
            args.dialog.unwrap_or_default(),
        )
        .await
    {
        Ok(started) => {
            if started {
                app.state::<SelectionController>().clear_if_active();
            }
            Ok(started)
        }
        Err(err) => {
            push_toast(&app, ToastTone::Bad, "library.export_failed", None);
            Err(err)
        }
    }
}
