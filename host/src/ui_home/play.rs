use sc_app::{App, Store};
use sc_library::{ClusterId, Library, ListKey};
use sc_player::Player;
use sc_rpc::RpcError;

use super::layout::shelf_list_key;
use super::types::{HomePlayShelfArgs, HomePlayStationRowArgs, HomeShelfArgs, HomeShelfKind};

pub async fn play_wave(app: App, _: ()) -> Result<bool, RpcError> {
    Ok(app.state::<Library>().play_station(ClusterId::Wave).await)
}

pub async fn play_station_row(app: App, args: HomePlayStationRowArgs) -> Result<bool, RpcError> {
    let player = app.state::<Player>().clone();
    if current_track_urn(app.store()).as_deref() == Some(args.urn.as_str()) {
        player.toggle();
        return Ok(true);
    }
    let library = app.state::<Library>().clone();
    if library
        .play_cluster(&ListKey::HomeWave, args.station, &args.urn)
        .await
    {
        return Ok(true);
    }
    if let Some(artist_id) = args.artist_id.filter(|s| !s.trim().is_empty()) {
        return Ok(library.play_artist(&artist_id, Some(&args.urn)).await);
    }
    Ok(false)
}

pub async fn play_shelf(app: App, args: HomePlayShelfArgs) -> Result<bool, RpcError> {
    let player = app.state::<Player>().clone();
    if let Some(urn) = args.urn.as_deref()
        && current_track_urn(app.store()).as_deref() == Some(urn)
    {
        player.toggle();
        return Ok(true);
    }
    let library = app.state::<Library>().clone();
    if args.shelf == HomeShelfKind::History {
        return Ok(match args.urn.as_deref() {
            Some(urn) => library.play_history_shelf(urn).await,
            None => library.play(&ListKey::History, None, false).await,
        });
    }
    let key = shelf_list_key(args.shelf);
    Ok(library.play(&key, args.urn.as_deref(), false).await)
}

pub async fn queue_releases(app: App, _: ()) -> Result<bool, RpcError> {
    Ok(app.state::<Library>().queue(&ListKey::Releases).await)
}

#[derive(serde::Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct RefreshStationArgs {
    pub station: ClusterId,
}

pub async fn refresh_station(app: App, args: RefreshStationArgs) -> Result<bool, RpcError> {
    Ok(app.state::<Library>().refresh_home_station(args.station))
}

pub async fn refresh_wave(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<Library>().refresh_home_wave();
    Ok(())
}

pub async fn refresh_shelf(app: App, args: HomeShelfArgs) -> Result<(), RpcError> {
    app.state::<Library>().refresh(&shelf_list_key(args.shelf));
    Ok(())
}

pub async fn more_shelf(app: App, args: HomeShelfArgs) -> Result<(), RpcError> {
    app.state::<Library>().more(&shelf_list_key(args.shelf));
    Ok(())
}

fn current_track_urn(store: &Store) -> Option<String> {
    store
        .get(sc_player::NOW_KEY)?
        .value
        .get("track")?
        .as_str()
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
}
