use std::collections::{BTreeMap, HashMap};

use sc_app::Store;
use sc_chat::{ChatError, MediaKind, Millis, UploadState};
use sc_chat_app::{
    CONV_FAMILY, ChatConv, ChatState, ChatUpload, STATUS_KEY, UPLOAD_FAMILY, album_layout,
};
use uuid::Uuid;

use crate::ui_chat::build::read_slice;

use super::state::{AvatarApplyingLocal, MediaLocalState};
use super::types::{
    ChatAvatarWorkView, ChatPendingAlbumView, ChatStagedGroupView, ChatTrayMetaView,
    ChatUploadIndexView,
};

const AVATAR_APPLY_MS: Millis = 15_000;

fn is_done(state: UploadState) -> bool {
    matches!(state, UploadState::Uploaded | UploadState::Committed)
}

fn is_waiting(state: UploadState) -> bool {
    matches!(state, UploadState::Queued | UploadState::Reserved)
}

pub(crate) fn collect_uploads(store: &Store) -> Vec<ChatUpload> {
    let snap = store.snapshot(&[UPLOAD_FAMILY.to_owned()]);
    let mut out = Vec::with_capacity(snap.slices.len());
    for slice in snap.slices {
        if let Ok(upload) = serde_json::from_value::<ChatUpload>((*slice.value).clone()) {
            out.push(upload);
        }
    }
    out.sort_by(|a, b| {
        a.album
            .cmp(&b.album)
            .then_with(|| a.position.cmp(&b.position))
            .then_with(|| a.id.cmp(&b.id))
    });
    out
}

pub(crate) fn build_upload_index(
    store: &Store,
    local: &mut MediaLocalState,
    now: Millis,
) -> (ChatUploadIndexView, Vec<(String, ChatError)>) {
    let uploads = collect_uploads(store);
    let current_conv = read_slice::<ChatState>(store, STATUS_KEY)
        .and_then(|s| s.nav.conv)
        .map(|id| id.to_string());
    let dismissed_album = local.album_undo.as_ref().map(|u| u.album_id);

    let mut by_album: HashMap<Uuid, Vec<&ChatUpload>> = HashMap::new();
    let mut avatar_latest: HashMap<String, &ChatUpload> = HashMap::new();
    for upload in &uploads {
        by_album.entry(upload.album).or_default().push(upload);
        if upload.kind == MediaKind::Avatar {
            let conv = upload.conv.to_string();
            let replace = avatar_latest
                .get(&conv)
                .is_none_or(|cur| upload.updated_at >= cur.updated_at);
            if replace {
                avatar_latest.insert(conv, upload);
            }
        }
    }

    let mut failed_avatar_toasts = Vec::new();
    let mut avatar_by_conv = BTreeMap::new();
    let known_convs: Vec<String> = local.last_avatar_upload.keys().cloned().collect();
    for conv_id in known_convs {
        if !avatar_latest.contains_key(&conv_id)
            && let Some((_, was_done, err_code)) = local.last_avatar_upload.remove(&conv_id)
        {
            if was_done {
                let prev_avatar = read_slice::<ChatConv>(store, &format!("{CONV_FAMILY}{conv_id}"))
                    .and_then(|c| c.avatar);
                local.avatar_applying.insert(
                    conv_id,
                    AvatarApplyingLocal {
                        prev_avatar,
                        until_ms: now + AVATAR_APPLY_MS,
                    },
                );
            } else if let Some(err) = err_code {
                failed_avatar_toasts.push((conv_id, err));
            }
        }
    }
    for (conv_id, upload) in &avatar_latest {
        local.avatar_applying.remove(conv_id);
        local.last_avatar_upload.insert(
            conv_id.clone(),
            (upload.id, is_done(upload.state), upload.error.clone()),
        );
        avatar_by_conv.insert(
            conv_id.clone(),
            ChatAvatarWorkView {
                upload_id: Some(upload.id.to_string()),
                applying: false,
            },
        );
    }
    local.avatar_applying.retain(|conv_id, applying| {
        if applying.until_ms <= now {
            return false;
        }
        let cur_avatar = read_slice::<ChatConv>(store, &format!("{CONV_FAMILY}{conv_id}"))
            .and_then(|c| c.avatar);
        cur_avatar == applying.prev_avatar
    });
    for conv_id in local.avatar_applying.keys() {
        avatar_by_conv
            .entry(conv_id.clone())
            .or_insert(ChatAvatarWorkView {
                upload_id: None,
                applying: true,
            });
    }

    let mut staged_by_conv: BTreeMap<String, (Millis, ChatStagedGroupView)> = BTreeMap::new();
    let mut pending_by_album = BTreeMap::new();
    let mut tray_albums: Vec<(bool, Uuid, Vec<&ChatUpload>)> = Vec::new();

    for (album_id, mut list) in by_album {
        list.sort_by_key(|u| (u.position, u.id));
        let Some(first) = list.first() else {
            continue;
        };
        let conv_id = first.conv.to_string();
        let all_staged = list.iter().all(|u| u.staged);
        let dismissed = dismissed_album == Some(album_id);
        let updated = list.iter().map(|u| u.updated_at).max().unwrap_or(0);
        let done = list.iter().filter(|u| is_done(u.state)).count() as u32;
        let failed = list
            .iter()
            .filter(|u| u.state == UploadState::Failed)
            .count() as u32;
        let first_failed_id = list
            .iter()
            .find(|u| u.state == UploadState::Failed)
            .map(|u| u.id.to_string());
        let ids: Vec<String> = list.iter().map(|u| u.id.to_string()).collect();

        if all_staged && !dismissed {
            let group = ChatStagedGroupView {
                album_id: album_id.to_string(),
                ids,
                done,
                total: list.len() as u32,
                failed,
                first_failed_id,
            };
            let take = staged_by_conv
                .get(&conv_id)
                .is_none_or(|(ts, _)| updated >= *ts);
            if take {
                staged_by_conv.insert(conv_id, (updated, group));
            }
            continue;
        }

        if !dismissed && first.kind == MediaKind::Image && !all_staged {
            let sizes = vec![(4u32, 3u32); list.len()];
            pending_by_album.insert(
                album_id.to_string(),
                ChatPendingAlbumView {
                    album_id: album_id.to_string(),
                    conv_id: conv_id.clone(),
                    ids: ids.clone(),
                    album: album_layout(&sizes),
                    done,
                    total: list.len() as u32,
                    failed,
                    first_failed_id: first_failed_id.clone(),
                },
            );
        }

        let has_incomplete = list.iter().any(|u| !is_done(u.state));
        if !dismissed && !all_staged && has_incomplete {
            let is_cur = current_conv.as_deref() == Some(conv_id.as_str());
            tray_albums.push((is_cur, album_id, list));
        }
    }

    tray_albums.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let mut tray_ids = Vec::new();
    let mut tray_meta = Vec::new();
    let mut tray_total = 0u32;
    let mut tray_done = 0u32;
    let mut tray_failed = 0u32;
    let mut tray_has_waiting = false;
    for (_, _, list) in tray_albums {
        for u in list {
            let id = u.id.to_string();
            let conv_id = u.conv.to_string();
            let chat_title = read_slice::<ChatConv>(store, &format!("{CONV_FAMILY}{conv_id}"))
                .and_then(|c| c.title);
            tray_ids.push(id.clone());
            tray_meta.push(ChatTrayMetaView {
                id,
                conv_id,
                kind: u.kind,
                chat_title,
            });
            tray_total += 1;
            if is_done(u.state) {
                tray_done += 1;
            } else if u.state == UploadState::Failed {
                tray_failed += 1;
            } else if is_waiting(u.state) {
                tray_has_waiting = true;
            }
        }
    }
    if tray_total == 0 {
        local.tray_open = false;
    }

    let view = ChatUploadIndexView {
        tray_ids,
        tray_meta,
        tray_total,
        tray_done,
        tray_failed,
        tray_has_waiting,
        tray_open: local.tray_open,
        staged_by_conv: staged_by_conv
            .into_iter()
            .map(|(k, (_, v))| (k, v))
            .collect(),
        pending_by_album,
        avatar_by_conv,
    };
    (view, failed_avatar_toasts)
}
