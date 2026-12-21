use sc_app::{App, Builder};
use sc_library::{ClusterId, Library, ListKey, RandomKind, TERRITORY_CAP};
use sc_player::Player;
use sc_rpc::RpcError;

use super::args::{
    DiscoverAlbumKindArgs, DiscoverAlbumModeArgs, DiscoverAlbumSortArgs, DiscoverArtistSortArgs,
    DiscoverArtistTagArgs, DiscoverAtlasBoxArgs, DiscoverChartsPlayArgs, DiscoverChartsWindowArgs,
    DiscoverGenreArgs, DiscoverIdArgs, DiscoverMountArgs, DiscoverPlayStationItemArgs,
    DiscoverPlayTerritoryArgs, DiscoverQueryArgs, DiscoverRetryArgs, DiscoverRetryScope,
    DiscoverStationTabArgs, DiscoverTabArgs,
};
use super::build::{build_stations, tab_cluster};
use super::build_territory::vibe_key;
use super::controller::DiscoverController;
use super::types::{DiscoverSpotlightItem, DiscoverStationTab, DiscoverTab};
use crate::ui_collection::helpers::current_track_urn;

type Done = Result<(), RpcError>;
type Answer = Result<bool, RpcError>;

pub(crate) fn register(app: &mut Builder, ctrl: DiscoverController) {
    let c = ctrl.clone();
    app.method(
        "ui.discover_mount",
        move |app: App, args: DiscoverMountArgs| {
            let c = c.clone();
            async move {
                c.set_mounted(&app, args.mounted);
                Done::Ok(())
            }
        },
    );

    let c = ctrl.clone();
    app.method(
        "ui.discover_set_atlas_box",
        move |app: App, args: DiscoverAtlasBoxArgs| {
            let c = c.clone();
            async move {
                c.set_atlas_box(&app, args.width, args.height);
                Done::Ok(())
            }
        },
    );

    let c = ctrl.clone();
    app.method(
        "ui.discover_select_genre",
        move |app: App, args: DiscoverGenreArgs| {
            let c = c.clone();
            async move {
                c.select_genre(&app, args.genre);
                Done::Ok(())
            }
        },
    );

    let c = ctrl.clone();
    app.method(
        "ui.discover_play_territory",
        move |app: App, args: DiscoverPlayTerritoryArgs| {
            let c = c.clone();
            async move {
                let Some((query, in_taste)) = c.active_node_info(&app) else {
                    return Answer::Ok(false);
                };
                let lib = app.state::<Library>();
                let ok = if in_taste {
                    lib.play_genre_shelf(&query, args.urn.as_deref())
                } else {
                    lib.play_list_slice(&vibe_key(&query), args.urn.as_deref(), TERRITORY_CAP)
                };
                Answer::Ok(ok)
            }
        },
    );

    app.method("ui.discover_play_wave", |app: App, _: ()| async move {
        Answer::Ok(app.state::<Library>().play_station(ClusterId::Wave).await)
    });

    let c = ctrl.clone();
    app.method("ui.discover_surprise", move |app: App, _: ()| {
        let c = c.clone();
        async move {
            if !c.begin_surprise(&app) {
                return Result::<Option<String>, RpcError>::Ok(None);
            }
            let kind = match c.current_tab() {
                DiscoverTab::Albums => RandomKind::Album,
                DiscoverTab::Artists => RandomKind::Artist,
            };
            let id = app.state::<Library>().random(kind).await;
            c.end_surprise(&app);
            let route = id.map(|picked| {
                let prefix = match kind {
                    RandomKind::Album => "/album/",
                    RandomKind::Artist => "/artist/",
                };
                format!("{prefix}{picked}")
            });
            Result::<Option<String>, RpcError>::Ok(route)
        }
    });

    app.method("ui.discover_play_featured", |app: App, _: ()| async move {
        Answer::Ok(app.state::<Library>().play_featured().await)
    });

    let c = ctrl.clone();
    app.method(
        "ui.discover_set_station_tab",
        move |app: App, args: DiscoverStationTabArgs| {
            let c = c.clone();
            async move {
                c.set_station_tab(&app, args.tab);
                Done::Ok(())
            }
        },
    );

    app.method(
        "ui.discover_play_station_item",
        |app: App, args: DiscoverPlayStationItemArgs| async move {
            let lib = app.state::<Library>();
            if args.tab == DiscoverStationTab::Spotlight {
                let view = build_stations(app.store(), Some(DiscoverStationTab::Spotlight));
                let is_album = view.spotlight.iter().any(|item| match item {
                    DiscoverSpotlightItem::Album { album } => album.id == args.id,
                    DiscoverSpotlightItem::Artist { .. } => false,
                });
                let ok = if is_album {
                    lib.play_album(&args.id).await
                } else {
                    lib.play_artist(&args.id, None).await
                };
                return Answer::Ok(ok);
            }
            let Some(cluster) = tab_cluster(args.tab) else {
                return Answer::Ok(false);
            };
            Answer::Ok(
                lib.play_cluster(&ListKey::HomeWave, cluster, &args.id)
                    .await,
            )
        },
    );

    app.method(
        "ui.discover_play_album",
        |app: App, args: DiscoverIdArgs| async move {
            Answer::Ok(app.state::<Library>().play_album(&args.id).await)
        },
    );

    app.method(
        "ui.discover_play_artist",
        |app: App, args: DiscoverIdArgs| async move {
            Answer::Ok(app.state::<Library>().play_artist(&args.id, None).await)
        },
    );

    let c = ctrl.clone();
    app.method(
        "ui.discover_charts_window",
        move |app: App, args: DiscoverChartsWindowArgs| {
            let c = c.clone();
            async move {
                c.set_charts_window(&app, args.window);
                Done::Ok(())
            }
        },
    );

    let c = ctrl.clone();
    app.method(
        "ui.discover_charts_play",
        move |app: App, args: DiscoverChartsPlayArgs| {
            let c = c.clone();
            async move {
                let tracks = c.charts_tracks(&app);
                let Some(track) = tracks.get(args.index).cloned() else {
                    return Answer::Ok(false);
                };
                if current_track_urn(app.store()).as_deref() == Some(track.urn.as_str()) {
                    app.state::<Player>().toggle();
                    return Answer::Ok(true);
                }
                app.state::<Player>().play(track, Some(tracks), None);
                Answer::Ok(true)
            }
        },
    );

    register_catalog(app, ctrl);
}

fn register_catalog(app: &mut Builder, ctrl: DiscoverController) {
    let c = ctrl.clone();
    app.method(
        "ui.discover_set_tab",
        move |app: App, args: DiscoverTabArgs| {
            let c = c.clone();
            async move {
                c.set_tab(&app, args.tab);
                Done::Ok(())
            }
        },
    );

    let c = ctrl.clone();
    app.method(
        "ui.discover_set_query",
        move |app: App, args: DiscoverQueryArgs| {
            let c = c.clone();
            async move {
                c.set_query(&app, args.query);
                Done::Ok(())
            }
        },
    );

    let c = ctrl.clone();
    app.method(
        "ui.discover_set_album_mode",
        move |app: App, args: DiscoverAlbumModeArgs| {
            let c = c.clone();
            async move {
                c.set_album_mode(&app, args.mode);
                Done::Ok(())
            }
        },
    );

    let c = ctrl.clone();
    app.method(
        "ui.discover_set_album_kind",
        move |app: App, args: DiscoverAlbumKindArgs| {
            let c = c.clone();
            async move {
                c.set_album_kind(&app, args.kind);
                Done::Ok(())
            }
        },
    );

    let c = ctrl.clone();
    app.method(
        "ui.discover_set_album_sort",
        move |app: App, args: DiscoverAlbumSortArgs| {
            let c = c.clone();
            async move {
                c.set_album_sort(&app, args.sort);
                Done::Ok(())
            }
        },
    );

    let c = ctrl.clone();
    app.method(
        "ui.discover_set_artist_sort",
        move |app: App, args: DiscoverArtistSortArgs| {
            let c = c.clone();
            async move {
                c.set_artist_sort(&app, args.sort);
                Done::Ok(())
            }
        },
    );

    let c = ctrl.clone();
    app.method(
        "ui.discover_set_artist_tag",
        move |app: App, args: DiscoverArtistTagArgs| {
            let c = c.clone();
            async move {
                c.set_artist_tag(&app, args.tag);
                Done::Ok(())
            }
        },
    );

    let c = ctrl.clone();
    app.method("ui.discover_more", move |app: App, _: ()| {
        let c = c.clone();
        async move {
            app.state::<Library>().more(&c.active_catalog_key());
            Done::Ok(())
        }
    });

    let c = ctrl;
    app.method(
        "ui.discover_retry",
        move |app: App, args: DiscoverRetryArgs| {
            let c = c.clone();
            async move {
                let lib = app.state::<Library>();
                match args.scope {
                    DiscoverRetryScope::Atlas => {
                        lib.refresh(&ListKey::DiscoverSummary);
                        lib.refresh(&ListKey::DiscoverFeed);
                    }
                    DiscoverRetryScope::Territory => {
                        if let Some(key) = c.current_vibe_key() {
                            lib.refresh(&key);
                        } else {
                            lib.refresh(&ListKey::DiscoverFeed);
                        }
                    }
                    DiscoverRetryScope::Stations => {
                        lib.refresh(&ListKey::HomeWave);
                        lib.refresh(&ListKey::DiscoverSpotlight { limit: None });
                    }
                    DiscoverRetryScope::Catalog => {
                        lib.refresh(&c.active_catalog_key());
                    }
                }
                Done::Ok(())
            }
        },
    );
}
