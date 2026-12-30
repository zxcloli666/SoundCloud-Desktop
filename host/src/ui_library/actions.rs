use sc_app::App;
use sc_library::{Library, ListKey, OrderList};
use sc_rpc::RpcError;
use sc_settings::{SettingsHandle, TrackSort};
use scd_settings::{
    DesktopSettings, DesktopSettingsHandle, LayoutScope, resolve_scope, toggle_entry,
};

use super::args::{
    LibraryExportLikesArgs, LibraryOrderSection, LibraryRefreshArgs, LibraryRefreshScope,
    LibraryReorderArgs, LibraryResetOrderArgs, LibrarySectionArgs,
};
use super::controller::LibraryController;
use super::layout::{read_list, read_slice, section_wire_id, utc_offset_minutes};
use super::types::LibrarySection;
use crate::ui_shell::{ToastTone, push_toast};

pub async fn more_releases(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<Library>().more(&ListKey::Releases);
    Ok(())
}

pub async fn more_section(app: App, args: LibrarySectionArgs) -> Result<(), RpcError> {
    let library = app.state::<Library>();
    match args.section {
        LibrarySection::Likes => library.more(&ListKey::Likes),
        LibrarySection::Superlikes => library.more(&ListKey::Superlikes),
        LibrarySection::Dislikes => library.more(&ListKey::Dislikes),
        LibrarySection::Following => library.more(&ListKey::Followings),
        LibrarySection::History => library.more(&ListKey::History),
        LibrarySection::Playlists => {
            if read_list(app.store(), &ListKey::LikedPlaylists).more {
                library.more(&ListKey::LikedPlaylists);
            }
            if read_list(app.store(), &ListKey::MyPlaylists).more {
                library.more(&ListKey::MyPlaylists);
            }
        }
        LibrarySection::Stats => {}
    }
    Ok(())
}

pub async fn refresh(app: App, args: LibraryRefreshArgs) -> Result<(), RpcError> {
    let library = app.state::<Library>();
    let controller = app.state::<LibraryController>();
    match args.scope {
        LibraryRefreshScope::Fresh => library.refresh(&ListKey::Releases),
        LibraryRefreshScope::Hub => {
            for key in [
                ListKey::Likes,
                ListKey::MyPlaylists,
                ListKey::LikedPlaylists,
                ListKey::Followings,
                ListKey::Releases,
            ] {
                library.refresh(&key);
            }
        }
        LibraryRefreshScope::Collection => match controller.section() {
            LibrarySection::Likes => library.refresh(&ListKey::Likes),
            LibrarySection::Superlikes => library.refresh(&ListKey::Superlikes),
            LibrarySection::Dislikes => library.refresh(&ListKey::Dislikes),
            LibrarySection::Following => library.refresh(&ListKey::Followings),
            LibrarySection::History => library.refresh(&ListKey::History),
            LibrarySection::Playlists => {
                library.refresh(&ListKey::MyPlaylists);
                library.refresh(&ListKey::LikedPlaylists);
            }
            LibrarySection::Stats => {
                let key = ListKey::Stats {
                    period: controller.stats_period(),
                    offset: utc_offset_minutes(),
                };
                library.refresh(&key);
            }
        },
    }
    Ok(())
}

pub async fn toggle_quick_pin(app: App, args: LibrarySectionArgs) -> Result<(), RpcError> {
    let settings = read_slice::<DesktopSettings>(app.store(), scd_settings::SLICE_KEY);
    let resolved = resolve_scope(LayoutScope::Quick, &settings.layouts.quick, true);
    let target = section_wire_id(args.section);
    let entries = toggle_entry(LayoutScope::Quick, &resolved, target);
    app.state::<DesktopSettingsHandle>()
        .set_layout(LayoutScope::Quick, entries);
    Ok(())
}

pub async fn reorder(app: App, args: LibraryReorderArgs) -> Result<bool, RpcError> {
    let list = match args.section {
        LibraryOrderSection::Likes => OrderList::Likes,
        LibraryOrderSection::Superlikes => OrderList::Superlikes,
    };
    Ok(app
        .state::<Library>()
        .order(list, &args.urn, args.target)
        .await)
}

pub async fn reset_order(app: App, args: LibraryResetOrderArgs) -> Result<bool, RpcError> {
    let list = match args.section {
        LibraryOrderSection::Likes => OrderList::Likes,
        LibraryOrderSection::Superlikes => OrderList::Superlikes,
    };
    let ok = app.state::<Library>().reset_order(list).await;
    if ok && args.section == LibraryOrderSection::Likes {
        let _ = app.state::<SettingsHandle>().update(|s| {
            s.likes_sort = TrackSort::Default;
            Ok(())
        });
    }
    Ok(ok)
}

pub async fn export_likes(app: App, args: LibraryExportLikesArgs) -> Result<bool, RpcError> {
    match app
        .state::<Library>()
        .export_pick(
            ListKey::Likes,
            "Likes",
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
