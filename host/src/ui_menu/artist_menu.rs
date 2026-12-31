use sc_app::{App, Store};
use sc_library::{BLOCKED_KEY, BlockKind, BlockedArtist, Library, ListKey};
use sc_rpc::RpcError;
use scd_settings::{DesktopSettings, DesktopSettingsHandle, PinnedArtist};
use serde_json::Value;

use crate::ui_search::encode_uri;
use crate::ui_shell::{ToastTone, push_toast};

use super::track_meta::{is_online, item, push_group};
use super::types::{
    ArtistMenuKind, ContextMenuGroup, ContextMenuHeader, ContextMenuView, MenuCopyKind, MenuIcon,
    MenuRunOutcome, OpenArtistMenuArgs,
};

pub(crate) fn build_artist_menu(
    store: &Store,
    id: u64,
    args: &OpenArtistMenuArgs,
) -> Option<ContextMenuView> {
    let target_id = args.id.trim();
    if target_id.is_empty() {
        return None;
    }
    let online = is_online(store);
    let name = display_name(args, target_id);
    let pin_id = pin_key(args.kind, target_id);
    let pinned = read_desktop(store)
        .pinned_artists
        .iter()
        .any(|p| p.id == pin_id || p.id == target_id);
    let (block_kind, block_id) = block_target(args.kind, target_id);
    let blocked = is_blocked(store, block_kind, &block_id);

    let mut groups: Vec<ContextMenuGroup> = Vec::new();
    push_group(
        &mut groups,
        "play",
        vec![item("art_play", MenuIcon::Play, "play")],
    );

    let mut lib_items = Vec::new();
    if online && args.kind == ArtistMenuKind::User {
        let followed = store
            .get(&format!("reaction:{target_id}"))
            .and_then(|s| s.value.get("followed").and_then(Value::as_bool))
            .unwrap_or(false);
        let mut fl = item(
            "art_toggle_follow",
            MenuIcon::Heart,
            if followed { "usrUnfollow" } else { "usrFollow" },
        );
        fl.active = followed;
        lib_items.push(fl);
    }
    let mut pin = item(
        "art_toggle_pin",
        MenuIcon::Pin,
        if pinned { "artUnpin" } else { "artPin" },
    );
    pin.active = pinned;
    lib_items.push(pin);
    push_group(&mut groups, "library", lib_items);
    push_group(
        &mut groups,
        "navigate",
        vec![item("art_open", MenuIcon::User, "menuGoToArtist")],
    );
    push_group(
        &mut groups,
        "copy",
        vec![item("art_copy_name", MenuIcon::Copy, "menuCopyTitle")],
    );
    if online {
        let mut blk = item(
            "art_toggle_block",
            MenuIcon::Ban,
            if blocked { "artUnblock" } else { "artBlock" },
        );
        blk.active = blocked;
        blk.danger = !blocked;
        push_group(&mut groups, "danger", vec![blk]);
    }

    Some(ContextMenuView {
        id,
        x: args.x,
        y: args.y,
        above: args.above.unwrap_or(false),
        header: ContextMenuHeader {
            title: name,
            subtitle: String::new(),
            cover_raw: args.avatar_raw.clone(),
        },
        groups,
    })
}

pub(crate) async fn run_artist_action(
    app: &App,
    args: &OpenArtistMenuArgs,
    id: &str,
) -> Result<MenuRunOutcome, RpcError> {
    let target_id = args.id.trim();
    if target_id.is_empty() {
        return Ok(MenuRunOutcome::default());
    }
    let name = display_name(args, target_id);
    let route = match args.kind {
        ArtistMenuKind::Artist => format!("/artist/{}", encode_uri(target_id)),
        ArtistMenuKind::User => format!("/user/{}", encode_uri(target_id)),
    };
    match id {
        "art_play" => play_artist(app, args.kind, target_id).await,
        "art_toggle_follow" if args.kind == ArtistMenuKind::User => {
            let library = app.state::<Library>();
            let next = !library.reaction(target_id).followed;
            library.follow(target_id, next).await;
        }
        "art_toggle_pin" => toggle_pin(app, args, target_id, name, route),
        "art_toggle_block" => toggle_block(app, args, target_id, name).await,
        "art_open" => {
            return Ok(MenuRunOutcome {
                navigate: Some(route),
                ..MenuRunOutcome::default()
            });
        }
        "art_copy_name" => {
            return Ok(MenuRunOutcome {
                copy_text: Some(name),
                copy_kind: Some(MenuCopyKind::Label),
                ..MenuRunOutcome::default()
            });
        }
        _ => {}
    }
    Ok(MenuRunOutcome::default())
}

fn display_name(args: &OpenArtistMenuArgs, fallback: &str) -> String {
    args.name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback)
        .to_owned()
}

fn pin_key(kind: ArtistMenuKind, target_id: &str) -> String {
    match kind {
        ArtistMenuKind::Artist => format!("artist:{target_id}"),
        ArtistMenuKind::User => target_id.to_owned(),
    }
}

fn read_desktop(store: &Store) -> DesktopSettings {
    store
        .get(scd_settings::SLICE_KEY)
        .and_then(|s| serde_json::from_value::<DesktopSettings>((*s.value).clone()).ok())
        .unwrap_or_default()
}

fn block_target(kind: ArtistMenuKind, target_id: &str) -> (BlockKind, String) {
    match kind {
        ArtistMenuKind::Artist => (BlockKind::Artist, target_id.to_owned()),
        ArtistMenuKind::User => (
            BlockKind::User,
            target_id.rsplit(':').next().unwrap_or(target_id).to_owned(),
        ),
    }
}

fn is_blocked(store: &Store, kind: BlockKind, block_id: &str) -> bool {
    store
        .get(BLOCKED_KEY)
        .and_then(|s| serde_json::from_value::<Vec<BlockedArtist>>((*s.value).clone()).ok())
        .unwrap_or_default()
        .iter()
        .any(|b| b.kind == kind && b.id == block_id)
}

async fn play_artist(app: &App, kind: ArtistMenuKind, target_id: &str) {
    let key = match kind {
        ArtistMenuKind::Artist => ListKey::ArtistTracks {
            id: target_id.to_owned(),
            role: sc_library::ArtistRole::Primary,
            sort: sc_library::TracksSort::Popular,
        },
        ArtistMenuKind::User => ListKey::UserTracks {
            urn: target_id.to_owned(),
        },
    };
    app.state::<Library>().play(&key, None, false).await;
}

fn toggle_pin(app: &App, args: &OpenArtistMenuArgs, target_id: &str, name: String, route: String) {
    let pin_id = pin_key(args.kind, target_id);
    let existing = read_desktop(app.store())
        .pinned_artists
        .iter()
        .find(|p| p.id == pin_id || p.id == target_id)
        .map(|p| p.id.clone());
    let handle = app.state::<DesktopSettingsHandle>();
    if let Some(rm) = existing {
        handle.unpin_artist(&rm);
        push_toast(app, ToastTone::Info, "people.unpinned", None);
    } else {
        handle.pin_artist(PinnedArtist {
            id: pin_id,
            name,
            avatar_url: args.avatar_raw.clone(),
            path: route,
        });
        push_toast(app, ToastTone::Ok, "people.pinned", None);
    }
}

async fn toggle_block(app: &App, args: &OpenArtistMenuArgs, target_id: &str, name: String) {
    let (kind, block_id) = block_target(args.kind, target_id);
    let library = app.state::<Library>();
    let (ok, key) = if is_blocked(app.store(), kind, &block_id) {
        (library.unblock(kind, &block_id).await, "people.unblocked")
    } else {
        let entry = BlockedArtist {
            kind,
            id: block_id.clone(),
            name: name.clone(),
            avatar_url: args.avatar_raw.clone(),
            sc_user_ids: (args.kind == ArtistMenuKind::User)
                .then_some(block_id)
                .into_iter()
                .collect(),
            created_at: None,
        };
        (library.block(entry).await, "people.blocked")
    };
    if ok {
        push_toast(app, ToastTone::Ok, key, Some(name));
    } else {
        push_toast(app, ToastTone::Bad, "people.block_failed", None);
    }
}
