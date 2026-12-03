use sc_app::App;
use sc_library::{Library, ListKey, OrderList};
use sc_rpc::RpcError;
use sc_settings::{SettingsHandle, TrackSort};
use scd_settings::{DesktopSettings, DesktopSettingsHandle, LayoutEntry, LayoutScope};

use super::args::{
    LibraryOrderSection, LibraryRefreshArgs, LibraryRefreshScope, LibraryReorderArgs,
    LibraryResetOrderArgs, LibrarySectionArgs, LibraryToggleBlockArgs,
};
use super::controller::LibraryController;
use super::layout::{
    QUICK_SECTIONS, block_wire_id, build_layout_view, read_list, read_slice, section_from_wire,
    section_wire_id, utc_offset_minutes,
};
use super::types::LibrarySection;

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

pub async fn toggle_block(app: App, args: LibraryToggleBlockArgs) -> Result<(), RpcError> {
    let layout = build_layout_view(app.store());
    let entries: Vec<LayoutEntry> = layout
        .all_blocks
        .into_iter()
        .map(|entry| LayoutEntry {
            id: block_wire_id(entry.id).to_owned(),
            hidden: if entry.id == args.id {
                !entry.hidden
            } else {
                entry.hidden
            },
            zone: None,
        })
        .collect();
    app.state::<DesktopSettingsHandle>()
        .set_layout(LayoutScope::Library, entries);
    Ok(())
}

pub async fn reset_blocks(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<DesktopSettingsHandle>()
        .reset_layout(LayoutScope::Library);
    Ok(())
}

pub async fn toggle_quick_pin(app: App, args: LibrarySectionArgs) -> Result<(), RpcError> {
    let settings = read_slice::<DesktopSettings>(app.store(), scd_settings::SLICE_KEY);
    let mut entries = settings.layouts.quick.clone();
    if entries.is_empty() {
        entries = QUICK_SECTIONS
            .iter()
            .map(|&s| LayoutEntry {
                id: section_wire_id(s).to_owned(),
                hidden: s != LibrarySection::History,
                zone: None,
            })
            .collect();
    }
    let target = section_wire_id(args.section);
    if let Some(found) = entries.iter_mut().find(|e| e.id == target) {
        found.hidden = !found.hidden;
    } else {
        let insert_at = entries
            .iter()
            .position(|e| section_from_wire(&e.id).is_none())
            .unwrap_or(entries.len());
        entries.insert(
            insert_at,
            LayoutEntry {
                id: target.to_owned(),
                hidden: false,
                zone: None,
            },
        );
    }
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
