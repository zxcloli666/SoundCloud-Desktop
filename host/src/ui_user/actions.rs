use std::time::Duration;

use sc_app::App;
use sc_cache::Cache;
use sc_library::{BLOCKED_KEY, BlockKind, BlockedArtist, Library, ListKey};
use sc_player::Player;
use sc_rpc::RpcError;
use scd_settings::{DesktopSettings, DesktopSettingsHandle, PinnedArtist};

use super::args::{
    UserAuraArgs, UserGenreArgs, UserHoverArgs, UserMountArgs, UserPlayPlaylistArgs,
    UserPlayTrackArgs, UserQueryArgs, UserRetryArgs, UserRetryScope, UserTabArgs,
};
use super::build_hero::read_user_profile;
use super::build_tabs::active_list_key;
use super::controller::UserController;
use super::types::UserTabId;
use super::watch::Dirty;
use crate::ui_collection::helpers::{current_track_urn, non_empty};
use crate::ui_collection::save::preload_hover_track;
use crate::ui_library::layout::{AuthSnap, read_list, read_slice};
use crate::ui_shell::{ToastTone, push_toast};

pub async fn mount(app: App, args: UserMountArgs) -> Result<(), RpcError> {
    let controller = app.state::<UserController>().clone();
    controller.set_mount(args.urn);
    controller.sync(&app, Dirty::all());
    Ok(())
}

pub async fn retry(app: App, args: UserRetryArgs) -> Result<(), RpcError> {
    let (Some(urn), tab, query, _, _) = app.state::<UserController>().active_state() else {
        return Ok(());
    };
    let library = app.state::<Library>();
    match args.scope {
        UserRetryScope::Profile => {
            library.refresh(&ListKey::User { urn: urn.clone() });
            library.refresh(&ListKey::UserExtra { urn });
        }
        UserRetryScope::Tab => {
            library.refresh(&active_list_key(&urn, tab, &query));
        }
    }
    Ok(())
}

pub async fn set_tab(app: App, args: UserTabArgs) -> Result<(), RpcError> {
    let controller = app.state::<UserController>().clone();
    controller.set_tab(args.tab);
    controller.sync(
        &app,
        Dirty {
            tabs: true,
            tracks: matches!(
                args.tab,
                UserTabId::Popular | UserTabId::Tracks | UserTabId::Likes
            ),
            playlists: args.tab == UserTabId::Playlists,
            connections: matches!(args.tab, UserTabId::Followers | UserTabId::Following),
            play: true,
            ..Default::default()
        },
    );
    Ok(())
}

pub async fn set_query(app: App, args: UserQueryArgs) -> Result<(), RpcError> {
    let controller = app.state::<UserController>().clone();
    controller.set_query(args.query);
    let (_, tab, _, _, _) = controller.active_state();
    controller.sync(
        &app,
        Dirty {
            tabs: true,
            tracks: matches!(tab, UserTabId::Popular | UserTabId::Tracks),
            playlists: tab == UserTabId::Playlists,
            play: true,
            ..Default::default()
        },
    );
    Ok(())
}

pub async fn more(app: App, _: ()) -> Result<(), RpcError> {
    let (Some(urn), tab, query, _, _) = app.state::<UserController>().active_state() else {
        return Ok(());
    };
    app.state::<Library>()
        .more(&active_list_key(&urn, tab, &query));
    Ok(())
}

pub async fn toggle_follow(app: App, _: ()) -> Result<bool, RpcError> {
    let controller = app.state::<UserController>().clone();
    let Some(urn) = controller.current_urn() else {
        return Ok(false);
    };
    let auth = read_slice::<AuthSnap>(app.store(), sc_auth::SLICE_KEY);
    if !auth.logged_in {
        push_toast(&app, ToastTone::Warn, "people.signed_out", None);
        return Ok(false);
    }
    let library = app.state::<Library>();
    let next = !library.reaction(&urn).followed;
    if !controller.try_begin_follow() {
        return Ok(false);
    }
    controller.sync(
        &app,
        Dirty {
            follow: true,
            ..Default::default()
        },
    );
    let ok = library.follow(&urn, next).await;
    controller.end_follow();
    controller.sync(
        &app,
        Dirty {
            follow: true,
            ..Default::default()
        },
    );
    if !ok {
        push_toast(&app, ToastTone::Bad, "people.follow_failed", None);
    }
    Ok(ok)
}

pub async fn toggle_pin(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<UserController>().current_urn() else {
        return Ok(false);
    };
    let Some(profile) = read_user_profile(app.store(), &urn) else {
        return Ok(false);
    };
    let desktop = read_slice::<DesktopSettings>(app.store(), scd_settings::SLICE_KEY);
    let handle = app.state::<DesktopSettingsHandle>();
    if desktop.pinned_artists.iter().any(|p| p.id == urn) {
        handle.unpin_artist(&urn);
        push_toast(&app, ToastTone::Ok, "people.unpinned", None);
        return Ok(false);
    }
    handle.pin_artist(PinnedArtist {
        id: profile.user.urn.clone(),
        name: profile.user.username,
        avatar_url: non_empty(profile.user.avatar_url.as_deref()),
        path: format!("/user/{}", profile.user.urn),
    });
    push_toast(&app, ToastTone::Ok, "people.pinned", None);
    Ok(true)
}

pub async fn toggle_block(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(urn) = app.state::<UserController>().current_urn() else {
        return Ok(false);
    };
    let Some(profile) = read_user_profile(app.store(), &urn) else {
        return Ok(false);
    };
    let blocked = read_slice::<Vec<BlockedArtist>>(app.store(), BLOCKED_KEY);
    let is_blocked = blocked
        .iter()
        .any(|entry| entry.kind == BlockKind::User && entry.id == profile.user.urn);
    let library = app.state::<Library>();
    if is_blocked {
        let ok = library.unblock(BlockKind::User, &profile.user.urn).await;
        if ok {
            push_toast(
                &app,
                ToastTone::Ok,
                "people.unblocked",
                Some(profile.user.username),
            );
        } else {
            push_toast(&app, ToastTone::Bad, "people.block_failed", None);
        }
        return Ok(!ok);
    }
    let bare_id = profile
        .user
        .urn
        .rsplit(':')
        .next()
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| profile.user.id.to_string());
    let entry = BlockedArtist {
        kind: BlockKind::User,
        id: profile.user.urn.clone(),
        name: profile.user.username.clone(),
        avatar_url: profile.user.avatar_url.clone(),
        sc_user_ids: vec![bare_id],
        created_at: None,
    };
    let ok = library.block(entry).await;
    if ok {
        push_toast(
            &app,
            ToastTone::Ok,
            "people.blocked",
            Some(profile.user.username),
        );
    } else {
        push_toast(&app, ToastTone::Bad, "people.block_failed", None);
    }
    Ok(ok)
}

pub async fn set_aura(app: App, args: UserAuraArgs) -> Result<bool, RpcError> {
    match app
        .state::<Library>()
        .set_aura(&args.aura_id, args.custom_hex)
        .await
    {
        Ok(saved) => Ok(saved),
        Err(error) => {
            push_toast(&app, ToastTone::Bad, "people.aura_failed", None);
            Err(error)
        }
    }
}

pub async fn set_soundprint_genre(app: App, args: UserGenreArgs) -> Result<(), RpcError> {
    let controller = app.state::<UserController>().clone();
    controller.set_soundprint_genre(args.genre);
    controller.sync(
        &app,
        Dirty {
            my_music: true,
            ..Default::default()
        },
    );
    Ok(())
}

pub async fn play_all(app: App, _: ()) -> Result<bool, RpcError> {
    let (Some(urn), tab, query, _, _) = app.state::<UserController>().active_state() else {
        return Ok(false);
    };
    let key = if matches!(
        tab,
        UserTabId::Popular | UserTabId::Tracks | UserTabId::Likes
    ) {
        active_list_key(&urn, tab, &query)
    } else {
        ListKey::UserPopular { urn }
    };
    if let Some(cur) = current_track_urn(app.store())
        && read_list(app.store(), &key).items.iter().any(|u| u == &cur)
    {
        app.state::<Player>().toggle();
        return Ok(true);
    }
    Ok(app
        .state::<Library>()
        .toggle_collection_play(&key, None, false)
        .await)
}

pub async fn play_track(app: App, args: UserPlayTrackArgs) -> Result<bool, RpcError> {
    let (Some(urn), tab, query, _, _) = app.state::<UserController>().active_state() else {
        return Ok(false);
    };
    let key = active_list_key(&urn, tab, &query);
    let list = read_list(app.store(), &key);
    let Some(clicked_urn) = list.items.get(args.index) else {
        return Ok(false);
    };
    if current_track_urn(app.store()).as_deref() == Some(clicked_urn.as_str()) {
        app.state::<Player>().toggle();
        return Ok(true);
    }
    Ok(app.state::<Library>().play_at(&key, None, args.index).await)
}

pub async fn play_playlist(app: App, args: UserPlayPlaylistArgs) -> Result<bool, RpcError> {
    let key = ListKey::PlaylistTracks { urn: args.urn };
    Ok(app.state::<Library>().play(&key, None, false).await)
}

pub async fn hover(app: App, args: UserHoverArgs) -> Result<(), RpcError> {
    let controller = app.state::<UserController>().clone();
    let Some(urn) = args.urn.filter(|u| !u.trim().is_empty()) else {
        controller.set_hover_task(None);
        return Ok(());
    };
    let app_clone = app.clone();
    let task = app
        .runtime()
        .spawn(async move {
            tokio::time::sleep(Duration::from_millis(150)).await;
            preload_hover_track(app_clone.state::<Cache>(), app_clone.store(), &urn);
        })
        .abort_handle();
    controller.set_hover_task(Some(task));
    Ok(())
}
