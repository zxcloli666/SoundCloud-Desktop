use std::time::Duration;

use sc_app::{App, PickText};
use sc_cache::Cache;
use sc_library::{Library, LibraryToggle, ListKey, TrackDetails};
use sc_lyrics::Lyrics;
use sc_player::Player;
use sc_rpc::RpcError;

use super::args::{
    TrackCommentUrnArgs, TrackEditArgs, TrackHoverArgs, TrackLikeCommentArgs, TrackLyricsOpenArgs,
    TrackMountArgs, TrackPlaySimilarArgs, TrackPostCommentArgs, TrackRetryArgs, TrackRetryScope,
    TrackSeekArgs, TrackSharingArgs, TrackUrnArg,
};
use super::build_hero::read_track;
use super::controller::TrackController;
use super::watch::Dirty;
use crate::ui_collection::save::preload_hover_track;

const HOVER_DELAY: Duration = Duration::from_millis(120);

pub async fn mount(app: App, args: TrackMountArgs) -> Result<(), RpcError> {
    let urn = args.urn.filter(|u| !u.trim().is_empty());
    let controller = app.state::<TrackController>().clone();
    controller.set_mount(&app, urn);
    controller.sync(&app, Dirty::all());
    Ok(())
}

pub async fn retry(app: App, args: TrackRetryArgs) -> Result<(), RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Ok(());
    };
    let library = app.state::<Library>();
    match args.scope {
        TrackRetryScope::Track => library.refresh(&ListKey::Track { urn }),
        TrackRetryScope::Comments => library.refresh(&ListKey::Comments { urn }),
        TrackRetryScope::Related => library.refresh(&ListKey::Related { urn, limit: 10 }),
        TrackRetryScope::Similar => library.refresh(&ListKey::SimilarWave { urn }),
        TrackRetryScope::Lyrics => app.state::<Lyrics>().retry(&urn),
    }
    Ok(())
}

pub async fn play(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Ok(false);
    };
    Ok(app.state::<Library>().toggle_track_play(&urn))
}

pub async fn seek(app: App, args: TrackSeekArgs) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Ok(false);
    };
    Ok(app.state::<Library>().seek_track(&urn, args.seconds))
}

pub async fn toggle_like(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Ok(false);
    };
    let library = app.state::<Library>().clone();
    let liked = library.reaction(&urn).liked;
    Ok(crate::track_download::like_track(&app, &urn, !liked).await)
}

pub async fn toggle_superlike(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Ok(false);
    };
    let library = app.state::<Library>().clone();
    let on = !library.reaction(&urn).superliked;
    Ok(crate::track_download::superlike_track(&app, &urn, on).await)
}

pub async fn like_track(app: App, args: LibraryToggle) -> Result<bool, RpcError> {
    Ok(crate::track_download::like_track(&app, &args.urn, args.on).await)
}

pub async fn superlike_track(app: App, args: LibraryToggle) -> Result<bool, RpcError> {
    Ok(crate::track_download::superlike_track(&app, &args.urn, args.on).await)
}

pub async fn play_next(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Ok(false);
    };
    let Some(track) = read_track(app.store(), &urn) else {
        return Ok(false);
    };
    app.state::<Player>().add_next(vec![track]);
    Ok(true)
}

pub async fn save_offline(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Ok(false);
    };
    Ok(crate::track_download::TrackDownloader::from_app(&app)
        .toggle(&urn)
        .await)
}

pub async fn download(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Ok(false);
    };
    #[cfg(target_os = "android")]
    {
        let downloader = crate::track_download::TrackDownloader::from_app(&app);
        let download_urn = urn.clone();
        let already_saved = downloader.is_saved(&urn);
        let app_bg = app.clone();
        let runtime = app.runtime().clone();
        runtime.spawn(async move {
            let saved = downloader.save(&download_urn).await;
            if saved {
                crate::ui_shell::push_toast(
                    &app_bg,
                    crate::ui_shell::ToastTone::Ok,
                    "menu.downloaded",
                    None,
                );
            }
        });
        Ok(!already_saved)
    }
    #[cfg(not(target_os = "android"))]
    {
        let text = PickText {
            title: Some("Save track".to_owned()),
            label: Some("Audio".to_owned()),
        };
        app.state::<Library>()
            .save_track_pick(&urn, text)
            .await
            .map(|saved| saved.is_some())
    }
}

pub async fn download_cover(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Ok(false);
    };
    let text = PickText {
        title: Some("Save cover".to_owned()),
        label: Some("Image".to_owned()),
    };
    app.state::<Library>()
        .save_cover_pick(&urn, text)
        .await
        .map(|saved| saved.is_some())
}

pub async fn react_moment(
    app: App,
    args: super::args::TrackReactMomentArgs,
) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Ok(false);
    };
    Ok(app
        .state::<Library>()
        .react(&urn, args.second, &args.value_urn)
        .await)
}

pub async fn set_lyrics_open(app: App, args: TrackLyricsOpenArgs) -> Result<(), RpcError> {
    app.state::<TrackController>()
        .set_lyrics_open(&app, args.open, args.tab);
    Ok(())
}

pub async fn post_comment(app: App, args: TrackPostCommentArgs) -> Result<String, RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Err(RpcError::new("no_track", "no track mounted"));
    };
    let player = app.state::<Player>();
    let timestamp = if args.at_playback && player.now().track.as_deref() == Some(urn.as_str()) {
        let sec = player.position();
        (sec > 0.0).then_some((sec * 1000.0).floor() as u32)
    } else {
        None
    };
    app.state::<Library>()
        .post_comment(&urn, &args.body, timestamp)
        .await
}

pub async fn delete_comment(app: App, args: TrackCommentUrnArgs) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Ok(false);
    };
    Ok(app.state::<Library>().delete_comment(&urn, &args.comment))
}

pub async fn like_comment(app: App, args: TrackLikeCommentArgs) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Ok(false);
    };
    Ok(app
        .state::<Library>()
        .like_comment(&urn, &args.comment, args.on)
        .await)
}

pub async fn comments_more(app: App, _: ()) -> Result<(), RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Ok(());
    };
    if !super::build_comments::comments_under_budget(app.store(), &urn) {
        return Ok(());
    }
    app.state::<Library>().more(&ListKey::Comments { urn });
    Ok(())
}

pub async fn play_similar_wave(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Ok(false);
    };
    Ok(app.state::<Library>().play_similar_wave(&urn).await)
}

pub async fn play_similar_item(app: App, args: TrackPlaySimilarArgs) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Ok(false);
    };
    let player = app.state::<Player>();
    if player.now().track.as_deref() == Some(args.urn.as_str()) {
        player.toggle();
        return Ok(true);
    }
    let key = ListKey::SimilarWave { urn };
    Ok(app
        .state::<Library>()
        .play_cluster(&key, args.cluster, &args.urn)
        .await)
}

pub async fn play_related(app: App, args: TrackUrnArg) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Ok(false);
    };
    let player = app.state::<Player>();
    if player.now().track.as_deref() == Some(args.urn.as_str()) {
        player.toggle();
        return Ok(true);
    }
    let key = ListKey::Related { urn, limit: 10 };
    Ok(app
        .state::<Library>()
        .play(&key, Some(&args.urn), false)
        .await)
}

pub async fn hover(app: App, args: TrackHoverArgs) -> Result<(), RpcError> {
    let controller = app.state::<TrackController>().clone();
    let Some(urn) = args.urn.filter(|u| !u.trim().is_empty()) else {
        controller.set_hover_task(None);
        return Ok(());
    };
    let app_bg = app.clone();
    let task = app
        .runtime()
        .spawn(async move {
            tokio::time::sleep(HOVER_DELAY).await;
            preload_hover_track(app_bg.state::<Cache>(), app_bg.store(), &urn);
        })
        .abort_handle();
    controller.set_hover_task(Some(task));
    Ok(())
}

pub async fn edit(app: App, args: TrackEditArgs) -> Result<(), RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Err(RpcError::new("no_track", "no track mounted"));
    };
    let details = TrackDetails {
        title: args.title,
        description: args.description,
        genre: args.genre,
        tags: args.tags,
    };
    app.state::<Library>().track_details(&urn, details).await
}

pub async fn set_sharing(app: App, args: TrackSharingArgs) -> Result<(), RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Err(RpcError::new("no_track", "no track mounted"));
    };
    app.state::<Library>()
        .track_sharing(&urn, args.sharing)
        .await
}

pub async fn delete(app: App, _: ()) -> Result<(), RpcError> {
    let Some(urn) = app.state::<TrackController>().current_urn() else {
        return Err(RpcError::new("no_track", "no track mounted"));
    };
    app.state::<Library>().delete_track(&urn).await
}
