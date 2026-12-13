use sc_app::Store;
use sc_chat::{ConvId, Millis};
use sc_chat_app::{
    ChatGallery, ChatMsg, ChatMsgKind, ChatPicture, ChatStorage, ChatThread, ChatUser,
    GALLERY_FAMILY, MEDIA_FAMILY, MSG_FAMILY, STORAGE_KEY, THREAD_FAMILY, USER_FAMILY,
};
use uuid::Uuid;

use crate::ui_chat::build::read_slice;

use super::state::MediaLocalState;
use super::types::{
    ChatAlbumUndoView, ChatMediaOverlaysView, ChatStorageDeleteAllView,
    ChatStorageDeleteConfirmView, ChatViewerItem, ChatViewerView,
};
use super::types_storage::cooldown_left_s;

fn media_src(id: Uuid, variant: &str) -> String {
    format!("/m/chatmedia/{id}/{variant}")
}

pub(crate) fn author_name(store: &Store, author: &str) -> String {
    if let Some(user) = read_slice::<ChatUser>(store, &format!("{USER_FAMILY}{author}"))
        && !user.name.is_empty()
    {
        return user.name;
    }
    author.to_owned()
}

pub(crate) fn viewer_items_from_msg(
    store: &Store,
    conv_id: ConvId,
    msg: &ChatMsg,
) -> Vec<ChatViewerItem> {
    if msg.kind != ChatMsgKind::Text || msg.media.is_empty() {
        return Vec::new();
    }
    let name = msg
        .webhook
        .as_ref()
        .map_or_else(|| author_name(store, &msg.author), |w| w.name.clone());
    let count = msg.media.len() as u32;
    let conv_str = conv_id.to_string();
    let client_str = msg.client_id.to_string();
    msg.media
        .iter()
        .enumerate()
        .map(|(pos, id)| {
            let pic = read_slice::<ChatPicture>(store, &format!("{MEDIA_FAMILY}{id}"));
            ChatViewerItem {
                media_id: id.to_string(),
                conv_id: conv_str.clone(),
                client_id: client_str.clone(),
                seq: msg.seq,
                author: msg.author.clone(),
                author_name: name.clone(),
                at: msg.at,
                position: pos as u32,
                count,
                width: pic.as_ref().map_or(0, |p| p.width),
                height: pic.as_ref().map_or(0, |p| p.height),
                motion: pic.as_ref().is_some_and(|p| p.animated),
                src: pic
                    .as_ref()
                    .map_or_else(|| media_src(*id, "image"), |p| p.src.clone()),
                thumb: pic
                    .as_ref()
                    .map_or_else(|| media_src(*id, "thumb"), |p| p.thumb.clone()),
                placeholder: pic.as_ref().and_then(|p| p.placeholder.clone()),
                motion_src: pic.and_then(|p| p.motion),
            }
        })
        .collect()
}

pub(crate) fn viewer_items_from_thread(
    store: &Store,
    conv_id: ConvId,
) -> (Vec<ChatViewerItem>, bool) {
    let Some(thread) = read_slice::<ChatThread>(store, &format!("{THREAD_FAMILY}{conv_id}")) else {
        return (Vec::new(), false);
    };
    let mut items = Vec::new();
    for row in &thread.rows {
        let Some(cid) = row.strip_prefix("msg:") else {
            continue;
        };
        let key = format!("{MSG_FAMILY}{conv_id}:{cid}");
        let Some(msg) = read_slice::<ChatMsg>(store, &key) else {
            continue;
        };
        if msg.seq.is_none() {
            continue;
        }
        items.extend(viewer_items_from_msg(store, conv_id, &msg));
    }
    (items, thread.more_before)
}

pub(crate) fn viewer_items_from_gallery(
    store: &Store,
    conv_id: ConvId,
) -> (Vec<ChatViewerItem>, bool) {
    let Some(gallery) = read_slice::<ChatGallery>(store, &format!("{GALLERY_FAMILY}{conv_id}"))
    else {
        return (Vec::new(), false);
    };
    let conv_str = conv_id.to_string();
    let mut items: Vec<ChatViewerItem> = gallery
        .items
        .iter()
        .map(|item| {
            let pic = read_slice::<ChatPicture>(store, &format!("{MEDIA_FAMILY}{}", item.id));
            ChatViewerItem {
                media_id: item.id.to_string(),
                conv_id: conv_str.clone(),
                client_id: item.client_id.to_string(),
                seq: Some(item.seq),
                author: item.author.clone(),
                author_name: item
                    .webhook_name
                    .clone()
                    .unwrap_or_else(|| author_name(store, &item.author)),
                at: item.at,
                position: item.position,
                count: item.count,
                width: pic.as_ref().map_or(item.width, |p| p.width),
                height: pic.as_ref().map_or(item.height, |p| p.height),
                motion: item.motion,
                src: pic
                    .as_ref()
                    .map_or_else(|| media_src(item.id, "image"), |p| p.src.clone()),
                thumb: pic
                    .as_ref()
                    .map_or_else(|| media_src(item.id, "thumb"), |p| p.thumb.clone()),
                placeholder: pic.as_ref().and_then(|p| p.placeholder.clone()),
                motion_src: item.motion.then(|| {
                    pic.and_then(|p| p.motion)
                        .unwrap_or_else(|| media_src(item.id, "motion"))
                }),
            }
        })
        .collect();
    items.reverse();
    (items, gallery.more)
}

pub(crate) fn viewer_item_from_storage(store: &Store, media_id: Uuid) -> Option<ChatViewerItem> {
    let storage = read_slice::<ChatStorage>(store, STORAGE_KEY)?;
    let stored = storage.items.iter().find(|it| it.id == media_id)?;
    let pic = read_slice::<ChatPicture>(store, &format!("{MEDIA_FAMILY}{media_id}"));
    Some(ChatViewerItem {
        media_id: media_id.to_string(),
        conv_id: stored.conv.to_string(),
        client_id: media_id.to_string(),
        seq: None,
        author: String::new(),
        author_name: String::new(),
        at: stored.at,
        position: 0,
        count: 1,
        width: pic.as_ref().map_or(0, |p| p.width),
        height: pic.as_ref().map_or(0, |p| p.height),
        motion: pic.as_ref().is_some_and(|p| p.animated),
        src: pic
            .as_ref()
            .map_or_else(|| media_src(media_id, "image"), |p| p.src.clone()),
        thumb: stored.thumb.clone(),
        placeholder: stored
            .placeholder
            .clone()
            .or_else(|| pic.as_ref().and_then(|p| p.placeholder.clone())),
        motion_src: pic.and_then(|p| p.motion),
    })
}

pub(crate) fn build_overlays(local: &MediaLocalState, now: Millis) -> ChatMediaOverlaysView {
    let viewer = local.viewer.as_ref().map(|v| ChatViewerView {
        conv_id: v.conv_id.to_string(),
        items: v.items.clone(),
        index: v.index,
        more: v.more,
        loading_older: v.loading_older,
        zoomed: v.zoomed,
        can_jump: v.can_jump,
    });
    let album_undo = local.album_undo.as_ref().map(|u| ChatAlbumUndoView {
        conv_id: u.conv_id.to_string(),
        album_id: u.album_id.to_string(),
        until_ms: u.until_ms,
    });
    let delete_confirm = local
        .delete_confirm
        .as_ref()
        .map(|d| ChatStorageDeleteConfirmView {
            ids: d.ids.iter().map(Uuid::to_string).collect(),
            thumbs: d.thumbs.clone(),
            count: d.ids.len() as u32,
            bytes: d.bytes,
            chat_reach: d.chat_reach,
            chat_reach_plus: d.chat_reach_plus,
            busy: d.busy,
            error: d.error,
            cooldown_left_s: cooldown_left_s(d.cooldown_until, now),
        });
    let delete_all_confirm = local.delete_all.as_ref().map(|d| ChatStorageDeleteAllView {
        files: d.files,
        bytes: d.bytes,
        restore_window_s: d.restore_window_s,
        busy: d.busy,
        error: d.error,
        cooldown_left_s: cooldown_left_s(d.cooldown_until, now),
    });
    ChatMediaOverlaysView {
        viewer,
        gate_note: local.gate_note.clone(),
        album_undo,
        delete_confirm,
        delete_all_confirm,
    }
}
