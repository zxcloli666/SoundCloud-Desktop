use sc_app::{App, Store};
use sc_library::{Library, ListKey};
use sc_local::Local;
use sc_player::Player;
use sc_rpc::RpcError;

use super::args::{
    LibraryPlayAllArgs, LibraryPlayAllSource, LibraryPlayPlaylistArgs, LibraryPlayReleaseAlbumArgs,
    LibraryPlaySource, LibraryPlayTrackArgs,
};
use super::controller::LibraryController;
use super::layout::utc_offset_minutes;

pub async fn play_sound(app: App, _: ()) -> Result<bool, RpcError> {
    let genre = app.state::<LibraryController>().hub_genre();
    Ok(app
        .state::<Library>()
        .play_filtered(&ListKey::Likes, None, genre.as_deref(), None, true)
        .await)
}

pub async fn play_track(app: App, args: LibraryPlayTrackArgs) -> Result<bool, RpcError> {
    let player = app.state::<Player>().clone();
    if current_track_urn(app.store()).as_deref() == Some(args.urn.as_str()) {
        player.toggle();
        return Ok(true);
    }
    let controller = app.state::<LibraryController>().clone();
    let library = app.state::<Library>().clone();
    let ok = match args.source {
        LibraryPlaySource::Fresh => {
            let genre = controller.hub_genre();
            library
                .play_filtered(
                    &ListKey::Releases,
                    None,
                    genre.as_deref(),
                    Some(&args.urn),
                    false,
                )
                .await
        }
        LibraryPlaySource::Continue => library.play_history_shelf(&args.urn).await,
        LibraryPlaySource::HubLikes => {
            let genre = controller.hub_genre();
            library
                .play_filtered(
                    &ListKey::Likes,
                    None,
                    genre.as_deref(),
                    Some(&args.urn),
                    false,
                )
                .await
        }
        LibraryPlaySource::HubSuperlikes => {
            let genre = controller.hub_genre();
            library
                .play_filtered(
                    &ListKey::Superlikes,
                    None,
                    genre.as_deref(),
                    Some(&args.urn),
                    false,
                )
                .await
        }
        LibraryPlaySource::HubLocal => app
            .state::<Local>()
            .play(Some(args.urn), Default::default(), None, None, false)
            .is_ok(),
        LibraryPlaySource::Likes => {
            let filter = controller.filter();
            let genres = controller.genres();
            library
                .play_filtered_genres(
                    &ListKey::Likes,
                    non_empty(&filter),
                    &genres,
                    Some(&args.urn),
                    false,
                )
                .await
        }
        LibraryPlaySource::Superlikes => {
            let filter = controller.filter();
            let genres = controller.genres();
            library
                .play_filtered_genres(
                    &ListKey::Superlikes,
                    non_empty(&filter),
                    &genres,
                    Some(&args.urn),
                    false,
                )
                .await
        }
        LibraryPlaySource::Dislikes => {
            library
                .play(&ListKey::Dislikes, Some(&args.urn), false)
                .await
        }
        LibraryPlaySource::History => {
            let start = args.row_id.as_deref().unwrap_or(&args.urn);
            library.play(&ListKey::History, Some(start), false).await
        }
        LibraryPlaySource::StatsTop => {
            let key = ListKey::Stats {
                period: controller.stats_period(),
                offset: utc_offset_minutes(),
            };
            library.play(&key, Some(&args.urn), false).await
        }
    };
    Ok(ok)
}

pub async fn play_all(app: App, args: LibraryPlayAllArgs) -> Result<bool, RpcError> {
    let controller = app.state::<LibraryController>().clone();
    let library = app.state::<Library>().clone();
    let ok = match args.source {
        LibraryPlayAllSource::Fresh => {
            let genre = controller.hub_genre();
            if args.shuffle {
                library
                    .play_filtered(&ListKey::Releases, None, genre.as_deref(), None, true)
                    .await
            } else {
                library
                    .play_ordered(&ListKey::Releases, genre.as_deref())
                    .await
            }
        }
        LibraryPlayAllSource::Superlikes => {
            if args.shuffle {
                library.play(&ListKey::Superlikes, None, true).await
            } else {
                library.play_ordered(&ListKey::Superlikes, None).await
            }
        }
        LibraryPlayAllSource::StatsTop => {
            let key = ListKey::Stats {
                period: controller.stats_period(),
                offset: utc_offset_minutes(),
            };
            if args.shuffle {
                library.play(&key, None, true).await
            } else {
                library.play_ordered(&key, None).await
            }
        }
    };
    Ok(ok)
}

pub async fn queue_fresh(app: App, _: ()) -> Result<bool, RpcError> {
    let genre = app.state::<LibraryController>().hub_genre();
    Ok(app
        .state::<Library>()
        .queue_filtered(&ListKey::Releases, genre.as_deref())
        .await)
}

pub async fn play_playlist(app: App, args: LibraryPlayPlaylistArgs) -> Result<bool, RpcError> {
    let key = ListKey::PlaylistTracks { urn: args.urn };
    Ok(app.state::<Library>().play(&key, None, false).await)
}

pub async fn play_release_album(
    app: App,
    args: LibraryPlayReleaseAlbumArgs,
) -> Result<bool, RpcError> {
    let library = app.state::<Library>();
    if let Some(id) = args.album_id.filter(|s| !s.trim().is_empty()) {
        return Ok(library.play(&ListKey::Album { id }, None, false).await);
    }
    if let Some(urn) = args.sc_playlist_urn.filter(|s| !s.trim().is_empty()) {
        return Ok(library
            .play(&ListKey::PlaylistTracks { urn }, None, false)
            .await);
    }
    Ok(false)
}

pub async fn queue_next(app: App, args: LibraryPlayPlaylistArgs) -> Result<bool, RpcError> {
    let Some(slice) = app.store().get(&format!("track:{}", args.urn)) else {
        return Ok(false);
    };
    let Ok(track) = serde_json::from_value::<sc_model::Track>((*slice.value).clone()) else {
        return Ok(false);
    };
    app.state::<Player>().add_next(vec![track]);
    Ok(true)
}

fn non_empty(value: &str) -> Option<&str> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then_some(trimmed)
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
