use std::collections::HashSet;
use std::sync::PoisonError;
use std::time::{SystemTime, UNIX_EPOCH};

use sc_api::Api;
use sc_app::App;
use sc_cache::{Ask, Cache, Entry, LimitArgs, Priority, PurgeArgs};
use sc_local::{Local, LocalPlayScope};
use sc_model::Track;
use sc_player::Player;
use sc_rpc::RpcError;
use sc_settings::SettingsHandle;

use crate::track_ask::track_ask;
use crate::ui_shell::{ToastTone, push_toast};

use super::args::{
    OfflineClearArgs, OfflineExportCachedArgs, OfflineLimitArgs, OfflinePlayArgs,
    OfflineReorderArgs, OfflineUrnArgs,
};
use super::controller::OfflineController;
use super::types::{OfflineErrorCode, OfflineSection};

pub(crate) async fn play(app: App, args: OfflinePlayArgs) -> Result<(), RpcError> {
    let controller = app.state::<OfflineController>().clone();
    let (section, mut queue) = {
        let d = controller
            .data
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        (
            d.section,
            d.playable_tracks
                .iter()
                .map(|t| (**t).clone())
                .collect::<Vec<_>>(),
        )
    };
    if section == OfflineSection::Local {
        return app
            .state::<Local>()
            .play(args.urn, LocalPlayScope::View, None, None, args.shuffle);
    }
    if queue.is_empty() {
        return Ok(());
    }
    if args.shuffle && queue.len() > 1 {
        shuffle_slice(&mut queue);
    }
    let first = match args.urn {
        Some(urn) => queue
            .iter()
            .find(|t| t.urn == urn)
            .cloned()
            .unwrap_or_else(|| queue[0].clone()),
        None => queue[0].clone(),
    };
    app.state::<Player>().play(first, Some(queue), None);
    Ok(())
}

pub(crate) async fn toggle_track(app: App, args: OfflineUrnArgs) -> Result<bool, RpcError> {
    Ok(crate::track_download::TrackDownloader::from_app(&app)
        .toggle(&args.urn)
        .await)
}

pub(crate) async fn download_track(app: App, args: OfflineUrnArgs) -> Result<(), RpcError> {
    let controller = app.state::<OfflineController>().clone();
    let ask = {
        let d = controller
            .data
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        ask_of(d.track_by_urn.get(&args.urn).map(|t| t.as_ref()))
    };
    let cache = app.state::<Cache>().clone();
    let track_download = !cache.is_pinned(&args.urn) && !cache.is_cached(&args.urn);
    if track_download {
        crate::track_download::mark_offline_download_intent(&args.urn);
    }
    let req = cache.request_for(&args.urn, &ask, Priority::Playback, false);
    if let Err(error) = cache.save_offline(req, false).await {
        if track_download {
            crate::track_download::clear_offline_download_intent(&args.urn);
        }
        return Err(RpcError::new("cache", error));
    }
    controller.refresh_inventory(&app).await;
    Ok(())
}

pub(crate) async fn refetch_track(app: App, args: OfflineUrnArgs) -> Result<(), RpcError> {
    let controller = app.state::<OfflineController>().clone();
    let ask = {
        let d = controller
            .data
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        ask_of(d.track_by_urn.get(&args.urn).map(|t| t.as_ref()))
    };
    let cache = app.state::<Cache>().clone();
    crate::track_download::mark_offline_download_intent(&args.urn);
    let req = cache.request_for(&args.urn, &ask, Priority::Playback, true);
    if let Err(error) = cache.save_offline(req, true).await {
        crate::track_download::clear_offline_download_intent(&args.urn);
        return Err(RpcError::new("cache", error));
    }
    controller.refresh_inventory(&app).await;
    Ok(())
}

pub(crate) async fn remove_track(app: App, args: OfflineUrnArgs) -> Result<bool, RpcError> {
    let cache = app.state::<Cache>().clone();
    let urn = args.urn;
    let removed = tokio::task::spawn_blocking(move || cache.remove_cached(&urn))
        .await
        .map_err(|e| RpcError::new("cache", e.to_string()))?;
    app.state::<OfflineController>()
        .refresh_inventory(&app)
        .await;
    Ok(removed)
}

pub(crate) async fn reorder(app: App, args: OfflineReorderArgs) -> Result<(), RpcError> {
    app.state::<Cache>().offline_save_order(args.urns);
    app.state::<OfflineController>()
        .refresh_inventory(&app)
        .await;
    Ok(())
}

pub(crate) async fn start_cache_likes(app: App, _: ()) -> Result<usize, RpcError> {
    let controller = app.state::<OfflineController>().clone();
    let needs_load = controller
        .data
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .liked_tracks
        .is_empty();
    if needs_load {
        controller.refresh_inventory(&app).await;
    }
    let entries: Vec<Entry> = {
        let d = controller
            .data
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let cached: HashSet<&str> = d.inventory.iter().map(|i| i.urn.as_str()).collect();
        d.liked_tracks
            .iter()
            .filter(|t| !cached.contains(t.urn.as_str()))
            .map(|t| Entry {
                urn: t.urn.clone(),
                ask: ask_of(Some(t.as_ref())),
            })
            .collect()
    };
    if entries.is_empty() {
        return Ok(0);
    }
    let count = entries.len();
    let cache = app.state::<Cache>().clone();
    cache
        .begin_bulk_cache("likes".into(), count as u32)
        .map_err(|busy| RpcError::new("busy", busy))?;
    tokio::spawn(async move {
        cache.run_bulk_cache(entries).await;
    });
    Ok(count)
}

pub(crate) async fn clear_cache(app: App, args: OfflineClearArgs) -> Result<(), RpcError> {
    let controller = app.state::<OfflineController>().clone();
    {
        let mut d = controller
            .data
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        d.clearing = true;
        d.storage_error = None;
    }
    controller.publish_view_only(&app);
    let cache = app.state::<Cache>().clone();
    let result = tokio::task::spawn_blocking(move || {
        if args.liked {
            cache.clear_liked_cache();
        } else {
            cache.clear_cache();
        }
    })
    .await;
    {
        let mut d = controller
            .data
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        d.clearing = false;
        if result.is_err() {
            d.storage_error = Some(OfflineErrorCode::ClearCacheFailed);
        }
    }
    controller.refresh_inventory(&app).await;
    Ok(())
}

pub(crate) async fn set_limit(app: App, args: OfflineLimitArgs) -> Result<(), RpcError> {
    app.state::<SettingsHandle>()
        .update(|s| {
            s.audio_cache_limit_mb = args.limit_mb;
            Ok(())
        })
        .map_err(|msg| RpcError::new(RpcError::BAD_ARGS, msg))?;
    if args.limit_mb > 0 {
        if app
            .dispatch_args(
                "cache.enforce_limit",
                LimitArgs {
                    limit_mb: args.limit_mb as u64,
                },
            )
            .await
            .is_err()
        {
            push_toast(&app, ToastTone::Bad, "cache.clear_failed", None);
        }
    } else if args.limit_mb < 0
        && app
            .dispatch_args("cache.purge_played", PurgeArgs { keep_urn: None })
            .await
            .is_err()
    {
        push_toast(&app, ToastTone::Bad, "cache.clear_failed", None);
    }
    app.state::<OfflineController>()
        .refresh_inventory(&app)
        .await;
    Ok(())
}

pub(crate) async fn try_online(app: App, _: ()) -> Result<bool, RpcError> {
    let api = app.state::<Api>();
    api.request_probe(true);
    let hosts = api.hosts().borrow().clone();
    let online = !hosts.offline || hosts.reachable;
    if online && hosts.offline_bypass {
        api.set_offline_bypass(false);
    }
    Ok(online)
}

pub(crate) async fn export_cached(
    app: App,
    args: OfflineExportCachedArgs,
) -> Result<bool, RpcError> {
    match app
        .state::<sc_library::Library>()
        .export_cached_pick(
            "Cached",
            args.format,
            args.effects,
            args.dialog.unwrap_or_default(),
        )
        .await
    {
        Ok(started) => Ok(started),
        Err(err) => {
            push_toast(&app, ToastTone::Bad, "library.export_failed", None);
            Err(err)
        }
    }
}

fn ask_of(track: Option<&Track>) -> Ask {
    track.map_or_else(Ask::default, track_ask)
}

fn shuffle_slice<T>(items: &mut [T]) {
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
