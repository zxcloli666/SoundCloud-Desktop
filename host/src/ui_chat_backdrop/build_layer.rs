use sc_app::Store;
use sc_chat::{ConversationKind, MediaKind, Millis, UploadState};
use sc_chat_app::{
    CONV_FAMILY, ChatBackdrop, ChatConv, ChatPicture, ChatPictureState, ChatStorage,
    ChatStoredState, MEDIA_FAMILY, STORAGE_KEY,
};
use sc_rooms::{RoomRole, RoomState, STATE_KEY as ROOM_STATE_KEY};
use uuid::Uuid;

use crate::ui_chat::build::read_slice;

use super::build::{
    backdrop_of, conv_access, has_own_backdrop, motion_fps, room_conv_id, self_user_id,
    sets_backdrop, upload_of,
};
use super::presets::{UNKNOWN_LIGHT, preset_of};
use super::state::BackdropLocalState;
use super::types::{
    BackdropAccess, BackdropFace, BackdropInfoRowView, BackdropMenuView, BackdropShownView,
    BackdropUploadChipView, ChatBackdropLayerView, ChatBackdropStoredItemView,
    ChatBackdropStoredView,
};

pub(crate) fn upload_chip_of(
    store: &Store,
    bg: Option<&ChatBackdrop>,
) -> Option<BackdropUploadChipView> {
    let bg = bg?;
    if bg.preparing {
        return Some(BackdropUploadChipView {
            failed: false,
            percent: 0,
        });
    }
    if let Some(upload) = upload_of(store, bg.upload) {
        if upload.state == UploadState::Failed {
            return Some(BackdropUploadChipView {
                failed: true,
                percent: 0,
            });
        }
        if upload.state != UploadState::Committed {
            return Some(BackdropUploadChipView {
                failed: false,
                percent: upload.percent,
            });
        }
    }
    if bg.stored_error.is_some() {
        return Some(BackdropUploadChipView {
            failed: true,
            percent: 0,
        });
    }
    None
}

pub(crate) fn build_layer(
    store: &Store,
    local: &BackdropLocalState,
    conv_id: &str,
    now: Millis,
) -> ChatBackdropLayerView {
    let bg = backdrop_of(store, conv_id);
    let conv = read_slice::<ChatConv>(store, &format!("{CONV_FAMILY}{conv_id}"));
    let me = self_user_id(store);
    let is_room = room_conv_id(store).as_deref() == Some(conv_id);
    let is_room_host = is_room
        && read_slice::<RoomState>(store, ROOM_STATE_KEY)
            .is_some_and(|r| r.role == Some(RoomRole::Host));

    let shown = match bg.as_ref() {
        Some(b) if !b.hidden => {
            if let Some(id) = b.preset.as_deref() {
                match preset_of(id) {
                    Some(entry) => BackdropShownView::Preset {
                        id: entry.id.to_owned(),
                        tone: entry.tone,
                        light: entry.light,
                    },
                    None => BackdropShownView::None,
                }
            } else if let (Some(media_id), Some(src)) = (b.media_id, b.src.clone()) {
                let mid_str = media_id.to_string();
                let pic = read_slice::<ChatPicture>(store, &format!("{MEDIA_FAMILY}{mid_str}"));
                let deleted = pic
                    .as_ref()
                    .is_some_and(|p| p.state == ChatPictureState::Deleted);
                let failed = local
                    .failed_imgs
                    .get(conv_id)
                    .is_some_and(|f| f.media_id == mid_str && f.retry_at > now);
                let face = if deleted {
                    BackdropFace::Cover
                } else if failed {
                    BackdropFace::Waiting
                } else {
                    BackdropFace::Image
                };
                let light = local
                    .luminance
                    .get(&media_id)
                    .copied()
                    .unwrap_or(UNKNOWN_LIGHT);
                BackdropShownView::Image {
                    conv_id: conv_id.to_owned(),
                    media_id: mid_str.clone(),
                    src,
                    placeholder: format!("/m/chatmedia/{mid_str}/placeholder"),
                    light,
                    face,
                }
            } else {
                BackdropShownView::None
            }
        }
        _ => BackdropShownView::None,
    };

    let has_look = bg
        .as_ref()
        .is_some_and(|b| b.preset.is_some() || b.media_id.is_some());
    let hidden = bg.as_ref().is_some_and(|b| b.hidden);
    let has_image = bg.as_ref().is_some_and(|b| b.media_id.is_some());
    let by_other = bg
        .as_ref()
        .and_then(|b| b.by.as_deref())
        .is_none_or(|by| me.as_deref() != Some(by));

    let (menu, info_row, show_chip) = if let Some(conv) = conv.as_ref().filter(|_| !is_room) {
        let own = has_own_backdrop(conv.kind);
        let can_edit = own && sets_backdrop(conv);
        let access = if own {
            conv_access(store, local, conv)
        } else {
            BackdropAccess::Role
        };
        let menu = BackdropMenuView {
            can_edit,
            can_toggle_hide: own && has_look,
            hidden,
            can_report: own && has_image && by_other,
            can_clear: own && has_look && conv.kind == ConversationKind::Public && can_edit,
        };
        let info_row = BackdropInfoRowView {
            visible: own,
            access,
            preset_id: bg.as_ref().and_then(|b| b.preset.clone()),
            has_backdrop: has_look,
            hidden,
        };
        (menu, info_row, own && access != BackdropAccess::Role)
    } else {
        (
            BackdropMenuView::default(),
            BackdropInfoRowView::default(),
            is_room && is_room_host,
        )
    };

    ChatBackdropLayerView {
        conv_id: conv_id.to_owned(),
        shown,
        held: local.dialog.is_some(),
        motion_fps: motion_fps(store),
        upload_chip: if show_chip {
            upload_chip_of(store, bg.as_ref())
        } else {
            None
        },
        menu,
        info_row,
    }
}

pub(crate) fn build_stored(
    store: &Store,
    local: &BackdropLocalState,
    current_media_id: Option<Uuid>,
) -> ChatBackdropStoredView {
    if !local.stored_open {
        return ChatBackdropStoredView::default();
    }
    let storage = read_slice::<ChatStorage>(store, STORAGE_KEY).unwrap_or_default();
    let mut items = Vec::new();
    for item in &storage.items {
        if item.kind == MediaKind::Avatar {
            continue;
        }
        if !matches!(
            item.state,
            ChatStoredState::Uploaded | ChatStoredState::Attached
        ) {
            continue;
        }
        if !item.known {
            continue;
        }
        if current_media_id == Some(item.id) {
            continue;
        }
        let id_str = item.id.to_string();
        if let Some(pic) = read_slice::<ChatPicture>(store, &format!("{MEDIA_FAMILY}{id_str}"))
            && matches!(
                pic.state,
                ChatPictureState::Deleted | ChatPictureState::Lost
            )
        {
            continue;
        }
        items.push(ChatBackdropStoredItemView {
            id: id_str.clone(),
            conversation_id: item.conv.to_string(),
            thumb: item.thumb.clone(),
            placeholder: item.placeholder.clone(),
            image_src: format!("/m/chatmedia/{id_str}/image"),
            width: 0,
            height: 0,
            bytes: item.bytes,
            created_at: item.at,
        });
    }
    let error = storage.items_error.as_ref().map(|e| format!("{e:?}"));
    let failed = !storage.items_loaded && error.is_some();
    let more_error = storage.items_loaded && error.is_some() && !items.is_empty();
    ChatBackdropStoredView {
        open: true,
        loading: storage.loading && !storage.items_loaded,
        loaded: storage.items_loaded,
        failed,
        error,
        more: storage.more,
        more_loading: storage.more_loading,
        more_error,
        items,
    }
}
