use sc_app::App;
use sc_library::{Library, ListKey, SearchBox, SearchMode, SearchSource, StripKind};
use sc_player::PlayerPreviewStop;
use sc_rpc::RpcError;

use super::args::{
    SearchGenreArgs, SearchKindArgs, SearchMoreArgs, SearchMoreScope, SearchMountArgs,
    SearchQueryArgs, SearchRetryArgs, SearchRetryScope,
};
use super::build::{active_query, strip_key};
use super::controller::SearchController;
use super::display::read_search_state;

pub async fn mount(app: App, args: SearchMountArgs) -> Result<(), RpcError> {
    let controller = app.state::<SearchController>().clone();
    controller.set_mounted(args.mounted);
    if !args.mounted {
        let _ = app
            .dispatch_args(
                "preview.stop",
                PlayerPreviewStop {
                    fade_ms: 200,
                    kind: Some(sc_player::PlayerPreviewKind::Moment),
                },
            )
            .await;
    }
    controller.sync(&app);
    Ok(())
}

pub async fn set_kind(app: App, args: SearchKindArgs) -> Result<(), RpcError> {
    let controller = app.state::<SearchController>().clone();
    controller.set_kind(args.kind);
    controller.push_all(app.store());
    Ok(())
}

pub async fn pick_genre(app: App, args: SearchGenreArgs) -> Result<(), RpcError> {
    let library = app.state::<Library>().clone();
    library.set_search_prefs(Some(SearchMode::Vibe), None, None);
    library.type_query(SearchBox::Search, &args.genre, true);
    app.state::<SearchController>().sync(&app);
    Ok(())
}

pub(crate) fn run_query(app: &App, query: &str) {
    let library = app.state::<Library>().clone();
    library.type_query(SearchBox::Search, query, true);
    app.state::<SearchController>().sync(app);
}

pub async fn pick_history(app: App, args: SearchQueryArgs) -> Result<(), RpcError> {
    run_query(&app, &args.query);
    Ok(())
}

pub async fn more(app: App, args: SearchMoreArgs) -> Result<(), RpcError> {
    let search = read_search_state(app.store());
    let (q, searching) = active_query(&search);
    if !searching {
        return Ok(());
    }
    let library = app.state::<Library>();
    let key = match args.scope {
        SearchMoreScope::Tracks => ListKey::SearchTracks {
            mode: search.prefs.mode,
            q,
            user: None,
        },
        SearchMoreScope::Lyrics => ListKey::SearchLyrics { q },
        SearchMoreScope::Playlists => ListKey::SearchPlaylists { q, user: None },
    };
    library.more(&key);
    Ok(())
}

pub async fn retry(app: App, args: SearchRetryArgs) -> Result<(), RpcError> {
    let controller = app.state::<SearchController>().clone();
    if args.scope == SearchRetryScope::Link {
        controller.retry_link(&app);
        return Ok(());
    }
    let search = read_search_state(app.store());
    let (q, searching) = active_query(&search);
    if !searching {
        return Ok(());
    }
    let library = app.state::<Library>();
    match args.scope {
        SearchRetryScope::Tracks => {
            library.refresh(&ListKey::SearchTracks {
                mode: search.prefs.mode,
                q: q.clone(),
                user: None,
            });
            if search.prefs.mode == SearchMode::Soundcloud {
                library.refresh(&strip_key(SearchSource::Soundcloud, StripKind::Users, &q));
                library.refresh(&strip_key(
                    SearchSource::Soundcloud,
                    StripKind::Playlists,
                    &q,
                ));
            }
        }
        SearchRetryScope::Lyrics => library.refresh(&ListKey::SearchLyrics { q }),
        SearchRetryScope::Strips => match search.prefs.mode {
            SearchMode::Catalog => {
                for kind in [
                    StripKind::Artists,
                    StripKind::Users,
                    StripKind::Playlists,
                    StripKind::Albums,
                ] {
                    library.refresh(&strip_key(SearchSource::Catalog, kind, &q));
                }
            }
            SearchMode::Soundcloud => {
                library.refresh(&strip_key(SearchSource::Soundcloud, StripKind::Users, &q));
                library.refresh(&strip_key(
                    SearchSource::Soundcloud,
                    StripKind::Playlists,
                    &q,
                ));
            }
            SearchMode::Vibe => {}
        },
        SearchRetryScope::Albums => {
            library.refresh(&strip_key(SearchSource::Catalog, StripKind::Albums, &q));
        }
        SearchRetryScope::Playlists => {
            library.refresh(&ListKey::SearchPlaylists {
                q: q.clone(),
                user: None,
            });
            library.refresh(&strip_key(SearchSource::Catalog, StripKind::Playlists, &q));
        }
        SearchRetryScope::Vibe => {
            library.reset(&ListKey::SearchTracks {
                mode: SearchMode::Vibe,
                q,
                user: None,
            });
        }
        SearchRetryScope::Link => {}
    }
    Ok(())
}

pub async fn clear_link(app: App, _: ()) -> Result<(), RpcError> {
    let library = app.state::<Library>().clone();
    library.type_query(SearchBox::Search, "", true);
    app.state::<SearchController>().sync(&app);
    Ok(())
}
