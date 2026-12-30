use std::time::Duration;

use sc_app::App;
use sc_library::{BLOCKED_KEY, BlockKind, BlockedArtist, Library, ListKey, TracksSort};
use sc_player::Player;
use sc_rpc::RpcError;
use scd_settings::{DesktopSettings, DesktopSettingsHandle, PinnedArtist};

use super::args::{
    ArtistHoverArgs, ArtistMountArgs, ArtistPlayTrackArgs, ArtistPlayWaveItemArgs, ArtistRetryArgs,
    ArtistRetryScope, ArtistSortArgs, ArtistTabArgs, ArtistViewArgs,
};
use super::build_hero::{read_artist, sc_user_urn};
use super::build_tabs::is_on_artist_wave;
use super::controller::ArtistController;
use super::types::{ArtistTabId, ArtistTracksViewMode};
use super::watch::Dirty;
use crate::ui_collection::bulk::schedule_hover;
use crate::ui_collection::helpers::{current_track_urn, non_empty, track_is_wanted};
use crate::ui_library::layout::{read_list, read_slice};
use crate::ui_shell::{ToastTone, push_toast};

pub async fn mount(app: App, args: ArtistMountArgs) -> Result<(), RpcError> {
    let controller = app.state::<ArtistController>().clone();
    controller.set_mount(args.id);
    controller.sync(&app, Dirty::all());
    Ok(())
}

pub async fn retry(app: App, args: ArtistRetryArgs) -> Result<(), RpcError> {
    let (Some(id), _, role, sort, view) = app.state::<ArtistController>().active_state() else {
        return Ok(());
    };
    let library = app.state::<Library>();
    match args.scope {
        ArtistRetryScope::Artist => {
            library.refresh(&ListKey::Artist { id: id.clone() });
            library.refresh(&ListKey::ArtistStar { id });
        }
        ArtistRetryScope::Tracks => {
            let fetch_sort = match view {
                ArtistTracksViewMode::Years => TracksSort::Recent,
                ArtistTracksViewMode::List => sort,
            };
            library.refresh(&ListKey::ArtistTracks {
                id,
                role,
                sort: fetch_sort,
            });
        }
        ArtistRetryScope::Snippets => {
            library.refresh(&ListKey::ArtistSnippets { id, sort });
        }
        ArtistRetryScope::Covers => library.refresh(&ListKey::ArtistCovers { id }),
        ArtistRetryScope::Albums => library.refresh(&ListKey::ArtistAlbums { id }),
        ArtistRetryScope::Wave => library.refresh(&ListKey::ArtistWave { id }),
    }
    Ok(())
}

pub async fn set_tab(app: App, args: ArtistTabArgs) -> Result<(), RpcError> {
    let controller = app.state::<ArtistController>().clone();
    controller.set_tab(args.tab);
    controller.sync(
        &app,
        Dirty {
            tabs: true,
            tracks: matches!(args.tab, ArtistTabId::Tracks | ArtistTabId::Appears),
            snippets: args.tab == ArtistTabId::Snippets,
            covers: args.tab == ArtistTabId::Covers,
            albums: args.tab == ArtistTabId::Albums,
            related: args.tab == ArtistTabId::Related,
            play: true,
            ..Default::default()
        },
    );
    Ok(())
}

pub async fn set_tracks_sort(app: App, args: ArtistSortArgs) -> Result<(), RpcError> {
    let controller = app.state::<ArtistController>().clone();
    controller.set_sort(args.sort);
    let (_, tab, _, _, _) = controller.active_state();
    controller.sync(
        &app,
        Dirty {
            tabs: true,
            tracks: tab != ArtistTabId::Snippets,
            snippets: tab == ArtistTabId::Snippets,
            play: true,
            ..Default::default()
        },
    );
    Ok(())
}

pub async fn load_more_snippets(app: App, _: ()) -> Result<(), RpcError> {
    let (Some(id), _, _, sort, _) = app.state::<ArtistController>().active_state() else {
        return Ok(());
    };
    app.state::<Library>()
        .more(&ListKey::ArtistSnippets { id, sort });
    Ok(())
}

pub async fn set_tracks_view(app: App, args: ArtistViewArgs) -> Result<(), RpcError> {
    let controller = app.state::<ArtistController>().clone();
    controller.set_view(args.view);
    controller.sync(
        &app,
        Dirty {
            tabs: true,
            tracks: true,
            play: true,
            ..Default::default()
        },
    );
    Ok(())
}

pub async fn toggle_wave_collapsed(app: App, _: ()) -> Result<bool, RpcError> {
    let desktop = app.state::<DesktopSettingsHandle>();
    let mut collapsed = false;
    desktop.update(|s| {
        s.artist_wave_collapsed = !s.artist_wave_collapsed;
        collapsed = s.artist_wave_collapsed;
    });
    Ok(collapsed)
}

pub async fn play_wave(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(id) = app.state::<ArtistController>().current_id() else {
        return Ok(false);
    };
    Ok(app.state::<Library>().play_artist_wave(&id).await)
}

pub async fn play_wave_item(app: App, args: ArtistPlayWaveItemArgs) -> Result<bool, RpcError> {
    let Some(id) = app.state::<ArtistController>().current_id() else {
        return Ok(false);
    };
    if current_track_urn(app.store()).as_deref() == Some(args.urn.as_str()) {
        app.state::<Player>().toggle();
        return Ok(true);
    }
    let key = ListKey::ArtistWave { id };
    Ok(app
        .state::<Library>()
        .play_cluster(&key, args.cluster, &args.urn)
        .await)
}

pub async fn play_all(app: App, _: ()) -> Result<bool, RpcError> {
    let (Some(id), tab, role, sort, view) = app.state::<ArtistController>().active_state() else {
        return Ok(false);
    };
    let library = app.state::<Library>();
    let key = if tab == ArtistTabId::Snippets {
        ListKey::ArtistSnippets {
            id: id.clone(),
            sort,
        }
    } else if tab == ArtistTabId::Covers {
        ListKey::ArtistCovers { id: id.clone() }
    } else if view == ArtistTracksViewMode::Years {
        ListKey::ArtistTracks {
            id: id.clone(),
            role,
            sort: TracksSort::Recent,
        }
    } else {
        ListKey::ArtistTracks {
            id: id.clone(),
            role,
            sort,
        }
    };
    let on_wave = is_on_artist_wave(app.store(), &id);
    if !on_wave
        && let Some(cur) = current_track_urn(app.store())
        && read_list(app.store(), &key)
            .items
            .iter()
            .filter(|u| !track_is_wanted(app.store(), u))
            .any(|u| u == &cur)
    {
        app.state::<Player>().toggle();
        return Ok(true);
    }
    if tab != ArtistTabId::Snippets
        && tab != ArtistTabId::Covers
        && view == ArtistTracksViewMode::Years
    {
        return Ok(library.play_artist_years(&id, role, None).await);
    }
    if on_wave {
        return Ok(library.play(&key, None, false).await);
    }
    Ok(library.toggle_collection_play(&key, None, false).await)
}

pub async fn play_track(app: App, args: ArtistPlayTrackArgs) -> Result<bool, RpcError> {
    let (Some(id), tab, role, sort, view) = app.state::<ArtistController>().active_state() else {
        return Ok(false);
    };
    let library = app.state::<Library>();
    if tab == ArtistTabId::Snippets {
        let key = ListKey::ArtistSnippets { id, sort };
        let list = read_list(app.store(), &key);
        let Some(clicked_urn) = list
            .items
            .iter()
            .filter(|u| !track_is_wanted(app.store(), u))
            .nth(args.index)
        else {
            return Ok(false);
        };
        if current_track_urn(app.store()).as_deref() == Some(clicked_urn.as_str()) {
            app.state::<Player>().toggle();
            return Ok(true);
        }
        return Ok(library.play_at(&key, None, args.index).await);
    }
    if tab == ArtistTabId::Covers {
        let key = ListKey::ArtistCovers { id };
        let list = read_list(app.store(), &key);
        let Some(clicked_urn) = list
            .items
            .iter()
            .filter(|u| !track_is_wanted(app.store(), u))
            .nth(args.index)
        else {
            return Ok(false);
        };
        if current_track_urn(app.store()).as_deref() == Some(clicked_urn.as_str()) {
            app.state::<Player>().toggle();
            return Ok(true);
        }
        return Ok(library.play_at(&key, None, args.index).await);
    }
    if view == ArtistTracksViewMode::Years {
        if let Some(urn) = args.urn.as_deref()
            && current_track_urn(app.store()).as_deref() == Some(urn)
        {
            app.state::<Player>().toggle();
            return Ok(true);
        }
        return Ok(library
            .play_artist_years(&id, role, args.urn.as_deref())
            .await);
    }
    let key = ListKey::ArtistTracks { id, role, sort };
    let list = read_list(app.store(), &key);
    let Some(clicked_urn) = list
        .items
        .iter()
        .filter(|u| !track_is_wanted(app.store(), u))
        .nth(args.index)
    else {
        return Ok(false);
    };
    if current_track_urn(app.store()).as_deref() == Some(clicked_urn.as_str()) {
        app.state::<Player>().toggle();
        return Ok(true);
    }
    Ok(library.play_at(&key, None, args.index).await)
}

pub async fn toggle_pin(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(id) = app.state::<ArtistController>().current_id() else {
        return Ok(false);
    };
    let artist_list = read_list(app.store(), &ListKey::Artist { id: id.clone() });
    let Some(artist) = read_artist(&artist_list) else {
        return Ok(false);
    };
    let desktop = read_slice::<DesktopSettings>(app.store(), scd_settings::SLICE_KEY);
    let pin_id = format!("artist:{}", artist.id);
    let existing = desktop
        .pinned_artists
        .iter()
        .find(|p| p.id == pin_id || p.id == artist.id)
        .map(|p| p.id.clone());
    let handle = app.state::<DesktopSettingsHandle>();
    if let Some(rm) = existing {
        handle.unpin_artist(&rm);
        push_toast(&app, ToastTone::Ok, "people.unpinned", None);
        return Ok(false);
    }
    handle.pin_artist(PinnedArtist {
        id: pin_id,
        name: artist.name,
        avatar_url: non_empty(artist.avatar_url.as_deref()),
        path: format!("/artist/{}", artist.id),
    });
    push_toast(&app, ToastTone::Ok, "people.pinned", None);
    Ok(true)
}

pub async fn toggle_block(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(id) = app.state::<ArtistController>().current_id() else {
        return Ok(false);
    };
    let artist_list = read_list(app.store(), &ListKey::Artist { id: id.clone() });
    let Some(artist) = read_artist(&artist_list) else {
        return Ok(false);
    };
    let blocked = read_slice::<Vec<BlockedArtist>>(app.store(), BLOCKED_KEY);
    let is_blocked = blocked
        .iter()
        .any(|entry| entry.kind == BlockKind::Artist && entry.id == artist.id);
    let library = app.state::<Library>();
    if is_blocked {
        let ok = library.unblock(BlockKind::Artist, &artist.id).await;
        if ok {
            push_toast(&app, ToastTone::Ok, "people.unblocked", Some(artist.name));
        } else {
            push_toast(&app, ToastTone::Bad, "people.block_failed", None);
        }
        return Ok(!ok);
    }
    let sc_user_ids = artist
        .sc_accounts
        .iter()
        .map(|a| a.sc_user_id.clone())
        .collect();
    let entry = BlockedArtist {
        kind: BlockKind::Artist,
        id: artist.id.clone(),
        name: artist.name.clone(),
        avatar_url: artist.avatar_url.clone(),
        sc_user_ids,
        created_at: None,
    };
    let ok = library.block(entry).await;
    if ok {
        push_toast(&app, ToastTone::Ok, "people.blocked", Some(artist.name));
    } else {
        push_toast(&app, ToastTone::Bad, "people.block_failed", None);
    }
    Ok(ok)
}

pub async fn toggle_follow(app: App, _: ()) -> Result<bool, RpcError> {
    let Some(id) = app.state::<ArtistController>().current_id() else {
        return Ok(false);
    };
    let artist_list = read_list(app.store(), &ListKey::Artist { id });
    let Some(artist) = read_artist(&artist_list) else {
        return Ok(false);
    };
    let primary = artist
        .sc_accounts
        .iter()
        .filter(|a| !a.sc_user_id.trim().is_empty())
        .find(|a| a.verified || a.role.eq_ignore_ascii_case("primary"))
        .or_else(|| {
            artist
                .sc_accounts
                .iter()
                .find(|a| !a.sc_user_id.trim().is_empty())
        });
    let Some(account) = primary else {
        return Ok(false);
    };
    let urn = sc_user_urn(&account.sc_user_id);
    let library = app.state::<Library>();
    let next = !library.reaction(&urn).followed;
    Ok(library.follow(&urn, next).await)
}

pub async fn hover(app: App, args: ArtistHoverArgs) -> Result<(), RpcError> {
    let controller = app.state::<ArtistController>().clone();
    controller.set_hover_task(schedule_hover(&app, args.urn, Duration::from_millis(150)));
    Ok(())
}
