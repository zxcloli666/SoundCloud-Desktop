use sc_app::{App, Store};
use sc_library::{BLOCKED_KEY, BlockKind, BlockedArtist, Library, ListKey};
use sc_model::Track;
use sc_model::display::track_display;
use sc_player::QUEUE_KEY;
use serde_json::Value;

use crate::ui_shell::{ToastTone, push_toast};

use super::types::{
    ContextMenuGroup, ContextMenuItem, MenuIcon, OpenTrackMenuArgs, TrackMenuSurface,
};

#[derive(Debug, Clone)]
pub(crate) struct BlockTargetSpec {
    pub kind: BlockKind,
    pub id: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub sc_user_ids: Vec<String>,
}

pub(crate) fn is_online(store: &Store) -> bool {
    let Some(slice) = store.get(sc_api::HOSTS_KEY) else {
        return true;
    };
    let offline = slice
        .value
        .get("offline")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let bypass = slice
        .value
        .get("offline_bypass")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    !offline && !bypass
}

pub(crate) fn clean_permalink(url: &str) -> String {
    let trimmed = url.trim();
    trimmed
        .split(['?', '#'])
        .next()
        .unwrap_or(trimmed)
        .to_owned()
}

pub(crate) fn track_block_targets(track: &Track) -> Vec<BlockTargetSpec> {
    let mut out = Vec::new();
    if let Some(primary) = track
        .enrichment
        .as_ref()
        .and_then(|e| e.primary_artist.as_ref())
    {
        let mut sc_user_ids = Vec::new();
        if let Some(uid) = primary.sc_user_id.as_deref().filter(|s| !s.is_empty()) {
            sc_user_ids.push(uid.to_owned());
        }
        out.push(BlockTargetSpec {
            kind: BlockKind::Artist,
            id: primary.id.clone(),
            name: primary.name.clone(),
            avatar_url: primary.avatar_url.clone(),
            sc_user_ids,
        });
    }
    if let Some(uid) = user_numeric_id(&track.user.urn) {
        let covered = out
            .iter()
            .any(|t| t.sc_user_ids.iter().any(|id| id == &uid));
        if !covered && !track.user.username.trim().is_empty() {
            out.push(BlockTargetSpec {
                kind: BlockKind::User,
                id: uid.clone(),
                name: track.user.username.clone(),
                avatar_url: track.user.avatar_url.clone(),
                sc_user_ids: vec![uid],
            });
        }
    }
    out
}

pub(crate) fn track_copy_label(track: &Track) -> String {
    let disp = track_display(track);
    let title = if disp.title.is_empty() {
        track.title.clone()
    } else {
        disp.title
    };
    let artist = if disp.artist_line.is_empty() {
        track.user.username.clone()
    } else {
        disp.artist_line
    };
    if artist.trim().is_empty() {
        title
    } else {
        format!("{artist} - {title}")
    }
}

pub(crate) fn album_route(track: &Track) -> Option<String> {
    let id = track
        .enrichment
        .as_ref()
        .and_then(|e| e.album.as_ref())
        .map(|a| a.id.trim())
        .filter(|id| !id.is_empty())?;
    Some(format!("/album/{}", crate::ui_search::encode_uri(id)))
}

pub(crate) fn artist_route(track: &Track) -> Option<String> {
    if let Some(id) = track
        .enrichment
        .as_ref()
        .and_then(|e| e.primary_artist.as_ref())
        .map(|a| a.id.trim())
        .filter(|id| !id.is_empty())
    {
        return Some(format!("/artist/{}", crate::ui_search::encode_uri(id)));
    }
    let urn = track.user.urn.trim();
    (!urn.is_empty()).then(|| format!("/user/{}", crate::ui_search::encode_uri(urn)))
}

pub(crate) fn can_remove_from_queue(store: &Store, args: &OpenTrackMenuArgs) -> bool {
    if args.surface != TrackMenuSurface::Queue {
        return false;
    }
    let Some(idx) = args.queue_index else {
        return false;
    };
    let Some(slice) = store.get(QUEUE_KEY) else {
        return false;
    };
    let current = slice
        .value
        .get("index")
        .and_then(Value::as_u64)
        .map(|n| n as usize);
    let detached = slice
        .value
        .get("detached")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if current == Some(idx) && !detached {
        return false;
    }
    slice
        .value
        .get("tracks")
        .and_then(Value::as_array)
        .and_then(|arr| arr.get(idx))
        .and_then(Value::as_str)
        == Some(args.urn.as_str())
}

pub(crate) fn read_reaction(store: &Store, urn: &str) -> (bool, bool, bool) {
    let Some(slice) = store.get(&format!("reaction:{urn}")) else {
        return (false, false, false);
    };
    let flag = |field: &str| {
        slice
            .value
            .get(field)
            .and_then(Value::as_bool)
            .unwrap_or(false)
    };
    (flag("liked"), flag("superliked"), flag("disliked"))
}

pub(crate) fn read_blocked(store: &Store) -> Vec<BlockedArtist> {
    store
        .get(BLOCKED_KEY)
        .and_then(|s| serde_json::from_value((*s.value).clone()).ok())
        .unwrap_or_default()
}

pub(crate) fn is_owned_playlist(store: &Store, urn: &str) -> bool {
    let me = store.get(sc_auth::SLICE_KEY).and_then(|s| {
        s.value
            .pointer("/user/urn")
            .and_then(Value::as_str)
            .map(str::to_owned)
    });
    if let Some(me) = me
        && store
            .get(&format!("playlist:{urn}"))
            .and_then(|s| {
                s.value
                    .pointer("/user/urn")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            })
            .is_some_and(|owner| owner == me)
    {
        return true;
    }
    store
        .get(&ListKey::MyPlaylists.family_key())
        .and_then(|s| s.value.get("items").and_then(Value::as_array).cloned())
        .is_some_and(|items| items.iter().any(|v| v.as_str() == Some(urn)))
}

fn user_numeric_id(urn: &str) -> Option<String> {
    let tail = urn.rsplit(':').next()?.trim();
    (!tail.is_empty()).then(|| tail.to_owned())
}

pub(crate) fn item(id: &str, icon: MenuIcon, label_key: &str) -> ContextMenuItem {
    ContextMenuItem {
        id: id.to_owned(),
        icon,
        label_key: label_key.to_owned(),
        label_arg: None,
        active: false,
        danger: false,
        disabled: false,
    }
}

pub(crate) fn push_group(
    groups: &mut Vec<ContextMenuGroup>,
    id: &str,
    items: Vec<ContextMenuItem>,
) {
    if !items.is_empty() {
        groups.push(ContextMenuGroup {
            id: id.to_owned(),
            items,
        });
    }
}

pub(crate) async fn run_block_toggle(app: &App, track: &Track, action_id: &str) {
    let mut parts = action_id.splitn(3, ':');
    let _ = parts.next();
    let (Some(kind_str), Some(target_id)) = (parts.next(), parts.next()) else {
        return;
    };
    let kind = match kind_str {
        "artist" => BlockKind::Artist,
        "user" => BlockKind::User,
        _ => return,
    };
    let Some(target) = track_block_targets(track)
        .into_iter()
        .find(|t| t.kind == kind && t.id == target_id)
    else {
        return;
    };
    let blocked: Vec<BlockedArtist> = app
        .store()
        .get(BLOCKED_KEY)
        .and_then(|s| serde_json::from_value((*s.value).clone()).ok())
        .unwrap_or_default();
    let is_blocked = blocked
        .iter()
        .any(|b| b.kind == target.kind && b.id == target.id);
    let library = app.state::<Library>();
    if is_blocked {
        if library.unblock(target.kind, &target.id).await {
            push_toast(app, ToastTone::Ok, "people.unblocked", Some(target.name));
        } else {
            push_toast(app, ToastTone::Bad, "people.block_failed", None);
        }
    } else {
        let entry = BlockedArtist {
            kind: target.kind,
            id: target.id,
            name: target.name.clone(),
            avatar_url: target.avatar_url,
            sc_user_ids: target.sc_user_ids,
            created_at: None,
        };
        if library.block(entry).await {
            push_toast(app, ToastTone::Ok, "people.blocked", Some(target.name));
        } else {
            push_toast(app, ToastTone::Bad, "people.block_failed", None);
        }
    }
}
