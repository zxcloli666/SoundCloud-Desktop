use std::sync::PoisonError;

use sc_app::App;
use sc_cache::Cache;
use sc_local::{
    Local, LocalFilter, LocalFilterArg, LocalOpenPlaylistArg, LocalQueryArg, LocalSort,
    LocalSortArg,
};
use sc_rpc::RpcError;

use super::args::{
    OfflineFilterArgs, OfflineMountArgs, OfflineQueryArgs, OfflineScopeArgs, OfflineSectionArgs,
    OfflineSortArgs,
};
use super::controller::OfflineController;
use super::types::{OfflineFilterMode, OfflineSection, OfflineSortMode};

pub(crate) async fn mount(app: App, args: OfflineMountArgs) -> Result<(), RpcError> {
    let controller = app.state::<OfflineController>().clone();
    if !args.active {
        controller.unmount();
        return Ok(());
    }
    let (was_mounted, check_local) = {
        let mut d = controller
            .data
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let was_mounted = d.mounted;
        d.mounted = true;
        if let Some(scope) = args.collection {
            d.section = OfflineSection::Playlists;
            d.open_scope = Some(scope);
            d.user_picked_section = true;
        } else if let Some(section) = args.section {
            d.section = section;
            d.open_scope = None;
            d.user_picked_section = true;
        }
        (was_mounted, d.section == OfflineSection::Local)
    };
    if was_mounted {
        controller.publish_all(&app, true);
    } else {
        controller.refresh_inventory(&app).await;
    }
    if check_local {
        let local = app.state::<Local>().clone();
        tokio::spawn(async move {
            let _ = local.check_missing().await;
        });
    }
    Ok(())
}

pub(crate) async fn refresh(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<OfflineController>()
        .refresh_inventory(&app)
        .await;
    Ok(())
}

pub(crate) async fn set_section(app: App, args: OfflineSectionArgs) -> Result<(), RpcError> {
    let controller = app.state::<OfflineController>().clone();
    {
        let mut d = controller
            .data
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        d.section = args.section;
        d.user_picked_section = true;
        d.open_scope = None;
    }
    let _ = app
        .dispatch_args("local.open_playlist", LocalOpenPlaylistArg { id: None })
        .await;
    controller.publish_all(&app, true);
    if args.section == OfflineSection::Local {
        let local = app.state::<Local>().clone();
        tokio::spawn(async move {
            let _ = local.check_missing().await;
        });
    }
    Ok(())
}

pub(crate) async fn open_collection(app: App, args: OfflineScopeArgs) -> Result<(), RpcError> {
    let controller = app.state::<OfflineController>().clone();
    {
        let mut d = controller
            .data
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if args.scope.is_some() {
            d.section = OfflineSection::Playlists;
            d.user_picked_section = true;
        }
        d.open_scope = args.scope;
    }
    controller.publish_all(&app, true);
    Ok(())
}

pub(crate) async fn remove_collection(app: App, args: OfflineScopeArgs) -> Result<usize, RpcError> {
    let controller = app.state::<OfflineController>().clone();
    let scope = args.scope.or_else(|| {
        controller
            .data
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .open_scope
            .clone()
    });
    let Some(scope) = scope else {
        return Ok(0);
    };
    {
        let mut d = controller
            .data
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if d.open_scope.as_deref() == Some(scope.as_str()) {
            d.open_scope = None;
        }
    }
    let cache = app.state::<Cache>().clone();
    let removed = tokio::task::spawn_blocking(move || cache.remove_collection_and_orphans(&scope))
        .await
        .map_err(|e| RpcError::new("offline", e.to_string()))?;
    controller.refresh_inventory(&app).await;
    Ok(removed)
}

pub(crate) async fn set_query(app: App, args: OfflineQueryArgs) -> Result<(), RpcError> {
    let controller = app.state::<OfflineController>().clone();
    {
        let mut d = controller
            .data
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        d.query = args.query.clone();
    }
    let _ = app
        .dispatch_args("local.set_query", LocalQueryArg { query: args.query })
        .await;
    controller.publish_view_only(&app);
    Ok(())
}

pub(crate) async fn set_sort(app: App, args: OfflineSortArgs) -> Result<(), RpcError> {
    let controller = app.state::<OfflineController>().clone();
    {
        let mut d = controller
            .data
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        d.sort = args.sort;
    }
    let local_sort = match args.sort {
        OfflineSortMode::Custom => LocalSort::Custom,
        OfflineSortMode::Recent => LocalSort::Recent,
        OfflineSortMode::Title => LocalSort::Title,
        OfflineSortMode::Artist => LocalSort::Artist,
        OfflineSortMode::Duration => LocalSort::Duration,
        OfflineSortMode::Size => LocalSort::Size,
    };
    let _ = app
        .dispatch_args("local.set_sort", LocalSortArg { sort: local_sort })
        .await;
    controller.publish_view_only(&app);
    Ok(())
}

pub(crate) async fn set_filter(app: App, args: OfflineFilterArgs) -> Result<(), RpcError> {
    let controller = app.state::<OfflineController>().clone();
    {
        let mut d = controller
            .data
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        d.filter = args.filter;
    }
    let local_filter = match args.filter {
        OfflineFilterMode::All => LocalFilter::All,
        OfflineFilterMode::Cached => LocalFilter::Available,
        OfflineFilterMode::Missing => LocalFilter::Missing,
    };
    let _ = app
        .dispatch_args(
            "local.set_filter",
            LocalFilterArg {
                filter: local_filter,
            },
        )
        .await;
    controller.publish_view_only(&app);
    Ok(())
}
